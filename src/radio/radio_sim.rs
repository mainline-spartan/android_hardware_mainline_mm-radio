/*
 * mm-radio HAL (https://github.com/GloDroid/mm-radio)
 *
 * SPDX-License-Identifier: GPL-3.0-only
 * Copyright (C) 2023 The GloDroid Project
 */

use crate::{
    mm_zbus::{mm_modem_proxy::ModemProxy, mm_sim_proxy::SimProxy},
    utils::{
        error::Error,
        iradio::{
            declare_async_iradio, def, entry_check, invalid_arg, not_implemented, okay, resp_err,
            shared, sharedmut,
        },
    },
};
use android_hardware_radio::aidl::android::hardware::radio::{
    RadioError::RadioError, RadioIndicationType::RadioIndicationType,
};
use android_hardware_radio_sim::aidl::android::hardware::radio::sim::{
    AppStatus::*, CardPowerState::*, CardStatus::*, CarrierRestrictions::*,
    CdmaSubscriptionSource::*, IRadioSim::*, IRadioSimIndication::*, IRadioSimResponse::*,
    IccIo::*, IccIoResult::IccIoResult, ImsiEncryptionInfo::*, PersoSubstate::*, PhonebookRecordInfo::*, PinState::*,
    SelectUiccSub::*, SimApdu::*, SimLockMultiSimPolicy::*,
};

use crate::utils::binder_async::{block_on, spawn};
use tokio::sync::RwLock;
use binder::{BinderFeatures, Strong};
use log::info;
use std::sync::Arc;
use zbus::export::async_trait::async_trait;

use super::{fake_icc_profile, qmi_uim};

#[derive(Default)]
pub struct RadioSimShared {
    modem_bound: bool,
    response: Option<binder::Strong<dyn IRadioSimResponse>>,
    indication: Option<binder::Strong<dyn IRadioSimIndication>>,

    modem_proxy: Option<ModemProxy<'static>>,
    sim_proxy: Option<SimProxy<'static>>,

    uiccapp_enabled: bool,
    card_power_state: CardPowerState,
}

#[derive(Default)]
pub struct RadioSim {
    pub shared: Arc<RwLock<RadioSimShared>>,
}

impl RadioSimShared {
    pub(crate) fn bind(
        shared_in: &Arc<RwLock<RadioSimShared>>,
        modem_proxy: &ModemProxy<'static>,
    ) -> Result<(), Error> {
        /* Setup shared structure */
        {
            let mut shared = block_on(shared_in.write());
            shared.modem_bound = true;
            shared.modem_proxy = Some(modem_proxy.clone());
            let conn = modem_proxy.inner().connection();
            let sim_path = block_on(modem_proxy.sim());
            if let Ok(sim_path) = sim_path {
                shared.sim_proxy = Some(block_on(SimProxy::builder(conn).path(sim_path).build())?);
            }
        }
        /* Notify framework */
        {
            let shared = block_on(shared_in.read());
            shared.notify_framework()?;
        }
        Ok(())
    }

    pub(crate) fn unbind(shared_in: &Arc<RwLock<RadioSimShared>>) -> Result<(), Error> {
        {
            let mut shared = block_on(shared_in.write());
            shared.modem_proxy = None;
            shared.sim_proxy = None;
            shared.modem_bound = false;
        }
        let shared = block_on(shared_in.read());
        shared.notify_framework()?;
        Ok(())
    }

    fn applications_visible(&self) -> bool {
        self.sim_proxy.is_some() && self.uiccapp_enabled
            && self.card_power_state == CardPowerState::POWER_UP
    }

    fn is_initialized(&self) -> bool {
        self.response.is_some() && self.indication.is_some() && self.modem_proxy.is_some()
    }

    fn notify_framework(&self) -> Result<(), Error> {
        if !self.is_initialized() {
            return Ok(());
        }
        let ind = self.indication.as_ref().ok_or(Error::noneopt())?;
        ind.simStatusChanged(RadioIndicationType::UNSOLICITED)?;
        ind.subscriptionStatusChanged(
            RadioIndicationType::UNSOLICITED, self.applications_visible(),
        )?;
        Ok(())
    }
}

#[async_trait]
impl IRadioSimAsyncServer for RadioSim {
    async fn areUiccApplicationsEnabled(&self, serial: i32) -> binder::Result<()> {
        entry_check!(&self, serial, areUiccApplicationsEnabledResponse, false);
        let enabled = shared!(&self).uiccapp_enabled;
        okay!(&self, serial, areUiccApplicationsEnabledResponse, enabled)
    }
    async fn changeIccPin2ForApp(
        &self,
        serial: i32,
        _old_pin2: &str,
        _new_pin2: &str,
        _aid: &str,
    ) -> binder::Result<()> {
        not_implemented!(&self, serial, changeIccPin2ForAppResponse, 0)
    }
    async fn changeIccPinForApp(
        &self,
        serial: i32,
        _old_pin: &str,
        _new_pin: &str,
        _aid: &str,
    ) -> binder::Result<()> {
        not_implemented!(&self, serial, changeIccPinForAppResponse, 0)
    }
    async fn enableUiccApplications(&self, serial: i32, enable: bool) -> binder::Result<()> {
        entry_check!(&self, serial, enableUiccApplicationsResponse);
        // GsmCdmaPhone caches the indication, not the solicited response. UiccProfile
        // also needs a fresh card status to transition between NOT_READY and LOADED.
        let (response, indication, changed, visible) = {
            let mut shared = sharedmut!(&self);
            if shared.sim_proxy.is_none() {
                drop(shared);
                return resp_err!(&self, serial, RadioError::SIM_ABSENT, enableUiccApplicationsResponse);
            }
            let changed = shared.uiccapp_enabled != enable;
            shared.uiccapp_enabled = enable;
            (shared.response.clone(), shared.indication.clone(), changed, shared.applications_visible())
        };
        response.ok_or(binder::StatusCode::NO_INIT)?
            .enableUiccApplicationsResponse(&crate::utils::iradio::resp_ok(serial))?;
        if changed {
            let ind = indication.ok_or(binder::StatusCode::NO_INIT)?;
            ind.uiccApplicationsEnablementChanged(RadioIndicationType::UNSOLICITED, enable)?;
            ind.simStatusChanged(RadioIndicationType::UNSOLICITED)?;
            ind.subscriptionStatusChanged(RadioIndicationType::UNSOLICITED, visible)?;
        }
        Ok(())
    }
    async fn getAllowedCarriers(&self, serial: i32) -> binder::Result<()> {
        not_implemented!(&self, serial, getAllowedCarriersResponse, &def(), def())
    }
    async fn getCdmaSubscription(&self, serial: i32) -> binder::Result<()> {
        not_implemented!(&self, serial, getCdmaSubscriptionResponse, "", def(), def(), def(), def())
    }
    async fn getCdmaSubscriptionSource(&self, serial: i32) -> binder::Result<()> {
        entry_check!(&self, serial, getCdmaSubscriptionSourceResponse, def());
        okay!(&self, serial, getCdmaSubscriptionSourceResponse, CdmaSubscriptionSource::RUIM_SIM)
    }
    async fn getFacilityLockForApp(
        &self,
        serial: i32,
        _facility: &str,
        _password: &str,
        _service_class: i32,
        _app_id: &str,
    ) -> binder::Result<()> {
        not_implemented!(&self, serial, getFacilityLockForAppResponse, 0)
    }
    async fn getIccCardStatus(&self, serial: i32) -> binder::Result<()> {
        entry_check!(&self, serial, getIccCardStatusResponse, &def());

        let cs: Result<CardStatus, Error> = async {
            let shared = shared!(&self);
            let sim_proxy = shared.sim_proxy.as_ref().ok_or(Error::noneopt())?;
            // Keep the physical card and ICCID available even with apps disabled.
            let present = sim_proxy.active().await?;
            let mut cs = CardStatus {
                cardState: if present { STATE_PRESENT } else { STATE_ABSENT },
                universalPinState: PinState::UNKNOWN,
                gsmUmtsSubscriptionAppIndex: -1,
                cdmaSubscriptionAppIndex: -1,
                imsSubscriptionAppIndex: -1,
                iccid: sim_proxy.sim_identifier().await?.to_string(),
                eid: sim_proxy.eid().await?,
                ..Default::default()
            };
            if present && shared.applications_visible() {
                let unlock_req = if let Some(mp) = &shared.modem_proxy {
                    mp.unlock_required().await.unwrap_or(1)
                } else {
                    1
                };
                // MMModemLock: 1 = NONE, 2 = SIM_PIN, 3 = SIM_PIN2, 4 = SIM_PUK
                let (app_state, pin1_state) = match unlock_req {
                    2 => (APP_STATE_PIN, PinState::ENABLED_NOT_VERIFIED),
                    4 => (APP_STATE_PUK, PinState::ENABLED_BLOCKED),
                    _ => {
                        let imsi = sim_proxy.imsi().await.unwrap_or_default();
                        if imsi.is_empty() {
                            (APP_STATE_DETECTED, PinState::ENABLED_VERIFIED)
                        } else {
                            (APP_STATE_READY, PinState::ENABLED_VERIFIED)
                        }
                    }
                };
                match qmi_uim::get_card_apps().await {
                    Ok(qapps) if !qapps.is_empty() => {
                        for (idx, qa) in qapps.into_iter().enumerate() {
                            if (qa.app_type == APP_TYPE_USIM || qa.app_type == APP_TYPE_SIM)
                                && cs.gsmUmtsSubscriptionAppIndex < 0
                            {
                                cs.gsmUmtsSubscriptionAppIndex = idx as i32;
                            }
                            if qa.app_type == APP_TYPE_ISIM && cs.imsSubscriptionAppIndex < 0 {
                                cs.imsSubscriptionAppIndex = idx as i32;
                            }
                            cs.applications.push(AppStatus {
                                appType: qa.app_type,
                                appState: qa.app_state,
                                aidPtr: qa.aid,
                                pin1: qa.pin1,
                                pin2: qa.pin2,
                                ..Default::default()
                            });
                        }
                    }
                    Err(e) => {
                        log::warn!("qmi_uim::get_card_apps fallback to MM USIM: {e}");
                        cs.applications.push(AppStatus {
                            appType: APP_TYPE_USIM,
                            appState: app_state,
                            pin1: pin1_state,
                            pin2: PinState::UNKNOWN,
                            ..Default::default()
                        });
                        cs.gsmUmtsSubscriptionAppIndex = 0;
                    }
                    _ => {
                        cs.applications.push(AppStatus {
                            appType: APP_TYPE_USIM,
                            appState: app_state,
                            pin1: pin1_state,
                            pin2: PinState::UNKNOWN,
                            ..Default::default()
                        });
                        cs.gsmUmtsSubscriptionAppIndex = 0;
                    }
                }
            }
            Ok(cs)
        }.await;
        let cs = cs?;
        okay!(&self, serial, getIccCardStatusResponse, &cs)
    }
    async fn getImsiForApp(&self, serial: i32, _aid: &str) -> binder::Result<()> {
        entry_check!(&self, serial, getImsiForAppResponse, "");
        let imsi: Result<String, Error> = async {
            let shared = shared!(&self);
            let sim_proxy = shared.sim_proxy.as_ref().ok_or(Error::noneopt())?;
                Ok(sim_proxy.imsi().await?)
            }.await;
        let imsi = imsi?;
        okay!(&self, serial, getImsiForAppResponse, imsi.as_str())
    }
    async fn getSimPhonebookCapacity(&self, serial: i32) -> binder::Result<()> {
        not_implemented!(&self, serial, getSimPhonebookCapacityResponse, &def())
    }
    async fn getSimPhonebookRecords(&self, serial: i32) -> binder::Result<()> {
        not_implemented!(&self, serial, getSimPhonebookRecordsResponse)
    }
    async fn iccCloseLogicalChannel(&self, serial: i32, channel_id: i32) -> binder::Result<()> {
        if channel_id <= 0 {
            return invalid_arg!(&self, serial, iccCloseLogicalChannelResponse);
        }
        entry_check!(&self, serial, iccCloseLogicalChannelResponse);
        if let Err(e) = qmi_uim::close_logical_channel(channel_id).await {
            log::warn!("qmi_uim::close_logical_channel({channel_id}) failed: {e}");
        }
        okay!(&self, serial, iccCloseLogicalChannelResponse)
    }

    async fn iccIoForApp(&self, serial: i32, icc_io: &IccIo) -> binder::Result<()> {
        entry_check!(&self, serial, iccIoForAppResponse, &def());
        // SIMRecords reads EF_ICCID independently of getIccCardStatus.
        // Keep subscriber data out of logs and release the lock before D-Bus I/O.
        let mut identifier = None;
        if fake_icc_profile::is_iccid_read(icc_io) {
            let sim = shared!(&self).sim_proxy.clone();
            if let Some(proxy) = sim {
                identifier = proxy.sim_identifier().await.ok();
            }
        }
        let icc_resp = fake_icc_profile::get_default_sim_io(icc_io, identifier.as_deref());
        if icc_resp.sw1 == 0x6A && icc_resp.sw2 == 0x82 && !icc_io.aid.is_empty() {
            match qmi_uim::icc_io(icc_io).await {
                Ok(qresp) => return okay!(&self, serial, iccIoForAppResponse, &qresp),
                Err(e) => log::warn!("qmi_uim::icc_io({:#x}, {:#x}) failed: {e}", icc_io.command, icc_io.fileId),
            }
        }
        okay!(&self, serial, iccIoForAppResponse, &icc_resp)
    }
    async fn iccOpenLogicalChannel(&self, serial: i32, aid: &str, p2: i32) -> binder::Result<()> {
        entry_check!(&self, serial, iccOpenLogicalChannelResponse, 0, &[]);
        match qmi_uim::open_logical_channel(aid, p2).await {
            Ok((ch, select_resp)) => {
                okay!(&self, serial, iccOpenLogicalChannelResponse, ch, &select_resp)
            }
            Err(e) => {
                log::warn!("qmi_uim::open_logical_channel({aid}) failed: {e}");
                resp_err!(&self, serial, RadioError::MISSING_RESOURCE, iccOpenLogicalChannelResponse, 0, &[])
            }
        }
    }
    async fn iccTransmitApduBasicChannel(
        &self,
        serial: i32,
        message: &SimApdu,
    ) -> binder::Result<()> {
        entry_check!(&self, serial, iccTransmitApduBasicChannelResponse, &def());
        let apdu = match build_apdu(message) {
            Ok(a) => a,
            Err(_) => return invalid_arg!(&self, serial, iccTransmitApduBasicChannelResponse, &def()),
        };
        match qmi_uim::send_apdu(0, apdu).await {
            Ok((sw1, sw2, data)) => {
                let res = IccIoResult {
                    sw1: sw1 as i32,
                    sw2: sw2 as i32,
                    simResponse: qmi_uim::hex_encode(&data),
                };
                okay!(&self, serial, iccTransmitApduBasicChannelResponse, &res)
            }
            Err(e) => {
                log::warn!("qmi_uim::send_apdu basic failed: {e}");
                resp_err!(&self, serial, RadioError::GENERIC_FAILURE, iccTransmitApduBasicChannelResponse, &def())
            }
        }
    }
    async fn iccTransmitApduLogicalChannel(
        &self,
        serial: i32,
        message: &SimApdu,
    ) -> binder::Result<()> {
        entry_check!(&self, serial, iccTransmitApduLogicalChannelResponse, &def());
        if message.sessionId <= 0 {
            return invalid_arg!(&self, serial, iccTransmitApduLogicalChannelResponse, &def());
        }
        let apdu = match build_apdu(message) {
            Ok(a) => a,
            Err(_) => return invalid_arg!(&self, serial, iccTransmitApduLogicalChannelResponse, &def()),
        };
        match qmi_uim::send_apdu(message.sessionId as u8, apdu).await {
            Ok((sw1, sw2, data)) => {
                let res = IccIoResult {
                    sw1: sw1 as i32,
                    sw2: sw2 as i32,
                    simResponse: qmi_uim::hex_encode(&data),
                };
                okay!(&self, serial, iccTransmitApduLogicalChannelResponse, &res)
            }
            Err(e) => {
                log::warn!("qmi_uim::send_apdu logical({}) failed: {e}", message.sessionId);
                resp_err!(&self, serial, RadioError::GENERIC_FAILURE, iccTransmitApduLogicalChannelResponse, &def())
            }
        }
    }
    async fn reportStkServiceIsRunning(&self, serial: i32) -> binder::Result<()> {
        entry_check!(&self, serial, reportStkServiceIsRunningResponse);
        okay!(&self, serial, reportStkServiceIsRunningResponse)
    }
    async fn requestIccSimAuthentication(
        &self,
        serial: i32,
        auth_context: i32,
        auth_data: &str,
        aid: &str,
    ) -> binder::Result<()> {
        entry_check!(&self, serial, requestIccSimAuthenticationResponse, &def());
        match qmi_uim::sim_authenticate(auth_context, auth_data, aid).await {
            Ok((sw1, sw2, sim_response)) => {
                let res = IccIoResult {
                    sw1: sw1 as i32,
                    sw2: sw2 as i32,
                    simResponse: sim_response,
                };
                okay!(&self, serial, requestIccSimAuthenticationResponse, &res)
            }
            Err(e) => {
                log::warn!("qmi_uim::sim_authenticate failed: {e}");
                resp_err!(&self, serial, RadioError::GENERIC_FAILURE, requestIccSimAuthenticationResponse, &def())
            }
        }
    }
    async fn responseAcknowledgement(&self) -> binder::Result<()> {
        Ok(())
    }
    async fn sendEnvelope(&self, serial: i32, _contents: &str) -> binder::Result<()> {
        not_implemented!(&self, serial, sendEnvelopeResponse, "")
    }
    async fn sendEnvelopeWithStatus(&self, serial: i32, _contents: &str) -> binder::Result<()> {
        not_implemented!(&self, serial, sendEnvelopeWithStatusResponse, &def())
    }
    async fn sendTerminalResponseToSim(&self, serial: i32, _contents: &str) -> binder::Result<()> {
        not_implemented!(&self, serial, sendTerminalResponseToSimResponse)
    }
    async fn setAllowedCarriers(
        &self,
        serial: i32,
        _carriers: &CarrierRestrictions,
        _multi_sim_policy: SimLockMultiSimPolicy,
    ) -> binder::Result<()> {
        not_implemented!(&self, serial, setAllowedCarriersResponse)
    }
    async fn setCarrierInfoForImsiEncryption(
        &self,
        serial: i32,
        _imsi_encryption_info: &ImsiEncryptionInfo,
    ) -> binder::Result<()> {
        not_implemented!(&self, serial, setCarrierInfoForImsiEncryptionResponse)
    }
    async fn setCdmaSubscriptionSource(
        &self,
        serial: i32,
        _cdma_sub: CdmaSubscriptionSource,
    ) -> binder::Result<()> {
        not_implemented!(&self, serial, setCdmaSubscriptionSourceResponse)
    }
    async fn setFacilityLockForApp(
        &self,
        serial: i32,
        _facility: &str,
        _lock_state: bool,
        _password: &str,
        _service_class: i32,
        _app_id: &str,
    ) -> binder::Result<()> {
        not_implemented!(&self, serial, setFacilityLockForAppResponse, 0)
    }
    async fn setSimCardPower(&self, serial: i32, power_up: CardPowerState) -> binder::Result<()> {
        entry_check!(&self, serial, setSimCardPowerResponse);
        sharedmut!(&self).card_power_state = power_up;
        okay!(&self, serial, setSimCardPowerResponse)
    }
    async fn setUiccSubscription(
        &self,
        serial: i32,
        _uicc_sub: &SelectUiccSub,
    ) -> binder::Result<()> {
        not_implemented!(&self, serial, setUiccSubscriptionResponse)
    }
    async fn supplyIccPin2ForApp(
        &self,
        serial: i32,
        _pin2: &str,
        _aid: &str,
    ) -> binder::Result<()> {
        not_implemented!(&self, serial, supplyIccPin2ForAppResponse, 0)
    }
    async fn supplyIccPinForApp(&self, serial: i32, pin: &str, _aid: &str) -> binder::Result<()> {
        entry_check!(&self, serial, supplyIccPinForAppResponse, -1);
        let (sim_proxy, modem_proxy) = {
            let shared = shared!(&self);
            (shared.sim_proxy.clone(), shared.modem_proxy.clone())
        };
        let Some(sim_proxy) = sim_proxy else {
            return resp_err!(&self, serial, RadioError::SIM_ABSENT, supplyIccPinForAppResponse, -1);
        };
        match sim_proxy.send_pin(pin).await {
            Ok(()) => {
                if let Some(mp) = modem_proxy {
                    spawn(async move {
                        let _ = mp.enable(true).await;
                    });
                }
                {
                    let shared = shared!(&self);
                    let _ = shared.notify_framework();
                }
                okay!(&self, serial, supplyIccPinForAppResponse, -1)
            }
            Err(_) => {
                let retries = if let Some(mp) = modem_proxy {
                    mp.unlock_retries().await.ok().and_then(|m| m.get(&2).copied()).unwrap_or(0)
                        as i32
                } else {
                    0
                };
                resp_err!(
                    &self,
                    serial,
                    RadioError::PASSWORD_INCORRECT,
                    supplyIccPinForAppResponse,
                    retries
                )
            }
        }
    }
    async fn supplyIccPuk2ForApp(
        &self,
        serial: i32,
        _puk2: &str,
        _pin2: &str,
        _aid: &str,
    ) -> binder::Result<()> {
        resp_err!(&self, serial, RadioError::PASSWORD_INCORRECT, supplyIccPuk2ForAppResponse, 0)
    }
    async fn supplyIccPukForApp(
        &self,
        serial: i32,
        puk: &str,
        pin: &str,
        _aid: &str,
    ) -> binder::Result<()> {
        entry_check!(&self, serial, supplyIccPukForAppResponse, -1);
        let (sim_proxy, modem_proxy) = {
            let shared = shared!(&self);
            (shared.sim_proxy.clone(), shared.modem_proxy.clone())
        };
        let Some(sim_proxy) = sim_proxy else {
            return resp_err!(&self, serial, RadioError::SIM_ABSENT, supplyIccPukForAppResponse, -1);
        };
        match sim_proxy.send_puk(puk, pin).await {
            Ok(()) => {
                if let Some(mp) = modem_proxy {
                    spawn(async move {
                        let _ = mp.enable(true).await;
                    });
                }
                {
                    let shared = shared!(&self);
                    let _ = shared.notify_framework();
                }
                okay!(&self, serial, supplyIccPukForAppResponse, -1)
            }
            Err(_) => {
                let retries = if let Some(mp) = modem_proxy {
                    mp.unlock_retries().await.ok().and_then(|m| m.get(&4).copied()).unwrap_or(0)
                        as i32
                } else {
                    0
                };
                resp_err!(
                    &self,
                    serial,
                    RadioError::PASSWORD_INCORRECT,
                    supplyIccPukForAppResponse,
                    retries
                )
            }
        }
    }
    async fn supplySimDepersonalization(
        &self,
        serial: i32,
        _perso_type: PersoSubstate,
        _control_key: &str,
    ) -> binder::Result<()> {
        not_implemented!(&self, serial, supplySimDepersonalizationResponse, def(), def())
    }
    async fn updateSimPhonebookRecords(
        &self,
        serial: i32,
        _record_info: &PhonebookRecordInfo,
    ) -> binder::Result<()> {
        not_implemented!(&self, serial, updateSimPhonebookRecordsResponse, 0)
    }
    async fn setResponseFunctions(
        &self,
        radio_response: &binder::Strong<dyn IRadioSimResponse>,
        radio_indication: &binder::Strong<dyn IRadioSimIndication>,
    ) -> binder::Result<()> {
        info!("RadioSim::setResponseFunctions");

        let mut shared = sharedmut!(&self);
        // Replacing Binder callbacks must not turn a disabled subscription back on.
        if shared.response.is_none() {
            shared.uiccapp_enabled = true;
            shared.card_power_state = CardPowerState::POWER_UP;
        }
        shared.response = Some(radio_response.clone());
        shared.indication = Some(radio_indication.clone());
        shared.notify_framework()?;

        Ok(())
    }
    async fn iccCloseLogicalChannelWithSessionInfo(
        &self,
        serial: i32,
        _session_info: &android_hardware_radio_sim::aidl::android::hardware::radio::sim::SessionInfo::SessionInfo,
    ) -> binder::Result<()> {
        not_implemented!(&self, serial, iccCloseLogicalChannelWithSessionInfoResponse)
    }
}

declare_async_iradio!(RadioSim, IRadioSim, BnRadioSim);

fn build_apdu(msg: &SimApdu) -> Result<Vec<u8>, String> {
    let mut apdu = vec![
        msg.cla as u8,
        msg.instruction as u8,
        msg.p1 as u8,
        msg.p2 as u8,
    ];
    if !msg.data.is_empty() {
        let data = qmi_uim::hex_decode(&msg.data)?;
        apdu.push(msg.p3 as u8);
        apdu.extend_from_slice(&data);
    } else if msg.p3 >= 0 {
        apdu.push(msg.p3 as u8);
    }
    Ok(apdu)
}
