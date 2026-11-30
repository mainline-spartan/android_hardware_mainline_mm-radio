/*
 * mm-radio HAL (https://github.com/GloDroid/mm-radio)
 *
 * SPDX-License-Identifier: GPL-3.0-only
 * Copyright (C) 2023 The GloDroid Project
 */

use crate::{
    mm_zbus::{consts::*, mm_modem_proxy::ModemProxy, mm_sim_proxy::SimProxy},
    utils::{
        error::Error,
        iradio::{
            declare_async_iradio, def, entry_check, not_implemented, okay, shared, sharedmut,
        },
    },
};
use android_hardware_radio::aidl::android::hardware::radio::{
    RadioAccessFamily::*, RadioIndicationType::*, RadioTechnology::*,
};
use android_hardware_radio_modem::aidl::android::hardware::radio::modem::{
    DeviceStateType::*, HardwareConfig::*, HardwareConfigModem::*, HardwareConfigSim::*,
    IRadioModem::*, IRadioModemIndication::*, IRadioModemResponse::*, NvItem::*, NvWriteItem::*,
    RadioCapability::*, RadioState::*, ResetNvType::*,
};
use crate::utils::binder_async::{block_on, spawn};
use futures::StreamExt;
use tokio::sync::RwLock;
use binder::{BinderFeatures, Strong};
use futures::{select, FutureExt};
use log::info;
use std::sync::Arc;
use zbus::export::async_trait::async_trait;

#[derive(Default)]
pub struct RadioModemShared {
    modem_bound: bool,
    response: Option<binder::Strong<dyn IRadioModemResponse>>,
    indication: Option<binder::Strong<dyn IRadioModemIndication>>,

    modem_proxy: Option<ModemProxy<'static>>,
    sim_proxy: Option<SimProxy<'static>>,

    radio_capability: RadioCapability,
    desired_power_on: bool,
    ril_connected_sent: bool,
}

#[derive(Default)]
pub struct RadioModem {
    pub shared: Arc<RwLock<RadioModemShared>>,
}

impl RadioModemShared {
    pub(crate) fn bind(
        shared_in: &Arc<RwLock<RadioModemShared>>,
        modem_proxy: &ModemProxy<'static>,
    ) -> Result<(), Error> {
        /* Setup shared structure */
        {
            let mut shared = block_on(shared_in.write());
            shared.modem_proxy = Some(modem_proxy.clone());
            let conn = modem_proxy.inner().connection();
            let sim_path = block_on(modem_proxy.sim());
            if let Ok(sim_path) = sim_path {
                shared.sim_proxy = Some(block_on(SimProxy::builder(conn).path(sim_path).build())?);
            }
            shared.modem_bound = true;
        }
        /* Register listeners */
        let shared = shared_in.clone();
        spawn(async move {
            let result: Result<(), Error> = async {
                let mm_modem_c =
                    shared.read().await.modem_proxy.as_ref().ok_or(Error::noneopt())?.clone();
                let mut st_prop = mm_modem_c.receive_state_changed().await;
                let mut unlock_prop = mm_modem_c.receive_unlock_required_changed().await;
                loop {
                    select! {
                        e = st_prop.next().fuse() => {
                            let state = e.ok_or(Error::noneopt())?.get().await?;
                            info!("Signal: {}", state);
                            shared.read().await.notify_radio_state().await?;
                            if state == mm_modem_state::DISABLED && shared.read().await.desired_power_on {
                                let unlock_req = mm_modem_c.unlock_required().await.unwrap_or(1);
                                if !matches!(unlock_req, 2 | 4) {
                                    info!("RadioModem: modem unlocked & disabled with desired_power_on=true, enabling");
                                    let mp = mm_modem_c.clone();
                                    spawn(async move { let _ = mp.enable(true).await; });
                                }
                            }
                        },
                        e = unlock_prop.next().fuse() => {
                            let unlock_req = e.ok_or(Error::noneopt())?.get().await?;
                            if !matches!(unlock_req, 2 | 4) && shared.read().await.desired_power_on {
                                let state = mm_modem_c.state().await.unwrap_or(0);
                                if state == mm_modem_state::DISABLED {
                                    info!("RadioModem: unlock_required={} with desired_power_on=true, enabling", unlock_req);
                                    let mp = mm_modem_c.clone();
                                    spawn(async move { let _ = mp.enable(true).await; });
                                }
                            }
                        },
                        complete => break,
                    };
                }

                info!("Exit");
            
                Ok(())
            }.await;
            result.unwrap_or_else(|e| e.log());
        });
        /* Notify the framework */
        let auto_enable = {
            let mut shared = block_on(shared_in.write());
            block_on(shared.notify_framework())?;
            shared.desired_power_on
        };
        /* If Android already requested radio ON (e.g. before SIM PIN unlock caused a reprobe),
         * automatically enable the newly bound unlocked modem. */
        if auto_enable {
            let mp = modem_proxy.clone();
            let shared_c = shared_in.clone();
            spawn(async move {
                let unlock_req = mp.unlock_required().await.unwrap_or(1);
                let state = mp.state().await.unwrap_or(0);
                let still_desired = shared_c.read().await.desired_power_on;
                if still_desired && !matches!(unlock_req, 2 | 4) && state < mm_modem_state::ENABLED {
                    info!("RadioModem::bind: auto-enabling unlocked modem (desired_power_on=true)");
                    let _ = mp.enable(true).await;
                }
            });
        }
        Ok(())
    }

    pub(crate) fn unbind(shared_in: &Arc<RwLock<RadioModemShared>>) -> Result<(), Error> {
        let mut shared = block_on(shared_in.write());
        shared.modem_bound = false;
        shared.modem_proxy = None;
        shared.sim_proxy = None;
        Ok(())
    }

    pub fn is_initialized(&self) -> bool {
        self.response.is_some() && self.indication.is_some() && self.modem_proxy.is_some()
    }

    async fn notify_radio_state(&self) -> Result<(), Error> {
        if !self.is_initialized() {
            return Ok(());
        }
        let ind = self.indication.as_ref().ok_or(Error::noneopt())?;
        let state = self.modem_proxy.as_ref().ok_or(Error::noneopt())?.state().await?;
        let enabled = state >= mm_modem_state::ENABLED;
        ind.radioStateChanged(
            RadioIndicationType::UNSOLICITED,
            if enabled { RadioState::ON } else { RadioState::OFF },
        )?;
        Ok(())
    }

    pub(crate) async fn notify_framework(&mut self) -> Result<(), Error> {
        if !self.is_initialized() {
            return Ok(());
        }
        let ind = self.indication.as_ref().ok_or(Error::noneopt())?;
        ind.radioCapabilityIndication(RadioIndicationType::UNSOLICITED, &self.radio_capability)?;
        // Only send rilConnected once per setResponseFunctions; re-sending it on modem reprobe
        // makes Android's RIL issue a spurious setRadioPower(false) that races with auto-enable.
        if !self.ril_connected_sent {
            ind.rilConnected(RadioIndicationType::UNSOLICITED)?;
            self.ril_connected_sent = true;
        }
        self.notify_radio_state().await?;
        Ok(())
    }
}

#[async_trait]
impl IRadioModemAsyncServer for RadioModem {
    async fn enableModem(&self, serial: i32, _on: bool) -> binder::Result<()> {
        not_implemented!(&self, serial, enableModemResponse)
    }
    async fn getBasebandVersion(&self, serial: i32) -> binder::Result<()> {
        entry_check!(&self, serial, getBasebandVersionResponse, "");
        okay!(&self, serial, getBasebandVersionResponse, "10000")
    }
    async fn getDeviceIdentity(&self, serial: i32) -> binder::Result<()> {
        entry_check!(&self, serial, getDeviceIdentityResponse, "", "", "", "");
        if shared!(&self).sim_proxy.is_none() {
            return okay!(&self, serial, getDeviceIdentityResponse, "", "", "", "");
        }
        let imei: Result<String, Error> = async {
            let shared = shared!(&self);
            let sim_proxy = shared.sim_proxy.as_ref().ok_or(Error::noneopt())?;
            Ok(sim_proxy.sim_identifier().await?)
        }.await;
        let imei = imei?;
        okay!(&self, serial, getDeviceIdentityResponse, imei.as_str(), "00", "00", "00")
    }

    async fn getHardwareConfig(&self, serial: i32) -> binder::Result<()> {
        entry_check!(&self, serial, getHardwareConfigResponse, def());
        let hc = vec![
            HardwareConfig {
                r#type: TYPE_MODEM,
                uuid: "MODEM-UUID".to_string(),
                state: STATE_ENABLED,
                modem: vec![HardwareConfigModem {
                    maxDataCalls: 1,
                    maxStandby: 1,
                    maxVoiceCalls: 1,
                    rilModel: 0,
                    rat: RadioTechnology(
                        RadioAccessFamily::GSM.0
                            | RadioAccessFamily::GPRS.0
                            | RadioAccessFamily::EDGE.0
                            | RadioAccessFamily::UMTS.0
                            | RadioAccessFamily::HSDPA.0
                            | RadioAccessFamily::HSUPA.0
                            | RadioAccessFamily::HSPA.0
                            | RadioAccessFamily::HSPAP.0
                            | RadioAccessFamily::LTE.0,
                    ),
                }],
                ..Default::default()
            },
            HardwareConfig {
                r#type: TYPE_SIM,
                uuid: "SIM-UUID".to_string(),
                state: STATE_ENABLED,
                sim: vec![HardwareConfigSim { modemUuid: "MODEM-UUID".to_string() }],
                ..Default::default()
            },
        ];
        okay!(&self, serial, getHardwareConfigResponse, &hc)
    }

    async fn getModemActivityInfo(&self, serial: i32) -> binder::Result<()> {
        not_implemented!(&self, serial, getModemActivityInfoResponse, &def())
    }
    async fn getModemStackStatus(&self, serial: i32) -> binder::Result<()> {
        entry_check!(&self, serial, getModemStackStatusResponse, def());
        okay!(&self, serial, getModemStackStatusResponse, true)
    }
    async fn getRadioCapability(&self, serial: i32) -> binder::Result<()> {
        entry_check!(&self, serial, getRadioCapabilityResponse, &def());
        let rc = shared!(&self).radio_capability.clone();
        okay!(&self, serial, getRadioCapabilityResponse, &rc)
    }
    async fn nvReadItem(&self, serial: i32, _: NvItem) -> binder::Result<()> {
        not_implemented!(&self, serial, nvReadItemResponse, "")
    }
    async fn nvResetConfig(&self, serial: i32, _: ResetNvType) -> binder::Result<()> {
        not_implemented!(&self, serial, nvResetConfigResponse)
    }
    async fn nvWriteCdmaPrl(&self, serial: i32, _: &[u8]) -> binder::Result<()> {
        not_implemented!(&self, serial, nvWriteCdmaPrlResponse)
    }
    async fn nvWriteItem(&self, serial: i32, _: &NvWriteItem) -> binder::Result<()> {
        not_implemented!(&self, serial, nvWriteItemResponse)
    }

    async fn requestShutdown(&self, serial: i32) -> binder::Result<()> {
        not_implemented!(&self, serial, requestShutdownResponse)
    }

    async fn responseAcknowledgement(&self) -> binder::Result<()> {
        Ok(())
    }

    async fn sendDeviceState(
        &self,
        serial: i32,
        _: DeviceStateType,
        _: bool,
    ) -> binder::Result<()> {
        not_implemented!(&self, serial, sendDeviceStateResponse)
    }

    async fn setRadioCapability(&self, serial: i32, rc: &RadioCapability) -> binder::Result<()> {
        entry_check!(&self, serial, setRadioCapabilityResponse, &def());
        sharedmut!(&self).radio_capability = RadioCapability {
            session: rc.session,
            phase: rc.phase,
            raf: rc.raf,
            logicalModemUuid: rc.logicalModemUuid.clone(),
            status: rc.status,
        };
        let shared = shared!(&self);
        okay!(&self, serial, setRadioCapabilityResponse, &shared.radio_capability)
    }

    async fn setRadioPower(
        &self,
        serial: i32,
        power_on: bool,
        _for_emergency_call: bool,
        _preferred_for_emergency_call: bool,
    ) -> binder::Result<()> {
        // Record desired power state even if modem is momentarily unbound during SIM PIN reprobe
        {
            let mut shared = sharedmut!(&self);
            shared.desired_power_on = power_on;
        }
        entry_check!(&self, serial, setRadioPowerResponse);
        info!("RadioModem: setRadioPower: {}", power_on);

        let shared = self.shared.clone();
        spawn(async move {
            let result: Result<(), Error> = async {
                let shared = shared.read().await;
                let mp = shared.modem_proxy.clone().ok_or(Error::noneopt())?;
                // Don't enable a PIN/PUK-locked modem; supplyIccPinForApp enables it after unlock.
                // MMModemLock: 2 = SIM_PIN, 4 = SIM_PUK (3 = SIM_PIN2 does not block registration).
                if power_on && matches!(mp.unlock_required().await.unwrap_or(1), 2 | 4) {
                    info!("setRadioPower(true) deferred: SIM is locked");
                    return Ok(());
                }
                mp.enable(power_on).await?;
                Ok(())
            }.await;
            result.unwrap_or_else(|e| e.log());
        });

        okay!(&self, serial, setRadioPowerResponse)
    }

    async fn setResponseFunctions(
        &self,
        radio_response: &binder::Strong<dyn IRadioModemResponse>,
        radio_indication: &binder::Strong<dyn IRadioModemIndication>,
    ) -> binder::Result<()> {
        info!("RadioModem: setResponseFunctions");

        let mut shared = sharedmut!(&self);
        shared.response = Some(radio_response.clone());
        shared.indication = Some(radio_indication.clone());
        shared.ril_connected_sent = false;

        shared.radio_capability = RadioCapability {
            logicalModemUuid: "com.mm-radio.lm0".to_string(),
            phase: PHASE_CONFIGURED,
            raf: RadioAccessFamily::GSM.0
                | RadioAccessFamily::GPRS.0
                | RadioAccessFamily::EDGE.0
                | RadioAccessFamily::UMTS.0
                | RadioAccessFamily::HSDPA.0
                | RadioAccessFamily::HSUPA.0
                | RadioAccessFamily::HSPA.0
                | RadioAccessFamily::HSPAP.0
                | RadioAccessFamily::LTE.0,
            status: STATUS_SUCCESS,
            session: 0,
        };

        shared.notify_framework().await?;

        Ok(())
    }

    async fn getImei(&self, serial: i32) -> binder::Result<()> {
        use android_hardware_radio_modem::aidl::android::hardware::radio::modem::ImeiInfo::{
            ImeiInfo, ImeiType::ImeiType,
        };
        entry_check!(&self, serial, getImeiResponse, None);
        let shared = shared!(&self);
        let imei = if let Some(mp) = &shared.modem_proxy {
            mp.equipment_identifier().await.unwrap_or_default()
        } else {
            String::new()
        };
        let info = ImeiInfo { r#type: ImeiType::PRIMARY, imei, svn: "01".to_string() };
        okay!(&self, serial, getImeiResponse, Some(&info))
    }
}

declare_async_iradio!(RadioModem, IRadioModem, BnRadioModem);
