/*
 * mm-radio HAL (https://github.com/GloDroid/mm-radio)
 *
 * SPDX-License-Identifier: GPL-3.0-only
 * Copyright (C) 2023 The GloDroid Project
 */

use crate::mm_zbus::mm_bearer_proxy::BearerProxy;
use crate::mm_zbus::mm_modem_proxy::ModemProxy;
use crate::radio::rtnl::Link;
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
use crate::utils::binder_async::{block_on, spawn};
use futures::StreamExt;
use tokio::sync::RwLock;
use binder::{BinderFeatures, Strong};
use log::{info, warn};
use std::collections::HashMap;
use std::sync::Arc;
use zbus::export::async_trait::async_trait;
use zbus::zvariant::{OwnedObjectPath, OwnedValue, Value};

// ModemManager-enums.h encodes these as masks, not Android ordinals.
fn mm_auth(auth: ApnAuthType) -> u32 {
    const NONE: u32 = 1 << 0;
    const PAP: u32 = 1 << 1;
    const CHAP: u32 = 1 << 2;
    match auth {
        ApnAuthType::PAP_NO_CHAP => PAP,
        ApnAuthType::NO_PAP_CHAP => CHAP,
        ApnAuthType::PAP_CHAP => PAP | CHAP,
        _ => NONE,
    }
}

fn mm_ip_type(protocol: PdpProtocolType) -> u32 {
    match protocol {
        PdpProtocolType::IPV6 => 1 << 1,
        PdpProtocolType::IPV4V6 => 1 << 2,
        _ => 1 << 0,
    }
}

fn configure_interface(ifname: &str, mtu: i32, addresses: &[(String, i32)]) -> bool {
    if ifname.is_empty() || addresses.is_empty() {
        return false;
    }
    let configure = || -> std::io::Result<()> {
        let mut link = Link::open(ifname)?;
        // rmnet mux devices reject an MTU above their maximum. In one request with the link
        // state that would leave the link down.
        link.set_up()?;
        if let Err(e) = link.set_mtu(mtu.max(1280) as u32) {
            warn!("cannot set the MTU of {}: {:?}", ifname, e.raw_os_error());
        }
        link.flush_addresses()?;
        addresses.iter().try_for_each(|(cidr, _)| link.replace_address(cidr))
    };
    if let Err(e) = configure() {
        warn!("cannot configure {} ({:?}, {:?})", ifname, e.kind(), e.raw_os_error());
        teardown_interface(ifname);
        return false;
    }
    true
}

fn teardown_interface(ifname: &str) {
    let result = Link::open(ifname).and_then(|mut link| {
        // Take the link down even if its addresses cannot be removed.
        let flushed = link.flush_addresses();
        link.set_down().and(flushed)
    });
    if let Err(e) = result {
        warn!("cannot take down {} ({:?}, {:?})", ifname, e.kind(), e.raw_os_error());
    }
}

struct ActiveBearer {
    watcher: tokio::task::JoinHandle<()>,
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

// Only the modem's data interfaces can be configured by this service.
fn cellular_port(name: &str) -> bool {
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    if name.len() >= 16 { return false; }
    if let Some(qmap) = name.strip_prefix("qmapmux") {
        return qmap.split_once('.').is_some_and(|(m, n)| digits(m) && digits(n));
    }
    ["rmnet", "rmnet_data", "mhi_hwip", "wwan"].iter()
        .any(|prefix| name.strip_prefix(prefix).is_some_and(digits))
}

type IpConfig = HashMap<String, OwnedValue>;

struct Family {
    cidr: String,
    gateway: Option<String>,
    dns: Vec<String>,
    mtu: i32,
}

fn family(cfg: &IpConfig, v6: bool, raw_mux: bool) -> Option<Family> {
    let parse = |key| {
        let ip = val_str(cfg, key)?.parse::<std::net::IpAddr>().ok()?;
        if ip.is_ipv6() != v6 || ip.is_unspecified() || ip.is_loopback() || ip.is_multicast()
            || matches!(ip, std::net::IpAddr::V4(a) if a.is_broadcast()) {
            return None;
        }
        Some(ip)
    };
    let ip = parse("address")?;
    // A link-local IPv6 address alone does not establish a static data call.
    match ip {
        std::net::IpAddr::V4(a) if a.is_link_local() => return None,
        std::net::IpAddr::V6(a) if a.is_unicast_link_local() || a.to_ipv4_mapped().is_some() => return None,
        _ => {}
    }
    let prefix = val_u32(cfg, "prefix").unwrap_or(if v6 { 64 } else { 32 });
    if prefix == 0 || prefix > (if v6 { 128 } else { 32 }) { return None; }
    let mut dns = Vec::new();
    for key in ["dns1", "dns2", "dns3"] {
        if let Some(server) = parse(key) {
            let server = server.to_string();
            if !dns.contains(&server) { dns.push(server); }
        }
    }
    // DataNetwork builds a default RouteInfo for each gateway. An unspecified
    // next hop encodes a direct route on RMNET raw IP, including /32 bearers.
    let gateway = parse("gateway").map(|g| g.to_string()).or_else(|| {
        raw_mux.then(|| if v6 { "::" } else { "0.0.0.0" }.to_owned())
    });
    let mtu = val_u32(cfg, "mtu").filter(|m| (1280..=1500).contains(m)).unwrap_or(1500) as i32;
    Some(Family { cidr: format!("{ip}/{prefix}"), gateway, dns, mtu })
}

struct DataLink {
    ifname: String,
    pdp_type: PdpProtocolType,
    addresses: Vec<(String, i32)>,
    dnses: Vec<String>,
    gateways: Vec<String>,
    mtu_v4: i32,
    mtu_v6: i32,
}

fn data_link(ifname: String, ip4: &IpConfig, ip6: &IpConfig) -> Option<DataLink> {
    if !cellular_port(&ifname) { return None; }
    let raw_mux = ifname.starts_with("qmapmux");
    let v4 = family(ip4, false, raw_mux);
    let v6 = family(ip6, true, raw_mux);
    // Android also takes max(mtuV4, mtuV6) for the device. An absent
    // family must not raise the only negotiated MTU back to 1500.
    let (pdp_type, mtu_v4, mtu_v6) = match (&v4, &v6) {
        (Some(a), Some(b)) => (PdpProtocolType::IPV4V6, a.mtu, b.mtu),
        (Some(a), None) => (PdpProtocolType::IP, a.mtu, a.mtu),
        (None, Some(b)) => (PdpProtocolType::IPV6, b.mtu, b.mtu),
        (None, None) => return None,
    };
    let mut addresses = Vec::new();
    let mut gateways = Vec::new();
    let mut dnses = Vec::new();
    for f in [v4, v6].into_iter().flatten() {
        addresses.push((f.cidr, 0));
        gateways.extend(f.gateway);
        dnses.extend(f.dns);
    }
    Some(DataLink { ifname, pdp_type, addresses, dnses, gateways, mtu_v4, mtu_v6 })
}

async fn connected_link(bp: &BearerProxy<'_>) -> Option<DataLink> {
    for attempt in 0..=8 {
        if attempt != 0 {
            tokio::time::sleep(std::time::Duration::from_millis(250)).await;
        }
        if !matches!(bp.connected().await, Ok(true)) { continue; }
        let (Ok(name), Ok(v4), Ok(v6)) = (bp.interface().await, bp.ip4_config().await, bp.ip6_config().await)
            else { continue };
        if let Some(link) = data_link(name, &v4, &v6) {
            if matches!(bp.connected().await, Ok(true)) { return Some(link); }
        }
    }
    None
}

// Called only for the binding, CID and object that installed the watcher.
// Never flush a device by name here. Linux may already have reused it.
fn owns_call(state: &RadioDataShared, binding: u64, cid: i32, path: &OwnedObjectPath) -> bool {
    state.modem_bound && state.binding == binding
        && state.active_bearers.get(&cid).is_some_and(|b| b.bearer_path == *path)
}

async fn watch_call(
    shared: Arc<RwLock<RadioDataShared>>, mp: ModemProxy<'static>,
    binding: u64, cid: i32, path: OwnedObjectPath,
) {
    // zbus property streams need caching. Subscribe before checking live
    // state to close the connect-to-watch race. Periodic reads cover a lost
    // signal or a bearer removed altogether, without waking every few seconds.
    let Ok(live) = BearerProxy::builder(mp.inner().connection()).path(path.clone())
        .cache_properties(zbus::proxy::CacheProperties::No).build().await else { return };
    let observer = BearerProxy::builder(mp.inner().connection()).path(path.clone()).build().await.ok();
    let mut events = if let Some(proxy) = &observer {
        Some(proxy.receive_connected_changed().await)
    } else { None };
    loop {
        if !owns_call(&*shared.read().await, binding, cid, &path) { return; }
        let retry = match live.connected().await {
            Ok(true) => false,
            Ok(false) => break,
            Err(_) => match mp.list_bearers().await {
                Ok(paths) if !paths.contains(&path) => break,
                _ => true,
            },
        };
        let wait = std::time::Duration::from_secs(if retry || events.is_none() { 10 } else { 120 });
        if let Some(stream) = &mut events {
            if let Ok(None) = tokio::time::timeout(wait, stream.next()).await { events = None; }
        } else {
            tokio::time::sleep(wait).await;
        }
    }
    {
        let mut state = shared.write().await;
        if !owns_call(&state, binding, cid, &path) { return; }
        state.active_bearers.remove(&cid);
        info!("dataCall: network disconnect cid={}", cid);
        if let Some(ind) = &state.indication {
            let _ = ind.dataCallListChanged(RadioIndicationType::UNSOLICITED, &state.current_call_list());
        }
    }
    if shared.read().await.binding == binding {
        let _ = mp.delete_bearer(&path.as_ref()).await;
    }
}

#[derive(Default)]
pub struct RadioDataShared {
    binding: u64,
    modem_bound: bool,
    response: Option<binder::Strong<dyn IRadioDataResponse>>,
    indication: Option<binder::Strong<dyn IRadioDataIndication>>,

    modem_proxy: Option<ModemProxy<'static>>,
    active_bearers: HashMap<i32, ActiveBearer>,
    next_cid: i32,
}

#[derive(Default)]
pub struct RadioData {
    operation: tokio::sync::Mutex<()>,
    pub shared: Arc<RwLock<RadioDataShared>>,
}

impl RadioDataShared {
    pub(crate) fn bind(
        shared_in: &Arc<RwLock<RadioDataShared>>,
        modem_proxy: &ModemProxy<'static>,
    ) -> Result<(), Error> {
        {
            let mut shared = block_on(shared_in.write());
            shared.binding = shared.binding.wrapping_add(1);
            for bearer in shared.active_bearers.values() { bearer.watcher.abort(); }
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
            shared.binding = shared.binding.wrapping_add(1);
            for bearer in shared.active_bearers.values() {
                bearer.watcher.abort();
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
        let _operation = self.operation.lock().await;
        entry_check!(&self, serial, deactivateDataCallResponse);
        info!("deactivateDataCall: cid={}", cid);
        let (mp, removed) = {
            let mut shared = sharedmut!(&self);
            (shared.modem_proxy.clone(), shared.active_bearers.remove(&cid))
        };
        if let (Some(mp), Some(bearer)) = (mp, removed) {
            bearer.watcher.abort();
            if let Ok(bp) = BearerProxy::builder(mp.inner().connection())
                .path(bearer.bearer_path.clone())
                .build()
                .await
            {
                if matches!(bp.connected().await, Ok(true))
                    && bp.interface().await.ok().as_ref() == Some(&bearer.ifname) {
                    teardown_interface(&bearer.ifname);
                }
                let _ = bp.disconnect().await;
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
        info!("setInitialAttachApn: profile present={}", data_profile_info.is_some());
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
        let _operation = self.operation.lock().await;
        entry_check!(&self, serial, setupDataCallResponse, &Default::default());
        info!(
            "setupDataCall: protocol={:?} roaming={}",
            data_profile_info.protocol, roaming_allowed
        );

        let (mp, binding) = {
            let shared = shared!(&self);
            (shared.modem_proxy.clone(), shared.binding)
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

        let ip_type = mm_ip_type(data_profile_info.protocol);
        let mut props: HashMap<&str, Value<'_>> = HashMap::new();
        props.insert("apn", Value::from(data_profile_info.apn.as_str()));
        props.insert("ip-type", Value::from(ip_type));
        props.insert("allow-roaming", Value::from(roaming_allowed));
        if !data_profile_info.user.is_empty() {
            props.insert("user", Value::from(data_profile_info.user.as_str()));
            props.insert("password", Value::from(data_profile_info.password.as_str()));
            let auth = mm_auth(data_profile_info.authType);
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

        let bp = match BearerProxy::builder(mp.inner().connection())
            .path(bearer_path.clone())
            .cache_properties(zbus::proxy::CacheProperties::No)
            .build()
            .await
        {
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

        let link = connected_link(&bp).await;
        let mut state = sharedmut!(&self);
        // A previous ModemManager instance can reuse the same DBus path.
        // Never configure or delete the replacement modem's bearer.
        let same_binding = state.modem_bound && state.binding == binding;
        let usable = link.filter(|link| {
            if !same_binding || state.active_bearers.values().any(|b| b.ifname == link.ifname) {
                warn!("setupDataCall: stale modem or interface already in use");
                return false;
            }
            info!("setupDataCall: link ready families={} routes={} dns={}",
                link.addresses.len(), link.gateways.len(), link.dnses.len());
            configure_interface(&link.ifname, link.mtu_v4.max(link.mtu_v6), &link.addresses)
        });
        let Some(DataLink { ifname, pdp_type, addresses, dnses, gateways, mtu_v4, mtu_v6 }) = usable else {
            drop(state);
            error!("setupDataCall: missing interface, missing address or link setup failed");
            if same_binding {
                let _ = bp.disconnect().await;
                let _ = mp.delete_bearer(&bearer_path.as_ref()).await;
            }
            let fail = SetupDataCallResult {
                cause: DataCallFailCause::ERROR_UNSPECIFIED,
                suggestedRetryTime: 5000,
                cid: -1,
                ..Default::default()
            };
            return okay!(&self, serial, setupDataCallResponse, &fail);
        };
        let dnn = data_profile_info.trafficDescriptor.dnn.clone()
            .or_else(|| Some(data_profile_info.apn.clone()));
        let cid = state.next_cid.max(1);
        state.next_cid = cid + 1;
        let watcher = spawn(watch_call(self.shared.clone(), mp.clone(), binding, cid, bearer_path.clone()));
        let active = ActiveBearer {
            cid, watcher, bearer_path, ifname, pdp_type, addresses, dnses, gateways, mtu_v4, mtu_v6, dnn,
        };
        let result = active.to_result();
        state.active_bearers.insert(cid, active);
        info!("setupDataCall: CONNECTED cid={} ipv4={} ipv6={}",
            cid, pdp_type != PdpProtocolType::IPV6, pdp_type != PdpProtocolType::IP);
        if let Some(ind) = &state.indication {
            let _ = ind.dataCallListChanged(RadioIndicationType::UNSOLICITED, &state.current_call_list());
        }
        drop(state);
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
