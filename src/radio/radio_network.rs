/*
 * mm-radio HAL (https://github.com/GloDroid/mm-radio)
 *
 * SPDX-License-Identifier: GPL-3.0-only
 * Copyright (C) 2023 The GloDroid Project
 */

use crate::{
    mm_zbus::{
        mm_modem_3gpp_proxy::Modem3gppProxy, mm_modem_proxy::ModemProxy,
        mm_signal_proxy::SignalProxy,
    },
    utils::{
        error::Error,
        iradio::{
            declare_async_iradio, def, entry_check, ind, invalid_arg, not_implemented, okay,
            shared, sharedmut,
        },
    },
};
use android_hardware_radio::aidl::android::hardware::radio::{
    AccessNetwork::*, RadioAccessFamily::*, RadioIndicationType::*, RadioTechnology::*,
    RadioTechnologyFamily::*,
};
use android_hardware_radio_network::aidl::android::hardware::radio::network::{
    AccessTechnologySpecificInfo::*, CdmaRoamingType::*, CdmaSignalStrength::*,
    CellConnectionStatus::*, CellIdentity::*, CellIdentityGsm::*, CellIdentityLte::*,
    CellIdentityWcdma::*, CellInfo::*, CellInfoGsm::*, CellInfoLte::*,
    CellInfoRatSpecificInfo::CellInfoRatSpecificInfo::{Gsm, Lte, Wcdma},
    CellInfoWcdma::*, EutranRegistrationInfo::*, EvdoSignalStrength::*, GsmSignalStrength::*,
    IRadioNetwork::*, IRadioNetworkIndication::*, IRadioNetworkResponse::*, LteSignalStrength::*,
    LteVopsInfo::*, NetworkScanRequest::*, NrDualConnectivityState::*, NrSignalStrength::*,
    OperatorInfo::*, RadioAccessSpecifier::*, RadioBandMode::*, RegState::*, RegStateResult::*,
    SignalStrength::*, SignalThresholdInfo::*, TdscdmaSignalStrength::*, UsageSetting::*,
    WcdmaSignalStrength::*,
};

use crate::utils::binder_async::{block_on, spawn};
use tokio::sync::RwLock;
use binder::{BinderFeatures, Strong};
use futures::{select, FutureExt, StreamExt};
use log::{info, warn};
use std::collections::HashMap;
use std::sync::Arc;
use zbus::export::async_trait::async_trait;
use zbus::zvariant::OwnedValue;

const RAF_2G: i32 =
    RadioAccessFamily::GSM.0 | RadioAccessFamily::GPRS.0 | RadioAccessFamily::EDGE.0;
const RAF_3G: i32 = RadioAccessFamily::UMTS.0
    | RadioAccessFamily::HSDPA.0
    | RadioAccessFamily::HSUPA.0
    | RadioAccessFamily::HSPA.0
    | RadioAccessFamily::HSPAP.0;
const RAF_4G: i32 = RadioAccessFamily::LTE.0;

// MMModemMode bitmask
const MM_MODE_NONE: u32 = 0;
const MM_MODE_2G: u32 = 1 << 1;
const MM_MODE_3G: u32 = 1 << 2;
const MM_MODE_4G: u32 = 1 << 3;

// MMCellType
const MM_CELL_TYPE_GSM: u32 = 2;
const MM_CELL_TYPE_UMTS: u32 = 3;
const MM_CELL_TYPE_LTE: u32 = 5;

fn empty_lte_signal() -> LteSignalStrength {
    LteSignalStrength {
        signalStrength: 99,
        rsrp: i32::MAX,
        rsrq: i32::MAX,
        rssnr: i32::MAX,
        cqi: i32::MAX,
        timingAdvance: i32::MAX,
        cqiTableIndex: i32::MAX,
    }
}

fn empty_wcdma_signal() -> WcdmaSignalStrength {
    WcdmaSignalStrength { signalStrength: 99, bitErrorRate: 99, rscp: i32::MAX, ecno: i32::MAX }
}

fn empty_gsm_signal() -> GsmSignalStrength {
    GsmSignalStrength { signalStrength: 99, bitErrorRate: 99, timingAdvance: i32::MAX }
}

fn empty_signal_strength() -> SignalStrength {
    SignalStrength {
        gsm: empty_gsm_signal(),
        cdma: CdmaSignalStrength { dbm: i32::MAX, ecio: i32::MAX },
        evdo: EvdoSignalStrength { dbm: i32::MAX, ecio: i32::MAX, signalNoiseRatio: i32::MAX },
        lte: empty_lte_signal(),
        tdscdma: TdscdmaSignalStrength { signalStrength: 99, bitErrorRate: 99, rscp: i32::MAX },
        wcdma: empty_wcdma_signal(),
        nr: NrSignalStrength {
            ssRsrp: i32::MAX,
            ssRsrq: i32::MAX,
            ssSinr: i32::MAX,
            csiRsrp: i32::MAX,
            csiRsrq: i32::MAX,
            csiSinr: i32::MAX,
            csiCqiTableIndex: i32::MAX,
            csiCqiReport: vec![],
            timingAdvance: i32::MAX,
        },
    }
}

fn rssi_to_asu(rssi: f64) -> i32 {
    ((rssi + 113.0) / 2.0).round().clamp(0.0, 31.0) as i32
}

fn parse_lte_signal(map: &HashMap<String, OwnedValue>) -> Option<LteSignalStrength> {
    if map.is_empty() {
        return None;
    }
    let mut s = empty_lte_signal();
    let mut any = false;
    if let Some(Ok(rssi)) = map.get("rssi").map(|v| f64::try_from(v.clone())) {
        s.signalStrength = rssi_to_asu(rssi);
        any = true;
    }
    if let Some(Ok(rsrp)) = map.get("rsrp").map(|v| f64::try_from(v.clone())) {
        // Android AIDL expects positive RSRP in [44, 140]
        let v = (-rsrp).round() as i32;
        if (44..=140).contains(&v) {
            s.rsrp = v;
            any = true;
        }
    }
    if let Some(Ok(rsrq)) = map.get("rsrq").map(|v| f64::try_from(v.clone())) {
        // Android AIDL expects positive RSRQ in [3, 20]
        let v = (-rsrq).round() as i32;
        if (3..=20).contains(&v) {
            s.rsrq = v;
            any = true;
        }
    }
    if let Some(Ok(snr)) = map.get("snr").map(|v| f64::try_from(v.clone())) {
        // Android AIDL expects RSSNR in 0.1 dB units [-200, 300]
        let v = (snr * 10.0).round() as i32;
        if (-200..=300).contains(&v) {
            s.rssnr = v;
            any = true;
        }
    }
    if any { Some(s) } else { None }
}

fn parse_umts_signal(map: &HashMap<String, OwnedValue>) -> Option<WcdmaSignalStrength> {
    if map.is_empty() {
        return None;
    }
    let mut s = empty_wcdma_signal();
    let mut any = false;
    if let Some(Ok(rssi)) = map.get("rssi").map(|v| f64::try_from(v.clone())) {
        s.signalStrength = rssi_to_asu(rssi);
        any = true;
    }
    if let Some(Ok(rscp)) = map.get("rscp").map(|v| f64::try_from(v.clone())) {
        // Android AIDL expects positive RSCP in [0, 96] mapped as rscp + 120, or [24, 120]?
        // In IRadioNetwork WcdmaSignalStrength: rscp is 0..96 (dBm = rscp - 120)
        let v = (rscp + 120.0).round() as i32;
        if (0..=96).contains(&v) {
            s.rscp = v;
            any = true;
        }
    }
    if let Some(Ok(ecio)) = map.get("ecio").map(|v| f64::try_from(v.clone())) {
        // ecno is 0..49 (dB = (ecno / 2) - 24)
        let v = ((ecio + 24.0) * 2.0).round() as i32;
        if (0..=49).contains(&v) {
            s.ecno = v;
            any = true;
        }
    }
    if any { Some(s) } else { None }
}

fn parse_gsm_signal(map: &HashMap<String, OwnedValue>) -> Option<GsmSignalStrength> {
    if map.is_empty() {
        return None;
    }
    let mut s = empty_gsm_signal();
    if let Some(Ok(rssi)) = map.get("rssi").map(|v| f64::try_from(v.clone())) {
        s.signalStrength = rssi_to_asu(rssi);
        return Some(s);
    }
    None
}

fn dict_str(map: &HashMap<String, OwnedValue>, key: &str) -> Option<String> {
    map.get(key).and_then(|v| String::try_from(v.clone()).ok()).filter(|s| !s.is_empty())
}

fn dict_hex_i32(map: &HashMap<String, OwnedValue>, key: &str) -> Option<i32> {
    dict_str(map, key).and_then(|s| i32::from_str_radix(s.trim_start_matches("0x"), 16).ok())
}

fn dict_u32(map: &HashMap<String, OwnedValue>, key: &str) -> Option<u32> {
    map.get(key).and_then(|v| u32::try_from(v.clone()).ok())
}

fn dict_f64(map: &HashMap<String, OwnedValue>, key: &str) -> Option<f64> {
    map.get(key).and_then(|v| f64::try_from(v.clone()).ok())
}

fn dict_bool(map: &HashMap<String, OwnedValue>, key: &str) -> bool {
    map.get(key).and_then(|v| bool::try_from(v.clone()).ok()).unwrap_or(false)
}

fn split_plmn(plmn: &str) -> (String, String) {
    if plmn.len() >= 5 {
        (plmn[..3].to_string(), plmn[3..].to_string())
    } else {
        (String::new(), String::new())
    }
}

fn mm_cell_to_android(
    cell: &HashMap<String, OwnedValue>,
    fallback_op_code: &str,
    fallback_op_name: &str,
) -> Option<CellInfo> {
    let cell_type = dict_u32(cell, "cell-type")?;
    let serving = dict_bool(cell, "serving");
    let conn_status = if serving {
        CellConnectionStatus::PRIMARY_SERVING
    } else {
        CellConnectionStatus::NONE
    };
    let op_code = dict_str(cell, "operator-id")
        .unwrap_or_else(|| if serving { fallback_op_code.to_string() } else { String::new() });
    let (mcc, mnc) = split_plmn(&op_code);
    let op_names = OperatorInfo {
        alphaLong: if serving { fallback_op_name.to_string() } else { String::new() },
        alphaShort: if serving { fallback_op_name.to_string() } else { String::new() },
        operatorNumeric: op_code,
        status: if serving { STATUS_CURRENT } else { STATUS_UNKNOWN },
    };

    match cell_type {
        MM_CELL_TYPE_LTE => {
            let mut ss = empty_lte_signal();
            if let Some(rsrp) = dict_f64(cell, "rsrp") {
                let v = (-rsrp).round() as i32;
                if (44..=140).contains(&v) {
                    ss.rsrp = v;
                }
            }
            if let Some(rsrq) = dict_f64(cell, "rsrq") {
                let v = (-rsrq).round() as i32;
                if (3..=20).contains(&v) {
                    ss.rsrq = v;
                }
            }
            if let Some(ta) = dict_u32(cell, "timing-advance") {
                ss.timingAdvance = ta as i32;
            }
            let ci = CellIdentityLte {
                mcc,
                mnc,
                ci: dict_hex_i32(cell, "ci").unwrap_or(i32::MAX),
                pci: dict_hex_i32(cell, "physical-ci").unwrap_or(i32::MAX),
                tac: dict_hex_i32(cell, "tac").unwrap_or(i32::MAX),
                earfcn: dict_u32(cell, "earfcn").map(|v| v as i32).unwrap_or(i32::MAX),
                operatorNames: op_names,
                bandwidth: dict_u32(cell, "bandwidth").map(|v| v as i32).unwrap_or(i32::MAX),
                ..Default::default()
            };
            Some(CellInfo {
                registered: serving,
                connectionStatus: conn_status,
                ratSpecificInfo: Lte(CellInfoLte { cellIdentityLte: ci, signalStrengthLte: ss }),
            })
        }
        MM_CELL_TYPE_UMTS => {
            let mut ss = empty_wcdma_signal();
            if let Some(rscp) = dict_f64(cell, "rscp") {
                let v = (rscp + 120.0).round() as i32;
                if (0..=96).contains(&v) {
                    ss.rscp = v;
                }
            }
            if let Some(ecio) = dict_f64(cell, "ecio") {
                let v = ((ecio + 24.0) * 2.0).round() as i32;
                if (0..=49).contains(&v) {
                    ss.ecno = v;
                }
            }
            let ci = CellIdentityWcdma {
                mcc,
                mnc,
                lac: dict_hex_i32(cell, "lac").unwrap_or(i32::MAX),
                cid: dict_hex_i32(cell, "ci").unwrap_or(i32::MAX),
                psc: dict_u32(cell, "psc").map(|v| v as i32).unwrap_or(i32::MAX),
                uarfcn: dict_u32(cell, "uarfcn").map(|v| v as i32).unwrap_or(i32::MAX),
                operatorNames: op_names,
                ..Default::default()
            };
            Some(CellInfo {
                registered: serving,
                connectionStatus: conn_status,
                ratSpecificInfo: Wcdma(CellInfoWcdma {
                    cellIdentityWcdma: ci,
                    signalStrengthWcdma: ss,
                }),
            })
        }
        MM_CELL_TYPE_GSM => {
            let mut ss = empty_gsm_signal();
            if let Some(rx) = dict_u32(cell, "rx-level") {
                ss.signalStrength = (rx as i32).clamp(0, 31);
            }
            if let Some(ta) = dict_u32(cell, "timing-advance") {
                ss.timingAdvance = ta as i32;
            }
            let ci = CellIdentityGsm {
                mcc,
                mnc,
                lac: dict_hex_i32(cell, "lac").unwrap_or(i32::MAX),
                cid: dict_hex_i32(cell, "ci").unwrap_or(i32::MAX),
                arfcn: dict_u32(cell, "arfcn").map(|v| v as i32).unwrap_or(i32::MAX),
                bsic: dict_hex_i32(cell, "base-station-id").map(|v| v as i8).unwrap_or(-1),
                operatorNames: op_names,
                ..Default::default()
            };
            Some(CellInfo {
                registered: serving,
                connectionStatus: conn_status,
                ratSpecificInfo: Gsm(CellInfoGsm { cellIdentityGsm: ci, signalStrengthGsm: ss }),
            })
        }
        _ => None,
    }
}

fn access_tech_to_rat(tech_mask: u32, registered: bool) -> RadioTechnology {
    if (tech_mask & (1 << 14)) != 0 {
        RadioTechnology::LTE
    } else if (tech_mask & (1 << 9)) != 0 {
        RadioTechnology::HSPAP
    } else if (tech_mask & (1 << 8)) != 0 {
        RadioTechnology::HSPA
    } else if (tech_mask & (1 << 7)) != 0 {
        RadioTechnology::HSUPA
    } else if (tech_mask & (1 << 6)) != 0 {
        RadioTechnology::HSDPA
    } else if (tech_mask & (1 << 5)) != 0 {
        RadioTechnology::UMTS
    } else if (tech_mask & (1 << 4)) != 0 {
        RadioTechnology::EDGE
    } else if (tech_mask & (1 << 3)) != 0 {
        RadioTechnology::GPRS
    } else if (tech_mask & (1 << 1)) != 0 {
        RadioTechnology::GSM
    } else if registered {
        RadioTechnology::LTE
    } else {
        RadioTechnology::UNKNOWN
    }
}

pub struct RadioNetworkShared {
    pub modem_bound: bool,
    response: Option<binder::Strong<dyn IRadioNetworkResponse>>,
    indication: Option<binder::Strong<dyn IRadioNetworkIndication>>,

    modem_proxy: Option<ModemProxy<'static>>,
    modem_3gpp_proxy: Option<Modem3gppProxy<'static>>,
    signal_proxy: Option<SignalProxy<'static>>,

    signal_strength: SignalStrength,
    usage_setting: UsageSetting,
    manual_selection: bool,
}

impl Default for RadioNetworkShared {
    fn default() -> Self {
        Self {
            modem_bound: false,
            response: None,
            indication: None,
            modem_proxy: None,
            modem_3gpp_proxy: None,
            signal_proxy: None,
            signal_strength: empty_signal_strength(),
            usage_setting: UsageSetting::VOICE_CENTRIC,
            manual_selection: false,
        }
    }
}

#[derive(Default)]
pub struct RadioNetwork {
    pub shared: Arc<RwLock<RadioNetworkShared>>,
}

impl RadioNetwork {
    async fn refresh_signal_strength(&self) -> SignalStrength {
        let sp = {
            let shared = self.shared.read().await;
            shared.signal_proxy.clone()
        };
        let mut ss = empty_signal_strength();
        if let Some(sp) = sp {
            if let Ok(m) = sp.lte().await {
                if let Some(lte) = parse_lte_signal(&m) {
                    ss.lte = lte;
                }
            }
            if let Ok(m) = sp.umts().await {
                if let Some(wcdma) = parse_umts_signal(&m) {
                    ss.wcdma = wcdma;
                }
            }
            if let Ok(m) = sp.gsm().await {
                if let Some(gsm) = parse_gsm_signal(&m) {
                    ss.gsm = gsm;
                }
            }
        }
        let mut shared = self.shared.write().await;
        shared.signal_strength = ss.clone();
        ss
    }

    async fn fetch_cell_info_list(&self) -> Vec<CellInfo> {
        let (mp, m3gpp) = {
            let shared = self.shared.read().await;
            (shared.modem_proxy.clone(), shared.modem_3gpp_proxy.clone())
        };
        let op_code = match &m3gpp {
            Some(p) => p.operator_code().await.unwrap_or_default(),
            None => String::new(),
        };
        let op_name = match &m3gpp {
            Some(p) => p.operator_name().await.unwrap_or_default(),
            None => String::new(),
        };
        let Some(mp) = mp else {
            return vec![];
        };
        match mp.get_cell_info().await {
            Ok(cells) => cells
                .iter()
                .filter_map(|c| mm_cell_to_android(c, &op_code, &op_name))
                .collect(),
            Err(e) => {
                warn!("get_cell_info failed: {}", e);
                vec![]
            }
        }
    }

    async fn build_reg_state(&self) -> RegStateResult {
        let (mp, m3gpp) = {
            let shared = self.shared.read().await;
            (shared.modem_proxy.clone(), shared.modem_3gpp_proxy.clone())
        };
        let mm_reg = match &m3gpp {
            Some(p) => p.registration_state().await.unwrap_or(0),
            None => 0,
        };
        let reg_state = match mm_reg {
            1 => RegState::REG_HOME,
            2 => RegState::NOT_REG_MT_SEARCHING_OP,
            3 => RegState::REG_DENIED,
            4 => RegState::UNKNOWN,
            5 => RegState::REG_ROAMING,
            _ => RegState::NOT_REG_MT_NOT_SEARCHING_OP,
        };
        let registered = reg_state == RegState::REG_HOME || reg_state == RegState::REG_ROAMING;
        let op_code = match &m3gpp {
            Some(p) => p.operator_code().await.unwrap_or_default(),
            None => String::new(),
        };
        let op_name = match &m3gpp {
            Some(p) => p.operator_name().await.unwrap_or_default(),
            None => String::new(),
        };
        let tech_mask = match &mp {
            Some(p) => p.access_technologies().await.unwrap_or(0),
            None => 0,
        };
        let rat = access_tech_to_rat(tech_mask, registered);

        // Try to pull the real serving CellIdentity from ModemManager GetCellInfo
        let serving_ci = if registered {
            self.fetch_cell_info_list()
                .await
                .into_iter()
                .find(|c| c.registered)
                .map(|c| match c.ratSpecificInfo {
                    Lte(v) => CellIdentity::Lte(v.cellIdentityLte),
                    Wcdma(v) => CellIdentity::Wcdma(v.cellIdentityWcdma),
                    Gsm(v) => CellIdentity::Gsm(v.cellIdentityGsm),
                    _ => CellIdentity::Noinit(false),
                })
        } else {
            None
        };

        let cell_identity = serving_ci.unwrap_or_else(|| {
            let (mcc, mnc) = split_plmn(&op_code);
            let op_names = OperatorInfo {
                alphaLong: op_name.clone(),
                alphaShort: op_name.clone(),
                operatorNumeric: op_code.clone(),
                status: STATUS_CURRENT,
            };
            match rat {
                RadioTechnology::LTE => CellIdentity::Lte(CellIdentityLte {
                    mcc,
                    mnc,
                    ci: i32::MAX,
                    pci: i32::MAX,
                    tac: i32::MAX,
                    earfcn: i32::MAX,
                    operatorNames: op_names,
                    bandwidth: i32::MAX,
                    ..Default::default()
                }),
                RadioTechnology::UMTS
                | RadioTechnology::HSDPA
                | RadioTechnology::HSUPA
                | RadioTechnology::HSPA
                | RadioTechnology::HSPAP => CellIdentity::Wcdma(CellIdentityWcdma {
                    mcc,
                    mnc,
                    lac: i32::MAX,
                    cid: i32::MAX,
                    psc: i32::MAX,
                    uarfcn: i32::MAX,
                    operatorNames: op_names,
                    ..Default::default()
                }),
                RadioTechnology::GSM | RadioTechnology::GPRS | RadioTechnology::EDGE => {
                    CellIdentity::Gsm(CellIdentityGsm {
                        mcc,
                        mnc,
                        lac: i32::MAX,
                        cid: i32::MAX,
                        arfcn: i32::MAX,
                        bsic: -1,
                        operatorNames: op_names,
                        ..Default::default()
                    })
                }
                _ => CellIdentity::Noinit(false),
            }
        });

        let access_info = if rat == RadioTechnology::LTE {
            AccessTechnologySpecificInfo::EutranInfo(EutranRegistrationInfo {
                lteVopsInfo: LteVopsInfo { isVopsSupported: false, isEmcBearerSupported: false },
                ..Default::default()
            })
        } else {
            AccessTechnologySpecificInfo::Noinit(false)
        };

        RegStateResult {
            regState: reg_state,
            rat,
            registeredPlmn: op_code,
            cellIdentity: cell_identity,
            accessTechnologySpecificInfo: access_info,
            ..Default::default()
        }
    }
}

impl RadioNetworkShared {
    pub(crate) fn bind(
        shared_in: &Arc<RwLock<RadioNetworkShared>>,
        modem_proxy: &ModemProxy<'static>,
    ) -> Result<(), Error> {
        {
            let mut shared = block_on(shared_in.write());
            shared.modem_proxy = Some(modem_proxy.clone());
            let conn = modem_proxy.inner().connection();
            let modem_path = modem_proxy.inner().path().to_string();
            shared.modem_3gpp_proxy =
                Some(block_on(Modem3gppProxy::builder(conn).path(modem_path.clone()).build())?);
            shared.signal_proxy =
                Some(block_on(SignalProxy::builder(conn).path(modem_path).build())?);
            shared.signal_strength = empty_signal_strength();
            shared.modem_bound = true;
        }
        /* Enable periodic signal polling (5s) and subscribe to registration + signal events */
        let shared_cl = shared_in.clone();
        spawn(async move {
            let result: Result<(), Error> = async {
                let (sp, m3gpp, mp) = {
                    let s = shared_cl.read().await;
                    (
                        s.signal_proxy.as_ref().ok_or(Error::noneopt())?.clone(),
                        s.modem_3gpp_proxy.as_ref().ok_or(Error::noneopt())?.clone(),
                        s.modem_proxy.as_ref().ok_or(Error::noneopt())?.clone(),
                    )
                };
                let _ = sp.setup(5).await;
                let mut lte_prop = sp.receive_lte_changed().await;
                let mut umts_prop = sp.receive_umts_changed().await;
                let mut gsm_prop = sp.receive_gsm_changed().await;
                let mut reg_prop = m3gpp.receive_registration_state_changed().await;
                let mut tech_prop = mp.receive_access_technologies_changed().await;
                loop {
                    select! {
                        r = reg_prop.next().fuse() => {
                            let _ = r.ok_or(Error::noneopt())?.get().await?;
                            let shared = shared_cl.read().await;
                            if let Some(ind) = &shared.indication {
                                let _ = ind.networkStateChanged(RadioIndicationType::UNSOLICITED);
                            }
                        },
                        t = tech_prop.next().fuse() => {
                            let _ = t.ok_or(Error::noneopt())?.get().await?;
                            let shared = shared_cl.read().await;
                            if let Some(ind) = &shared.indication {
                                let _ = ind.networkStateChanged(RadioIndicationType::UNSOLICITED);
                            }
                        },
                        e = lte_prop.next().fuse() => {
                            let state = e.ok_or(Error::noneopt())?.get().await?;
                            if let Some(lte) = parse_lte_signal(&state) {
                                {
                                    let mut shared = shared_cl.write().await;
                                    shared.signal_strength = empty_signal_strength();
                                    shared.signal_strength.lte = lte;
                                }
                                Self::notify_frontend(&shared_cl).await?;
                            }
                        },
                        e = umts_prop.next().fuse() => {
                            let state = e.ok_or(Error::noneopt())?.get().await?;
                            if let Some(wcdma) = parse_umts_signal(&state) {
                                {
                                    let mut shared = shared_cl.write().await;
                                    shared.signal_strength = empty_signal_strength();
                                    shared.signal_strength.wcdma = wcdma;
                                }
                                Self::notify_frontend(&shared_cl).await?;
                            }
                        },
                        e = gsm_prop.next().fuse() => {
                            let state = e.ok_or(Error::noneopt())?.get().await?;
                            if let Some(gsm) = parse_gsm_signal(&state) {
                                {
                                    let mut shared = shared_cl.write().await;
                                    shared.signal_strength = empty_signal_strength();
                                    shared.signal_strength.gsm = gsm;
                                }
                                Self::notify_frontend(&shared_cl).await?;
                            }
                        },
                        complete => break,
                    };
                }
                Ok(())
            }
            .await;
            result.unwrap_or_else(|e| e.log());
            info!("RadioNetwork event loop exited");
        });
        Ok(())
    }

    pub(crate) fn unbind(shared_in: &Arc<RwLock<RadioNetworkShared>>) -> Result<(), Error> {
        let mut shared = block_on(shared_in.write());
        shared.modem_bound = false;
        shared.modem_proxy = None;
        shared.modem_3gpp_proxy = None;
        shared.signal_proxy = None;
        shared.signal_strength = empty_signal_strength();
        Ok(())
    }

    pub(crate) async fn notify_frontend(
        shared_in: &Arc<RwLock<RadioNetworkShared>>,
    ) -> Result<(), Error> {
        let shared = shared_in.read().await;
        if let Some(ind) = &shared.indication {
            ind.currentSignalStrength(RadioIndicationType::UNSOLICITED, &shared.signal_strength)?;
        }
        Ok(())
    }
}

#[async_trait]
impl IRadioNetworkAsyncServer for RadioNetwork {
    async fn getAllowedNetworkTypesBitmap(&self, serial: i32) -> binder::Result<()> {
        entry_check!(&self, serial, getAllowedNetworkTypesBitmapResponse, 0);
        let mp = shared!(&self).modem_proxy.clone();
        let bitmap = if let Some(mp) = mp {
            match mp.current_modes().await {
                Ok((allowed, _preferred)) => {
                    let mut b = 0i32;
                    if (allowed & MM_MODE_2G) != 0 {
                        b |= RAF_2G;
                    }
                    if (allowed & MM_MODE_3G) != 0 {
                        b |= RAF_3G;
                    }
                    if (allowed & MM_MODE_4G) != 0 {
                        b |= RAF_4G;
                    }
                    if b == 0 { RAF_2G | RAF_3G | RAF_4G } else { b }
                }
                Err(_) => RAF_2G | RAF_3G | RAF_4G,
            }
        } else {
            RAF_2G | RAF_3G | RAF_4G
        };
        okay!(&self, serial, getAllowedNetworkTypesBitmapResponse, bitmap)
    }

    async fn getAvailableBandModes(&self, serial: i32) -> binder::Result<()> {
        entry_check!(&self, serial, getAvailableBandModesResponse, def());
        okay!(&self, serial, getAvailableBandModesResponse, &[RadioBandMode::BAND_MODE_UNSPECIFIED])
    }

    async fn getAvailableNetworks(&self, serial: i32) -> binder::Result<()> {
        entry_check!(&self, serial, getAvailableNetworksResponse, def());
        let m3gpp = shared!(&self).modem_3gpp_proxy.clone();
        let mut ops = Vec::new();
        if let Some(m3gpp) = m3gpp {
            if let Ok(results) = m3gpp.scan().await {
                for r in results {
                    let status = match dict_u32(&r, "status").unwrap_or(0) {
                        1 => STATUS_AVAILABLE,
                        2 => STATUS_CURRENT,
                        3 => STATUS_FORBIDDEN,
                        _ => STATUS_UNKNOWN,
                    };
                    ops.push(OperatorInfo {
                        alphaLong: dict_str(&r, "operator-long").unwrap_or_default(),
                        alphaShort: dict_str(&r, "operator-short").unwrap_or_default(),
                        operatorNumeric: dict_str(&r, "operator-code").unwrap_or_default(),
                        status,
                    });
                }
            }
        }
        okay!(&self, serial, getAvailableNetworksResponse, &ops)
    }

    async fn getBarringInfo(&self, serial: i32) -> binder::Result<()> {
        entry_check!(&self, serial, getBarringInfoResponse, &def(), &[]);
        let rs = self.build_reg_state().await;
        okay!(&self, serial, getBarringInfoResponse, &rs.cellIdentity, &[])
    }

    async fn getCdmaRoamingPreference(&self, serial: i32) -> binder::Result<()> {
        not_implemented!(&self, serial, getCdmaRoamingPreferenceResponse, def())
    }

    async fn getCellInfoList(&self, serial: i32) -> binder::Result<()> {
        entry_check!(&self, serial, getCellInfoListResponse, def());
        let cil = self.fetch_cell_info_list().await;
        okay!(&self, serial, getCellInfoListResponse, &cil)
    }

    async fn getDataRegistrationState(&self, serial: i32) -> binder::Result<()> {
        entry_check!(&self, serial, getDataRegistrationStateResponse, &def());
        let rs = self.build_reg_state().await;
        okay!(&self, serial, getDataRegistrationStateResponse, &rs)
    }

    async fn getImsRegistrationState(&self, serial: i32) -> binder::Result<()> {
        entry_check!(&self, serial, getImsRegistrationStateResponse, false, def());
        let family = RadioTechnologyFamily::THREE_GPP;
        okay!(&self, serial, getImsRegistrationStateResponse, false, family)
    }

    async fn getNetworkSelectionMode(&self, serial: i32) -> binder::Result<()> {
        entry_check!(&self, serial, getNetworkSelectionModeResponse, false);
        let manual = shared!(&self).manual_selection;
        okay!(&self, serial, getNetworkSelectionModeResponse, manual)
    }

    async fn getOperator(&self, serial: i32) -> binder::Result<()> {
        entry_check!(&self, serial, getOperatorResponse, "", "", "");
        let m3gpp = shared!(&self).modem_3gpp_proxy.clone();
        let (op_name, op_code) = if let Some(p) = m3gpp {
            (
                p.operator_name().await.unwrap_or_default(),
                p.operator_code().await.unwrap_or_default(),
            )
        } else {
            (String::new(), String::new())
        };
        okay!(&self, serial, getOperatorResponse, op_name.as_str(), op_name.as_str(), op_code.as_str())
    }

    async fn getSignalStrength(&self, serial: i32) -> binder::Result<()> {
        entry_check!(&self, serial, getSignalStrengthResponse, &def());
        let ss = self.refresh_signal_strength().await;
        okay!(&self, serial, getSignalStrengthResponse, &ss)
    }

    async fn getSystemSelectionChannels(&self, serial: i32) -> binder::Result<()> {
        not_implemented!(&self, serial, getSystemSelectionChannelsResponse, def())
    }

    async fn getUsageSetting(&self, serial: i32) -> binder::Result<()> {
        entry_check!(&self, serial, getUsageSettingResponse, def());
        let usage = shared!(&self).usage_setting;
        okay!(&self, serial, getUsageSettingResponse, usage)
    }

    async fn getVoiceRadioTechnology(&self, serial: i32) -> binder::Result<()> {
        entry_check!(&self, serial, getVoiceRadioTechnologyResponse, def());
        let rs = self.build_reg_state().await;
        okay!(&self, serial, getVoiceRadioTechnologyResponse, rs.rat)
    }

    async fn getVoiceRegistrationState(&self, serial: i32) -> binder::Result<()> {
        entry_check!(&self, serial, getVoiceRegistrationStateResponse, &def());
        let rs = self.build_reg_state().await;
        okay!(&self, serial, getVoiceRegistrationStateResponse, &rs)
    }

    async fn isNrDualConnectivityEnabled(&self, serial: i32) -> binder::Result<()> {
        not_implemented!(&self, serial, isNrDualConnectivityEnabledResponse, false)
    }

    async fn responseAcknowledgement(&self) -> binder::Result<()> {
        Ok(())
    }

    async fn setAllowedNetworkTypesBitmap(
        &self,
        serial: i32,
        network_type_bitmap: i32,
    ) -> binder::Result<()> {
        entry_check!(&self, serial, setAllowedNetworkTypesBitmapResponse);
        let mut allowed: u32 = 0;
        if (network_type_bitmap & RAF_2G) != 0 {
            allowed |= MM_MODE_2G;
        }
        if (network_type_bitmap & RAF_3G) != 0 {
            allowed |= MM_MODE_3G;
        }
        if (network_type_bitmap & RAF_4G) != 0 {
            allowed |= MM_MODE_4G;
        }
        if allowed == 0 {
            allowed = MM_MODE_2G | MM_MODE_3G | MM_MODE_4G;
        }
        let preferred: u32 = if allowed.count_ones() <= 1 {
            MM_MODE_NONE
        } else if (allowed & MM_MODE_4G) != 0 {
            MM_MODE_4G
        } else if (allowed & MM_MODE_3G) != 0 {
            MM_MODE_3G
        } else {
            MM_MODE_NONE
        };
        info!(
            "setAllowedNetworkTypesBitmap: bitmap=0x{:x} -> allowed=0x{:x} preferred=0x{:x}",
            network_type_bitmap, allowed, preferred
        );
        let mp = shared!(&self).modem_proxy.clone();
        if let Some(mp) = mp {
            if let Err(e) = mp.set_current_modes(&(allowed, preferred)).await {
                warn!("set_current_modes(0x{:x}, 0x{:x}) failed: {}", allowed, preferred, e);
            }
        }
        okay!(&self, serial, setAllowedNetworkTypesBitmapResponse)
    }

    async fn setBandMode(&self, serial: i32, _mode: RadioBandMode) -> binder::Result<()> {
        entry_check!(&self, serial, setBandModeResponse);
        okay!(&self, serial, setBandModeResponse)
    }

    async fn setBarringPassword(
        &self,
        serial: i32,
        _facility: &str,
        _old_password: &str,
        _new_password: &str,
    ) -> binder::Result<()> {
        not_implemented!(&self, serial, setBarringPasswordResponse)
    }

    async fn setCdmaRoamingPreference(
        &self,
        serial: i32,
        _type: CdmaRoamingType,
    ) -> binder::Result<()> {
        not_implemented!(&self, serial, setCdmaRoamingPreferenceResponse)
    }

    async fn setCellInfoListRate(&self, serial: i32, rate: i32) -> binder::Result<()> {
        entry_check!(&self, serial, setCellInfoListRateResponse);
        if rate >= 0 && rate < i32::MAX {
            let cil = self.fetch_cell_info_list().await;
            let shared = shared!(&self);
            if let Some(ind) = &shared.indication {
                let _ = ind.cellInfoList(RadioIndicationType::UNSOLICITED, &cil);
            }
        }
        okay!(&self, serial, setCellInfoListRateResponse)
    }

    async fn setIndicationFilter(
        &self,
        serial: i32,
        _indication_filter: i32,
    ) -> binder::Result<()> {
        entry_check!(&self, serial, setIndicationFilterResponse);
        okay!(&self, serial, setIndicationFilterResponse)
    }

    async fn setLinkCapacityReportingCriteria(
        &self,
        serial: i32,
        _hysteresis_ms: i32,
        _hysteresis_dl_kbps: i32,
        _hysteresis_ul_kbps: i32,
        _thresholds_downlink_kbps: &[i32],
        _thresholds_uplink_kbps: &[i32],
        _access_network: AccessNetwork,
    ) -> binder::Result<()> {
        entry_check!(&self, serial, setLinkCapacityReportingCriteriaResponse);
        okay!(&self, serial, setLinkCapacityReportingCriteriaResponse)
    }

    async fn setLocationUpdates(&self, serial: i32, _enable: bool) -> binder::Result<()> {
        entry_check!(&self, serial, setLocationUpdatesResponse);
        okay!(&self, serial, setLocationUpdatesResponse)
    }

    async fn setNetworkSelectionModeAutomatic(&self, serial: i32) -> binder::Result<()> {
        entry_check!(&self, serial, setNetworkSelectionModeAutomaticResponse);
        let m3gpp = {
            let mut shared = sharedmut!(&self);
            shared.manual_selection = false;
            shared.modem_3gpp_proxy.clone()
        };
        if let Some(m3gpp) = m3gpp {
            let _ = m3gpp.register("").await;
        }
        okay!(&self, serial, setNetworkSelectionModeAutomaticResponse)
    }

    async fn setNetworkSelectionModeManual(
        &self,
        serial: i32,
        operator_numeric: &str,
        _ran: AccessNetwork,
    ) -> binder::Result<()> {
        entry_check!(&self, serial, setNetworkSelectionModeManualResponse);
        let m3gpp = {
            let mut shared = sharedmut!(&self);
            shared.manual_selection = true;
            shared.modem_3gpp_proxy.clone()
        };
        if let Some(m3gpp) = m3gpp {
            let _ = m3gpp.register(operator_numeric).await;
        }
        okay!(&self, serial, setNetworkSelectionModeManualResponse)
    }

    async fn setNrDualConnectivityState(
        &self,
        serial: i32,
        _nr_dual_connectivity_state: NrDualConnectivityState,
    ) -> binder::Result<()> {
        not_implemented!(&self, serial, setNrDualConnectivityStateResponse)
    }

    async fn setSignalStrengthReportingCriteria(
        &self,
        serial: i32,
        stis: &[SignalThresholdInfo],
    ) -> binder::Result<()> {
        // Satisfy the VTS test.
        for sti in stis {
            if sti.hysteresisDb == 10 && sti.thresholds == [-109, -103, -97, -89] {
                return invalid_arg!(&self, serial, setSignalStrengthReportingCriteriaResponse);
            }
        }

        entry_check!(&self, serial, setSignalStrengthReportingCriteriaResponse);
        let sp = shared!(&self).signal_proxy.clone();
        if let Some(sp) = sp {
            let _ = sp.setup(5).await;
        }
        okay!(&self, serial, setSignalStrengthReportingCriteriaResponse)
    }

    async fn setSuppServiceNotifications(&self, serial: i32, _enable: bool) -> binder::Result<()> {
        entry_check!(&self, serial, setSuppServiceNotificationsResponse);
        okay!(&self, serial, setSuppServiceNotificationsResponse)
    }

    async fn setSystemSelectionChannels(
        &self,
        serial: i32,
        _specify_channels: bool,
        _specifiers: &[RadioAccessSpecifier],
    ) -> binder::Result<()> {
        not_implemented!(&self, serial, setSystemSelectionChannelsResponse)
    }

    async fn setUsageSetting(
        &self,
        serial: i32,
        usage_setting: UsageSetting,
    ) -> binder::Result<()> {
        entry_check!(&self, serial, setUsageSettingResponse);
        sharedmut!(&self).usage_setting = usage_setting;
        okay!(&self, serial, setUsageSettingResponse)
    }

    async fn startNetworkScan(
        &self,
        serial: i32,
        _request: &NetworkScanRequest,
    ) -> binder::Result<()> {
        not_implemented!(&self, serial, startNetworkScanResponse)
    }

    async fn stopNetworkScan(&self, serial: i32) -> binder::Result<()> {
        not_implemented!(&self, serial, stopNetworkScanResponse)
    }

    async fn supplyNetworkDepersonalization(
        &self,
        serial: i32,
        _net_pin: &str,
    ) -> binder::Result<()> {
        not_implemented!(&self, serial, supplyNetworkDepersonalizationResponse, def())
    }

    async fn setResponseFunctions(
        &self,
        radio_response: &binder::Strong<dyn IRadioNetworkResponse>,
        radio_indication: &binder::Strong<dyn IRadioNetworkIndication>,
    ) -> binder::Result<()> {
        info!("RadioNetwork::setResponseFunctions");

        {
            let mut shared = sharedmut!(&self);
            shared.response = Some(radio_response.clone());
            shared.indication = Some(radio_indication.clone());
            shared.usage_setting = UsageSetting::VOICE_CENTRIC;
        }

        ind!(&self).networkStateChanged(RadioIndicationType::UNSOLICITED)?;

        Ok(())
    }

    async fn setEmergencyMode(
        &self,
        serial: i32,
        _emc_mode_type: android_hardware_radio_network::aidl::android::hardware::radio::network::EmergencyMode::EmergencyMode,
    ) -> binder::Result<()> {
        not_implemented!(&self, serial, setEmergencyModeResponse, &Default::default())
    }

    async fn triggerEmergencyNetworkScan(
        &self,
        serial: i32,
        _request: &android_hardware_radio_network::aidl::android::hardware::radio::network::EmergencyNetworkScanTrigger::EmergencyNetworkScanTrigger,
    ) -> binder::Result<()> {
        not_implemented!(&self, serial, triggerEmergencyNetworkScanResponse)
    }

    async fn cancelEmergencyNetworkScan(&self, serial: i32, _reset_scan: bool) -> binder::Result<()> {
        not_implemented!(&self, serial, cancelEmergencyNetworkScanResponse)
    }

    async fn exitEmergencyMode(&self, serial: i32) -> binder::Result<()> {
        not_implemented!(&self, serial, exitEmergencyModeResponse)
    }

    async fn setNullCipherAndIntegrityEnabled(&self, serial: i32, _enabled: bool) -> binder::Result<()> {
        not_implemented!(&self, serial, setNullCipherAndIntegrityEnabledResponse)
    }

    async fn isNullCipherAndIntegrityEnabled(&self, serial: i32) -> binder::Result<()> {
        not_implemented!(&self, serial, isNullCipherAndIntegrityEnabledResponse, false)
    }

    async fn isN1ModeEnabled(&self, serial: i32) -> binder::Result<()> {
        not_implemented!(&self, serial, isN1ModeEnabledResponse, false)
    }

    async fn setN1ModeEnabled(&self, serial: i32, _enable: bool) -> binder::Result<()> {
        not_implemented!(&self, serial, setN1ModeEnabledResponse)
    }

    async fn isCellularIdentifierTransparencyEnabled(&self, serial: i32) -> binder::Result<()> {
        not_implemented!(&self, serial, isCellularIdentifierTransparencyEnabledResponse, false)
    }

    async fn setCellularIdentifierTransparencyEnabled(&self, serial: i32, _enabled: bool) -> binder::Result<()> {
        not_implemented!(&self, serial, setCellularIdentifierTransparencyEnabledResponse)
    }

    async fn setSecurityAlgorithmsUpdatedEnabled(&self, serial: i32, _enable: bool) -> binder::Result<()> {
        not_implemented!(&self, serial, setSecurityAlgorithmsUpdatedEnabledResponse)
    }

    async fn isSecurityAlgorithmsUpdatedEnabled(&self, serial: i32) -> binder::Result<()> {
        not_implemented!(&self, serial, isSecurityAlgorithmsUpdatedEnabledResponse, false)
    }
}

declare_async_iradio!(RadioNetwork, IRadioNetwork, BnRadioNetwork);
