/*
 * mm-radio HAL (https://github.com/GloDroid/mm-radio)
 *
 * SPDX-License-Identifier: GPL-3.0-only
 * Copyright (C) 2023 The GloDroid Project
 */

use crate::mm_zbus::mm_bearer_proxy::BearerProxy;
use crate::mm_zbus::mm_modem_proxy::ModemProxy;
use crate::utils::error::Error;
use crate::utils::iradio::{
    declare_async_iradio, entry_check, not_implemented, okay, shared, sharedmut,
};
use android_hardware_radio::aidl::android::hardware::radio::AccessNetwork::AccessNetwork;
use android_hardware_radio::aidl::android::hardware::radio::RadioIndicationType::RadioIndicationType;
use android_hardware_radio_data::aidl::android::hardware::radio::data::DataRequestReason::DataRequestReason as DRR;
use android_hardware_radio_data::aidl::android::hardware::radio::data::{
    ApnAuthType::*, DataCallFailCause::*, DataProfileInfo::*, DataThrottlingAction::*,
    IRadioData::*, IRadioDataIndication::*, IRadioDataResponse::*, KeepaliveRequest::*,
    LinkAddress::*, PdpProtocolType::*, SetupDataCallResult::*, SliceInfo::*,
    TrafficDescriptor::*,
};
use async_std::sync::RwLock;
use async_std::task::block_on;
use binder::{BinderFeatures, Strong};
use log::{error, info, warn};
use std::collections::HashMap;
use std::process::Command;
use std::sync::Arc;
use zbus::export::async_trait::async_trait;
use zbus::zvariant::{OwnedObjectPath, OwnedValue, Value};

fn run_ip(args: &[&str]) {
    match Command::new("/system/bin/ip").args(args).output() {
        Ok(out) if out.status.success() => {}
        Ok(out) => warn!(
            "ip {:?} failed ({}): {}",
            args,
            out.status,
            String::from_utf8_lossy(&out.stderr).trim()
        ),
        Err(e) => warn!("ip {:?} exec failed: {}", args, e),
    }
}

fn configure_interface(ifname: &str, mtu: i32, addresses: &[(String, i32)]) {
    let mtu_str = mtu.max(1280).to_string();
    run_ip(&["link", "set", "dev", ifname, "mtu", &mtu_str, "up"]);
    run_ip(&["addr", "flush", "dev", ifname, "scope", "global"]);
    for (cidr, _) in addresses {
        run_ip(&["addr", "replace", cidr, "dev", ifname]);
    }
}

fn teardown_interface(ifname: &str) {
    run_ip(&["addr", "flush", "dev", ifname, "scope", "global"]);
    run_ip(&["link", "set", "dev", ifname, "down"]);
}

struct ActiveBearer {
    cid: i32,
    bearer_path: OwnedObjectPath,
    ifname: String,
    pdp_type: PdpProtocolType,
    addresses: Vec<(String, i32)>, // (cidr, properties)
    dnses: Vec<String>,
    gateways: Vec<String>,
    mtu_v4: i32,
    mtu_v6: i32,
    dnn: Option<String>,
}

impl ActiveBearer {
    fn to_result(&self) -> SetupDataCallResult {
        SetupDataCallResult {
            cause: DataCallFailCause::NONE,
            suggestedRetryTime: -1,
            cid: self.cid,
            active: DATA_CONNECTION_STATUS_ACTIVE,
            r#type: self.pdp_type,
            ifname: self.ifname.clone(),
            addresses: self
                .addresses
                .iter()
                .map(|(addr, props)| LinkAddress {
                    address: addr.clone(),
                    addressProperties: *props,
                    deprecationTime: -1,
                    expirationTime: -1,
                })
                .collect(),
            dnses: self.dnses.clone(),
            gateways: self.gateways.clone(),
            mtuV4: self.mtu_v4,
            mtuV6: self.mtu_v6,
            trafficDescriptors: match &self.dnn {
                Some(d) => vec![TrafficDescriptor { dnn: Some(d.clone()), osAppId: None }],
                None => vec![],
            },
            ..Default::default()
        }
    }
}

fn val_str(map: &HashMap<String, OwnedValue>, key: &str) -> Option<String> {
    map.get(key).and_then(|v| String::try_from(v.clone()).ok()).filter(|s| !s.is_empty())
}

fn val_u32(map: &HashMap<String, OwnedValue>, key: &str) -> Option<u32> {
    map.get(key).and_then(|v| u32::try_from(v.clone()).ok())
}

#[derive(Default)]
pub struct RadioDataShared {
    modem_bound: bool,
    response: Option<binder::Strong<dyn IRadioDataResponse>>,
    indication: Option<binder::Strong<dyn IRadioDataIndication>>,

    modem_proxy: Option<ModemProxy<'static>>,
    active_bearers: HashMap<i32, ActiveBearer>,
    next_cid: i32,
}

#[derive(Default)]
pub struct RadioData {
    pub shared: Arc<RwLock<RadioDataShared>>,
}

impl RadioDataShared {
    pub(crate) fn bind(
        shared_in: &Arc<RwLock<RadioDataShared>>,
        modem_proxy: &ModemProxy<'static>,
    ) -> Result<(), Error> {
        {
            let mut shared = block_on(shared_in.write());
            shared.modem_proxy = Some(modem_proxy.clone());
            shared.modem_bound = true;
            shared.active_bearers.clear();
            if shared.next_cid <= 0 {
                shared.next_cid = 1;
            }
        }
        Self::notify_framework(shared_in)?;
        Ok(())
    }

    pub(crate) fn unbind(shared_in: &Arc<RwLock<RadioDataShared>>) -> Result<(), Error> {
        {
            let mut shared = block_on(shared_in.write());
            for bearer in shared.active_bearers.values() {
                teardown_interface(&bearer.ifname);
            }
            shared.modem_proxy = None;
            shared.modem_bound = false;
            shared.active_bearers.clear();
        }
        Self::notify_framework(shared_in)?;
        Ok(())
    }

    fn is_initialized(&self) -> bool {
        self.response.is_some() && self.indication.is_some() && self.modem_bound
    }

    fn current_call_list(&self) -> Vec<SetupDataCallResult> {
        self.active_bearers.values().map(ActiveBearer::to_result).collect()
    }

    fn notify_framework(shared_in: &Arc<RwLock<RadioDataShared>>) -> Result<(), Error> {
        let shared = block_on(shared_in.read());
        if !shared.is_initialized() {
            return Ok(());
        }
        let ind = shared.indication.as_ref().ok_or(Error::noneopt())?;
        let list = shared.current_call_list();
        ind.dataCallListChanged(RadioIndicationType::UNSOLICITED, &list)?;
        Ok(())
    }
}

#[async_trait]
impl IRadioDataAsyncServer for RadioData {
    async fn allocatePduSessionId(&self, serial: i32) -> binder::Result<()> {
        not_implemented!(&self, serial, allocatePduSessionIdResponse, 0)
    }
    async fn cancelHandover(&self, serial: i32, _call_id: i32) -> binder::Result<()> {
        not_implemented!(&self, serial, cancelHandoverResponse)
    }
    async fn deactivateDataCall(&self, serial: i32, cid: i32, _reason: DRR) -> binder::Result<()> {
        entry_check!(&self, serial, deactivateDataCallResponse);
        info!("deactivateDataCall: cid={}", cid);
        let (mp, removed) = {
            let mut shared = sharedmut!(&self);
            (shared.modem_proxy.clone(), shared.active_bearers.remove(&cid))
        };
        if let (Some(mp), Some(bearer)) = (mp, removed) {
            teardown_interface(&bearer.ifname);
            if let Ok(bp) = BearerProxy::builder(mp.connection()).path(bearer.bearer_path.clone()) {
                if let Ok(bp) = bp.build().await {
                    let _ = bp.disconnect().await;
                }
            }
            let _ = mp.delete_bearer(&bearer.bearer_path.as_ref()).await;
        }
        {
            let shared = shared!(&self);
            if let Some(ind) = &shared.indication {
                let list = shared.current_call_list();
                let _ = ind.dataCallListChanged(RadioIndicationType::UNSOLICITED, &list);
            }
        }
        okay!(&self, serial, deactivateDataCallResponse)
    }
    async fn getDataCallList(&self, serial: i32) -> binder::Result<()> {
        entry_check!(&self, serial, getDataCallListResponse, &[]);
        let list = {
            let shared = shared!(&self);
            shared.current_call_list()
        };
        okay!(&self, serial, getDataCallListResponse, &list)
    }
    async fn getSlicingConfig(&self, serial: i32) -> binder::Result<()> {
        not_implemented!(&self, serial, getSlicingConfigResponse, &Default::default())
    }
    async fn releasePduSessionId(&self, serial: i32, _id: i32) -> binder::Result<()> {
        not_implemented!(&self, serial, releasePduSessionIdResponse)
    }
    async fn responseAcknowledgement(&self) -> binder::Result<()> {
        Ok(())
    }
    async fn setDataAllowed(&self, serial: i32, allow: bool) -> binder::Result<()> {
        entry_check!(&self, serial, setDataAllowedResponse);
        info!("setDataAllowed: {}", allow);
        okay!(&self, serial, setDataAllowedResponse)
    }
    async fn setDataProfile(
        &self,
        serial: i32,
        profiles: &[DataProfileInfo],
    ) -> binder::Result<()> {
        entry_check!(&self, serial, setDataProfileResponse);
        info!("setDataProfile: {} profiles", profiles.len());
        okay!(&self, serial, setDataProfileResponse)
    }

    async fn setDataThrottling(
        &self,
        serial: i32,
        _data_throttling_action: DataThrottlingAction,
        _completion_duration_millis: i64,
    ) -> binder::Result<()> {
        entry_check!(&self, serial, setDataThrottlingResponse);
        okay!(&self, serial, setDataThrottlingResponse)
    }

    async fn setInitialAttachApn(
        &self,
        serial: i32,
        data_profile_info: Option<&DataProfileInfo>,
    ) -> binder::Result<()> {
        entry_check!(&self, serial, setInitialAttachApnResponse);
        info!("setInitialAttachApn: {:?}", data_profile_info.map(|p| &p.apn));
        okay!(&self, serial, setInitialAttachApnResponse)
    }

    async fn setupDataCall(
        &self,
        serial: i32,
        _access_network: AccessNetwork,
        data_profile_info: &DataProfileInfo,
        roaming_allowed: bool,
        _reason: DRR,
        _addresses: &[LinkAddress],
        _dnses: &[String],
        _pdu_session_id: i32,
        _slice_info: Option<&SliceInfo>,
        _match_all_rule_allowed: bool,
    ) -> binder::Result<()> {
        entry_check!(&self, serial, setupDataCallResponse, &Default::default());
        info!(
            "setupDataCall: apn='{}' protocol={:?} roaming={}",
            data_profile_info.apn, data_profile_info.protocol, roaming_allowed
        );

        let mp = {
            let shared = shared!(&self);
            shared.modem_proxy.clone()
        };
        let Some(mp) = mp else {
            let fail = SetupDataCallResult {
                cause: DataCallFailCause::ERROR_UNSPECIFIED,
                suggestedRetryTime: 5000,
                cid: -1,
                ..Default::default()
            };
            return okay!(&self, serial, setupDataCallResponse, &fail);
        };

        // MMBearerIpFamily: IPV4=1, IPV6=2, IPV4V6=3
        let ip_type: u32 = match data_profile_info.protocol {
            PdpProtocolType::IPV6 => 2,
            PdpProtocolType::IPV4V6 => 3,
            _ => 1,
        };
        let mut props: HashMap<&str, Value<'_>> = HashMap::new();
        props.insert("apn", Value::from(data_profile_info.apn.as_str()));
        props.insert("ip-type", Value::from(ip_type));
        props.insert("allow-roaming", Value::from(roaming_allowed));
        if !data_profile_info.user.is_empty() {
            props.insert("user", Value::from(data_profile_info.user.as_str()));
            props.insert("password", Value::from(data_profile_info.password.as_str()));
            // MMBearerAllowedAuth: NONE=2, PAP=4, CHAP=8
            let auth: u32 = match data_profile_info.authType {
                ApnAuthType::PAP_NO_CHAP => 4,
                ApnAuthType::NO_PAP_CHAP => 8,
                ApnAuthType::PAP_CHAP => 12,
                _ => 2,
            };
            props.insert("allowed-auth", Value::from(auth));
        }

        let bearer_path = match mp.create_bearer(props).await {
            Ok(p) => p,
            Err(e) => {
                error!("setupDataCall: create_bearer failed: {}", e);
                let fail = SetupDataCallResult {
                    cause: DataCallFailCause::ERROR_UNSPECIFIED,
                    suggestedRetryTime: 5000,
                    cid: -1,
                    ..Default::default()
                };
                return okay!(&self, serial, setupDataCallResponse, &fail);
            }
        };

        let bp = match BearerProxy::builder(mp.connection()).path(bearer_path.clone()) {
            Ok(b) => match b.build().await {
                Ok(bp) => bp,
                Err(e) => {
                    error!("setupDataCall: BearerProxy build failed: {}", e);
                    let _ = mp.delete_bearer(&bearer_path.as_ref()).await;
                    let fail = SetupDataCallResult {
                        cause: DataCallFailCause::ERROR_UNSPECIFIED,
                        suggestedRetryTime: 5000,
                        cid: -1,
                        ..Default::default()
                    };
                    return okay!(&self, serial, setupDataCallResponse, &fail);
                }
            },
            Err(e) => {
                error!("setupDataCall: BearerProxy builder failed: {}", e);
                let _ = mp.delete_bearer(&bearer_path.as_ref()).await;
                let fail = SetupDataCallResult {
                    cause: DataCallFailCause::ERROR_UNSPECIFIED,
                    suggestedRetryTime: 5000,
                    cid: -1,
                    ..Default::default()
                };
                return okay!(&self, serial, setupDataCallResponse, &fail);
            }
        };

        if let Err(e) = bp.connect().await {
            error!("setupDataCall: bearer.connect() failed: {}", e);
            let _ = mp.delete_bearer(&bearer_path.as_ref()).await;
            let fail = SetupDataCallResult {
                cause: DataCallFailCause::ERROR_UNSPECIFIED,
                suggestedRetryTime: 5000,
                cid: -1,
                ..Default::default()
            };
            return okay!(&self, serial, setupDataCallResponse, &fail);
        }

        let ifname = bp.interface().await.unwrap_or_else(|_| "wwan0".to_string());
        let ip4 = bp.ip4_config().await.unwrap_or_default();
        let ip6 = bp.ip6_config().await.unwrap_or_default();

        let mut addresses = Vec::new();
        let mut dnses = Vec::new();
        let mut gateways = Vec::new();
        let mut has_v4 = false;
        let mut has_v6 = false;
        let mut mtu_v4 = 1500i32;
        let mut mtu_v6 = 1500i32;

        if let Some(addr) = val_str(&ip4, "address") {
            let prefix = val_u32(&ip4, "prefix").unwrap_or(32);
            addresses.push((format!("{}/{}", addr, prefix), 0));
            has_v4 = true;
            if let Some(gw) = val_str(&ip4, "gateway") {
                gateways.push(gw);
            }
            for k in ["dns1", "dns2", "dns3"] {
                if let Some(d) = val_str(&ip4, k) {
                    dnses.push(d);
                }
            }
            if let Some(m) = val_u32(&ip4, "mtu") {
                mtu_v4 = m as i32;
            }
        }
        if let Some(addr) = val_str(&ip6, "address") {
            let prefix = val_u32(&ip6, "prefix").unwrap_or(64);
            addresses.push((format!("{}/{}", addr, prefix), 0));
            has_v6 = true;
            if let Some(gw) = val_str(&ip6, "gateway") {
                gateways.push(gw);
            }
            for k in ["dns1", "dns2", "dns3"] {
                if let Some(d) = val_str(&ip6, k) {
                    dnses.push(d);
                }
            }
            if let Some(m) = val_u32(&ip6, "mtu") {
                mtu_v6 = m as i32;
            }
        }

        let pdp_type = match (has_v4, has_v6) {
            (true, true) => PdpProtocolType::IPV4V6,
            (false, true) => PdpProtocolType::IPV6,
            _ => PdpProtocolType::IP,
        };
        configure_interface(&ifname, mtu_v4.min(mtu_v6), &addresses);
        let dnn = data_profile_info
            .trafficDescriptor
            .dnn
            .clone()
            .or_else(|| Some(data_profile_info.apn.clone()));

        let (result, list) = {
            let mut shared = sharedmut!(&self);
            let cid = shared.next_cid.max(1);
            shared.next_cid = cid + 1;
            let active = ActiveBearer {
                cid,
                bearer_path,
                ifname,
                pdp_type,
                addresses,
                dnses,
                gateways,
                mtu_v4,
                mtu_v6,
                dnn,
            };
            let result = active.to_result();
            shared.active_bearers.insert(cid, active);
            let list = shared.current_call_list();
            (result, list)
        };

        info!(
            "setupDataCall: CONNECTED cid={} ifname={} addrs={:?} gw={:?} dns={:?} mtu={}",
            result.cid, result.ifname, result.addresses, result.gateways, result.dnses, result.mtuV4
        );
        {
            let shared = shared!(&self);
            if let Some(ind) = &shared.indication {
                let _ = ind.dataCallListChanged(RadioIndicationType::UNSOLICITED, &list);
            }
        }
        okay!(&self, serial, setupDataCallResponse, &result)
    }

    async fn startHandover(&self, serial: i32, _call_id: i32) -> binder::Result<()> {
        not_implemented!(&self, serial, startHandoverResponse)
    }

    async fn startKeepalive(
        &self,
        serial: i32,
        _keepalive: &KeepaliveRequest,
    ) -> binder::Result<()> {
        not_implemented!(&self, serial, startKeepaliveResponse, &Default::default())
    }

    async fn stopKeepalive(&self, serial: i32, _session_handle: i32) -> binder::Result<()> {
        not_implemented!(&self, serial, stopKeepaliveResponse)
    }

    async fn setResponseFunctions(
        &self,
        radio_response: &binder::Strong<dyn IRadioDataResponse>,
        radio_indication: &binder::Strong<dyn IRadioDataIndication>,
    ) -> binder::Result<()> {
        info!("RadioData: setResponseFunctions");

        {
            let mut shared = sharedmut!(&self);
            shared.response = Some(radio_response.clone());
            shared.indication = Some(radio_indication.clone());
        }

        RadioDataShared::notify_framework(&self.shared)?;

        Ok(())
    }
}

declare_async_iradio!(RadioData, IRadioData, BnRadioData);
