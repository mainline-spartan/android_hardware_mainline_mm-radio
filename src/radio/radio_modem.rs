/*
 * mm-radio HAL (https://github.com/GloDroid/mm-radio)
 *
 * SPDX-License-Identifier: GPL-3.0-only
 * Copyright (C) 2023 The GloDroid Project
 */

use super::network_modes;
use crate::{
    mm_zbus::{consts::*, mm_modem_proxy::ModemProxy},
    utils::{
        error::Error,
        iradio::{
            declare_async_iradio, def, entry_check, not_implemented, okay, shared, sharedmut,
        },
    },
};
use android_hardware_radio::aidl::android::hardware::radio::{
    RadioIndicationType::*, RadioTechnology::*,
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

    radio_capability: RadioCapability,
    hardware_raf: i32,
    desired_power_on: bool,
    binding_id: u64,
    retry_id: u64,
    retry_count: usize,
    ril_connected_sent: bool,
}

#[derive(Default)]
pub struct RadioModem {
    pub shared: Arc<RwLock<RadioModemShared>>,
}

// A failed Enable returns the modem to DISABLED. Do not immediately feed
// that signal back into another Enable while the device is still offline.
const RETRY_SECONDS: [u64; 4] = [5, 15, 30, 60];

impl RadioModemShared {
    pub(crate) fn bind(
        shared_in: &Arc<RwLock<RadioModemShared>>,
        modem_proxy: &ModemProxy<'static>,
    ) -> Result<(), Error> {
        let binding_id;
        let modes = block_on(modem_proxy.supported_modes()).unwrap_or_default();
        let caps = block_on(modem_proxy.current_capabilities()).unwrap_or_default();
        let raf = network_modes::to_raf(network_modes::supported(&modes, caps));
        info!("Modem mode combinations={} hardware RAF=0x{:x}", modes.len(), raf);
        /* Setup shared structure */
        {
            let mut shared = block_on(shared_in.write());
            shared.modem_proxy = Some(modem_proxy.clone());
            shared.hardware_raf = raf;
            shared.radio_capability.raf = raf;
            shared.modem_bound = true;
            shared.binding_id = shared.binding_id.wrapping_add(1);
            shared.retry_count = 0;
            binding_id = shared.binding_id;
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
                            let retry = {
                                let mut radio = shared.write().await;
                                if radio.binding_id != binding_id {
                                    break;
                                }
                                radio.retry_id = radio.retry_id.wrapping_add(1);
                                if state >= mm_modem_state::ENABLED {
                                    radio.retry_count = 0;
                                }
                                if state == mm_modem_state::DISABLED && radio.desired_power_on {
                                    RETRY_SECONDS.get(radio.retry_count).copied().map(|delay| {
                                        radio.retry_count += 1;
                                        (delay, radio.retry_id)
                                    })
                                } else {
                                    None
                                }
                            };
                            if let Some((delay, id)) = retry {
                                let mp = mm_modem_c.clone();
                                let shared_c = shared.clone();
                                info!("RadioModem: scheduling power retry in {} seconds", delay);
                                spawn(async move {
                                    tokio::time::sleep(std::time::Duration::from_secs(delay)).await;
                                    if mp.state().await.ok() != Some(mm_modem_state::DISABLED)
                                        || !matches!(mp.unlock_required().await, Ok(1 | 3 | 5))
                                    {
                                        return;
                                    }
                                    let radio = shared_c.read().await;
                                    if radio.binding_id == binding_id && radio.retry_id == id
                                        && radio.modem_bound && radio.desired_power_on
                                    {
                                        drop(radio);
                                        let _ = mp.enable(true).await;
                                    }
                                });
                            }
                        },
                        e = unlock_prop.next().fuse() => {
                            if shared.read().await.binding_id != binding_id {
                                break;
                            }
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
        shared.binding_id = shared.binding_id.wrapping_add(1);
        shared.modem_bound = false;
        shared.modem_proxy = None;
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
        // The modem firmware revision, as ModemManager reports it.
        let modem = shared!(&self).modem_proxy.clone();
        let revision = match modem {
            Some(mp) => mp.revision().await.unwrap_or_default(),
            None => String::new(),
        };
        okay!(&self, serial, getBasebandVersionResponse, revision.as_str())
    }
    async fn getDeviceIdentity(&self, serial: i32) -> binder::Result<()> {
        entry_check!(&self, serial, getDeviceIdentityResponse, "", "", "", "");
        // This is a device identity query. Use the same source as getImei.
        let modem = shared!(&self).modem_proxy.clone();
        let imei = match modem {
            Some(mp) => mp.equipment_identifier().await.unwrap_or_default(),
            None => String::new(),
        };
        okay!(&self, serial, getDeviceIdentityResponse, imei.as_str(), "01", "", "")
    }

    async fn getHardwareConfig(&self, serial: i32) -> binder::Result<()> {
        entry_check!(&self, serial, getHardwareConfigResponse, def());
        let hardware_raf = shared!(&self).hardware_raf;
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
                    rat: RadioTechnology(hardware_raf),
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
        entry_check!(&self, serial, getModemActivityInfoResponse, &def());
        okay!(&self, serial, getModemActivityInfoResponse, &def())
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
        let supported = shared!(&self).hardware_raf;
        sharedmut!(&self).radio_capability = RadioCapability {
            session: rc.session,
            phase: rc.phase,
            raf: rc.raf & supported,
            logicalModemUuid: rc.logicalModemUuid.clone(),
            status: rc.status,
        };
        let result = shared!(&self).radio_capability.clone();
        okay!(&self, serial, setRadioCapabilityResponse, &result)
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
            if shared.desired_power_on != power_on {
                shared.retry_count = 0;
                shared.retry_id = shared.retry_id.wrapping_add(1);
            }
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
            raf: shared.hardware_raf,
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
