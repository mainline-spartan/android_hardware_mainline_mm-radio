/*
 * This file is auto-generated.  DO NOT MODIFY.
 * Using: /home/vlw/project/mainline/out/host/linux-x86/bin/aidl --lang=rust --structured --stability=vintf --version=3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio/3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.config/3 -o /tmp/aidl_v3_android_hardware_radio_sim /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/AppStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CardPowerState.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CardStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/Carrier.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CarrierInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CarrierRestrictions.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CdmaSubscriptionSource.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IccIo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IccIoResult.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/ImsiEncryptionInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSim.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSimIndication.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSimResponse.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PbReceivedStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PersoSubstate.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PhonebookCapacity.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PhonebookRecordInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PinState.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/Plmn.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SelectUiccSub.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SessionInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimApdu.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimLockMultiSimPolicy.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimRefreshResult.aidl
 *
 * DO NOT CHECK THIS FILE INTO A CODE TREE (e.g. git, etc..).
 * ALWAYS GENERATE THIS FILE FROM UPDATED AIDL COMPILER
 * AS A BUILD INTERMEDIATE ONLY. THIS IS NOT SOURCE CODE.
 */
#![forbid(unsafe_code)]
#![cfg_attr(rustfmt, rustfmt_skip)]
#![allow(non_upper_case_globals)]
#![allow(non_snake_case)]
#[allow(unused_imports)] use binder::binder_impl::IBinderInternal;
use alloc::boxed::Box;
#[cfg(any(android_vndk, not(android_ndk)))]
const FLAG_PRIVATE_LOCAL: binder::binder_impl::TransactionFlags = binder::binder_impl::FLAG_PRIVATE_LOCAL;
#[cfg(not(any(android_vndk, not(android_ndk))))]
const FLAG_PRIVATE_LOCAL: binder::binder_impl::TransactionFlags = 0;
use binder::declare_binder_interface;
declare_binder_interface! {
  IRadioSim["android.hardware.radio.sim.IRadioSim"] {
    native: BnRadioSim(on_transact),
    proxy: BpRadioSim {
      cached_version: core::sync::atomic::AtomicI32 = core::sync::atomic::AtomicI32::new(-1)
    },
    async: IRadioSimAsync(try_into_local_async),
    stability: binder::binder_impl::Stability::Vintf,
  }
}
pub trait IRadioSim: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.sim.IRadioSim" }
  fn r#areUiccApplicationsEnabled<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#changeIccPin2ForApp<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_serial: i32, _arg_oldPin2: &'l1 str, _arg_newPin2: &'l2 str, _arg_aid: &'l3 str) -> binder::Result<()>;
  fn r#changeIccPinForApp<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_serial: i32, _arg_oldPin: &'l1 str, _arg_newPin: &'l2 str, _arg_aid: &'l3 str) -> binder::Result<()>;
  fn r#enableUiccApplications<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::Result<()>;
  fn r#getAllowedCarriers<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#getCdmaSubscription<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#getCdmaSubscriptionSource<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#getFacilityLockForApp<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_serial: i32, _arg_facility: &'l1 str, _arg_password: &'l2 str, _arg_serviceClass: i32, _arg_appId: &'l3 str) -> binder::Result<()>;
  fn r#getIccCardStatus<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#getImsiForApp<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_aid: &'l1 str) -> binder::Result<()>;
  fn r#getSimPhonebookCapacity<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#getSimPhonebookRecords<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  #[deprecated = "use iccCloseLogicalChannelWithSessionInfo instead."]
  fn r#iccCloseLogicalChannel<'a, >(&'a self, _arg_serial: i32, _arg_channelId: i32) -> binder::Result<()>;
  fn r#iccIoForApp<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_iccIo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_5_IccIo) -> binder::Result<()>;
  fn r#iccOpenLogicalChannel<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_aid: &'l1 str, _arg_p2: i32) -> binder::Result<()>;
  fn r#iccTransmitApduBasicChannel<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_message: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_7_SimApdu) -> binder::Result<()>;
  fn r#iccTransmitApduLogicalChannel<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_message: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_7_SimApdu) -> binder::Result<()>;
  fn r#reportStkServiceIsRunning<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#requestIccSimAuthentication<'a, 'l1, 'l2, >(&'a self, _arg_serial: i32, _arg_authContext: i32, _arg_authData: &'l1 str, _arg_aid: &'l2 str) -> binder::Result<()>;
  fn r#responseAcknowledgement<'a, >(&'a self) -> binder::Result<()>;
  fn r#sendEnvelope<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_contents: &'l1 str) -> binder::Result<()>;
  fn r#sendEnvelopeWithStatus<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_contents: &'l1 str) -> binder::Result<()>;
  fn r#sendTerminalResponseToSim<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_contents: &'l1 str) -> binder::Result<()>;
  fn r#setAllowedCarriers<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_carriers: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_CarrierRestrictions, _arg_multiSimPolicy: crate::mangled::_7_android_8_hardware_5_radio_3_sim_21_SimLockMultiSimPolicy) -> binder::Result<()>;
  fn r#setCarrierInfoForImsiEncryption<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_imsiEncryptionInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_18_ImsiEncryptionInfo) -> binder::Result<()>;
  fn r#setCdmaSubscriptionSource<'a, >(&'a self, _arg_serial: i32, _arg_cdmaSub: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource) -> binder::Result<()>;
  fn r#setFacilityLockForApp<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_serial: i32, _arg_facility: &'l1 str, _arg_lockState: bool, _arg_password: &'l2 str, _arg_serviceClass: i32, _arg_appId: &'l3 str) -> binder::Result<()>;
  fn r#setResponseFunctions<'a, 'l1, 'l2, >(&'a self, _arg_radioSimResponse: &'l1 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_3_sim_17_IRadioSimResponse>, _arg_radioSimIndication: &'l2 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_IRadioSimIndication>) -> binder::Result<()>;
  fn r#setSimCardPower<'a, >(&'a self, _arg_serial: i32, _arg_powerUp: crate::mangled::_7_android_8_hardware_5_radio_3_sim_14_CardPowerState) -> binder::Result<()>;
  fn r#setUiccSubscription<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_uiccSub: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_SelectUiccSub) -> binder::Result<()>;
  fn r#supplyIccPin2ForApp<'a, 'l1, 'l2, >(&'a self, _arg_serial: i32, _arg_pin2: &'l1 str, _arg_aid: &'l2 str) -> binder::Result<()>;
  fn r#supplyIccPinForApp<'a, 'l1, 'l2, >(&'a self, _arg_serial: i32, _arg_pin: &'l1 str, _arg_aid: &'l2 str) -> binder::Result<()>;
  fn r#supplyIccPuk2ForApp<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_serial: i32, _arg_puk2: &'l1 str, _arg_pin2: &'l2 str, _arg_aid: &'l3 str) -> binder::Result<()>;
  fn r#supplyIccPukForApp<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_serial: i32, _arg_puk: &'l1 str, _arg_pin: &'l2 str, _arg_aid: &'l3 str) -> binder::Result<()>;
  fn r#supplySimDepersonalization<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_persoType: crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_PersoSubstate, _arg_controlKey: &'l1 str) -> binder::Result<()>;
  fn r#updateSimPhonebookRecords<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_recordInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_PhonebookRecordInfo) -> binder::Result<()>;
  fn r#iccCloseLogicalChannelWithSessionInfo<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_sessionInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_SessionInfo) -> binder::Result<()>;
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> {
    Ok(VERSION)
  }
  fn try_as_async_server<'a>(&'a self) -> Option<&'a (dyn IRadioSimAsyncServer + Send + Sync)> {
    None
  }
}
pub trait IRadioSimAsync<P>: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.sim.IRadioSim" }
  fn r#areUiccApplicationsEnabled<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#changeIccPin2ForApp<'a, >(&'a self, _arg_serial: i32, _arg_oldPin2: &'a str, _arg_newPin2: &'a str, _arg_aid: &'a str) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#changeIccPinForApp<'a, >(&'a self, _arg_serial: i32, _arg_oldPin: &'a str, _arg_newPin: &'a str, _arg_aid: &'a str) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#enableUiccApplications<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getAllowedCarriers<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getCdmaSubscription<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getCdmaSubscriptionSource<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getFacilityLockForApp<'a, >(&'a self, _arg_serial: i32, _arg_facility: &'a str, _arg_password: &'a str, _arg_serviceClass: i32, _arg_appId: &'a str) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getIccCardStatus<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getImsiForApp<'a, >(&'a self, _arg_serial: i32, _arg_aid: &'a str) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getSimPhonebookCapacity<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getSimPhonebookRecords<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  #[deprecated = "use iccCloseLogicalChannelWithSessionInfo instead."]
  fn r#iccCloseLogicalChannel<'a, >(&'a self, _arg_serial: i32, _arg_channelId: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#iccIoForApp<'a, >(&'a self, _arg_serial: i32, _arg_iccIo: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_5_IccIo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#iccOpenLogicalChannel<'a, >(&'a self, _arg_serial: i32, _arg_aid: &'a str, _arg_p2: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#iccTransmitApduBasicChannel<'a, >(&'a self, _arg_serial: i32, _arg_message: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_7_SimApdu) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#iccTransmitApduLogicalChannel<'a, >(&'a self, _arg_serial: i32, _arg_message: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_7_SimApdu) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#reportStkServiceIsRunning<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#requestIccSimAuthentication<'a, >(&'a self, _arg_serial: i32, _arg_authContext: i32, _arg_authData: &'a str, _arg_aid: &'a str) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#responseAcknowledgement<'a, >(&'a self) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#sendEnvelope<'a, >(&'a self, _arg_serial: i32, _arg_contents: &'a str) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#sendEnvelopeWithStatus<'a, >(&'a self, _arg_serial: i32, _arg_contents: &'a str) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#sendTerminalResponseToSim<'a, >(&'a self, _arg_serial: i32, _arg_contents: &'a str) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setAllowedCarriers<'a, >(&'a self, _arg_serial: i32, _arg_carriers: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_CarrierRestrictions, _arg_multiSimPolicy: crate::mangled::_7_android_8_hardware_5_radio_3_sim_21_SimLockMultiSimPolicy) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setCarrierInfoForImsiEncryption<'a, >(&'a self, _arg_serial: i32, _arg_imsiEncryptionInfo: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_18_ImsiEncryptionInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setCdmaSubscriptionSource<'a, >(&'a self, _arg_serial: i32, _arg_cdmaSub: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setFacilityLockForApp<'a, >(&'a self, _arg_serial: i32, _arg_facility: &'a str, _arg_lockState: bool, _arg_password: &'a str, _arg_serviceClass: i32, _arg_appId: &'a str) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setResponseFunctions<'a, >(&'a self, _arg_radioSimResponse: &'a binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_3_sim_17_IRadioSimResponse>, _arg_radioSimIndication: &'a binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_IRadioSimIndication>) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setSimCardPower<'a, >(&'a self, _arg_serial: i32, _arg_powerUp: crate::mangled::_7_android_8_hardware_5_radio_3_sim_14_CardPowerState) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setUiccSubscription<'a, >(&'a self, _arg_serial: i32, _arg_uiccSub: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_SelectUiccSub) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#supplyIccPin2ForApp<'a, >(&'a self, _arg_serial: i32, _arg_pin2: &'a str, _arg_aid: &'a str) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#supplyIccPinForApp<'a, >(&'a self, _arg_serial: i32, _arg_pin: &'a str, _arg_aid: &'a str) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#supplyIccPuk2ForApp<'a, >(&'a self, _arg_serial: i32, _arg_puk2: &'a str, _arg_pin2: &'a str, _arg_aid: &'a str) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#supplyIccPukForApp<'a, >(&'a self, _arg_serial: i32, _arg_puk: &'a str, _arg_pin: &'a str, _arg_aid: &'a str) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#supplySimDepersonalization<'a, >(&'a self, _arg_serial: i32, _arg_persoType: crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_PersoSubstate, _arg_controlKey: &'a str) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#updateSimPhonebookRecords<'a, >(&'a self, _arg_serial: i32, _arg_recordInfo: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_PhonebookRecordInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#iccCloseLogicalChannelWithSessionInfo<'a, >(&'a self, _arg_serial: i32, _arg_sessionInfo: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_SessionInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::BoxFuture<'a, binder::Result<i32>> {
    Box::pin(async move { Ok(VERSION) })
  }
}
#[::async_trait::async_trait]
pub trait IRadioSimAsyncServer: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.sim.IRadioSim" }
  async fn r#areUiccApplicationsEnabled<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#changeIccPin2ForApp<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_serial: i32, _arg_oldPin2: &'l1 str, _arg_newPin2: &'l2 str, _arg_aid: &'l3 str) -> binder::Result<()>;
  async fn r#changeIccPinForApp<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_serial: i32, _arg_oldPin: &'l1 str, _arg_newPin: &'l2 str, _arg_aid: &'l3 str) -> binder::Result<()>;
  async fn r#enableUiccApplications<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::Result<()>;
  async fn r#getAllowedCarriers<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#getCdmaSubscription<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#getCdmaSubscriptionSource<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#getFacilityLockForApp<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_serial: i32, _arg_facility: &'l1 str, _arg_password: &'l2 str, _arg_serviceClass: i32, _arg_appId: &'l3 str) -> binder::Result<()>;
  async fn r#getIccCardStatus<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#getImsiForApp<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_aid: &'l1 str) -> binder::Result<()>;
  async fn r#getSimPhonebookCapacity<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#getSimPhonebookRecords<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  #[deprecated = "use iccCloseLogicalChannelWithSessionInfo instead."]
  async fn r#iccCloseLogicalChannel<'a, >(&'a self, _arg_serial: i32, _arg_channelId: i32) -> binder::Result<()>;
  async fn r#iccIoForApp<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_iccIo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_5_IccIo) -> binder::Result<()>;
  async fn r#iccOpenLogicalChannel<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_aid: &'l1 str, _arg_p2: i32) -> binder::Result<()>;
  async fn r#iccTransmitApduBasicChannel<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_message: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_7_SimApdu) -> binder::Result<()>;
  async fn r#iccTransmitApduLogicalChannel<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_message: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_7_SimApdu) -> binder::Result<()>;
  async fn r#reportStkServiceIsRunning<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#requestIccSimAuthentication<'a, 'l1, 'l2, >(&'a self, _arg_serial: i32, _arg_authContext: i32, _arg_authData: &'l1 str, _arg_aid: &'l2 str) -> binder::Result<()>;
  async fn r#responseAcknowledgement<'a, >(&'a self) -> binder::Result<()>;
  async fn r#sendEnvelope<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_contents: &'l1 str) -> binder::Result<()>;
  async fn r#sendEnvelopeWithStatus<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_contents: &'l1 str) -> binder::Result<()>;
  async fn r#sendTerminalResponseToSim<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_contents: &'l1 str) -> binder::Result<()>;
  async fn r#setAllowedCarriers<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_carriers: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_CarrierRestrictions, _arg_multiSimPolicy: crate::mangled::_7_android_8_hardware_5_radio_3_sim_21_SimLockMultiSimPolicy) -> binder::Result<()>;
  async fn r#setCarrierInfoForImsiEncryption<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_imsiEncryptionInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_18_ImsiEncryptionInfo) -> binder::Result<()>;
  async fn r#setCdmaSubscriptionSource<'a, >(&'a self, _arg_serial: i32, _arg_cdmaSub: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource) -> binder::Result<()>;
  async fn r#setFacilityLockForApp<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_serial: i32, _arg_facility: &'l1 str, _arg_lockState: bool, _arg_password: &'l2 str, _arg_serviceClass: i32, _arg_appId: &'l3 str) -> binder::Result<()>;
  async fn r#setResponseFunctions<'a, 'l1, 'l2, >(&'a self, _arg_radioSimResponse: &'l1 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_3_sim_17_IRadioSimResponse>, _arg_radioSimIndication: &'l2 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_IRadioSimIndication>) -> binder::Result<()>;
  async fn r#setSimCardPower<'a, >(&'a self, _arg_serial: i32, _arg_powerUp: crate::mangled::_7_android_8_hardware_5_radio_3_sim_14_CardPowerState) -> binder::Result<()>;
  async fn r#setUiccSubscription<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_uiccSub: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_SelectUiccSub) -> binder::Result<()>;
  async fn r#supplyIccPin2ForApp<'a, 'l1, 'l2, >(&'a self, _arg_serial: i32, _arg_pin2: &'l1 str, _arg_aid: &'l2 str) -> binder::Result<()>;
  async fn r#supplyIccPinForApp<'a, 'l1, 'l2, >(&'a self, _arg_serial: i32, _arg_pin: &'l1 str, _arg_aid: &'l2 str) -> binder::Result<()>;
  async fn r#supplyIccPuk2ForApp<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_serial: i32, _arg_puk2: &'l1 str, _arg_pin2: &'l2 str, _arg_aid: &'l3 str) -> binder::Result<()>;
  async fn r#supplyIccPukForApp<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_serial: i32, _arg_puk: &'l1 str, _arg_pin: &'l2 str, _arg_aid: &'l3 str) -> binder::Result<()>;
  async fn r#supplySimDepersonalization<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_persoType: crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_PersoSubstate, _arg_controlKey: &'l1 str) -> binder::Result<()>;
  async fn r#updateSimPhonebookRecords<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_recordInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_PhonebookRecordInfo) -> binder::Result<()>;
  async fn r#iccCloseLogicalChannelWithSessionInfo<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_sessionInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_SessionInfo) -> binder::Result<()>;
}
impl BnRadioSim {
  /// Create a new async binder service.
  pub fn new_async_binder<T, R>(inner: T, rt: R, features: binder::BinderFeatures) -> binder::Strong<dyn IRadioSim>
  where
    T: IRadioSimAsyncServer + binder::Interface + Send + Sync + 'static,
    R: binder::binder_impl::BinderAsyncRuntime + Send + Sync + 'static,
  {
    struct Wrapper<T, R> {
      _inner: T,
      _rt: R,
    }
    impl<T, R> binder::Interface for Wrapper<T, R> where T: binder::Interface, R: Send + Sync + 'static {
      fn as_binder(&self) -> binder::SpIBinder { self._inner.as_binder() }
      #[cfg(feature = "std")]
      fn dump(&self, _writer: &mut dyn std::io::Write, _args: &[&std::ffi::CStr]) -> core::result::Result<(), binder::StatusCode> { self._inner.dump(_writer, _args) }
    }
    impl<T, R> IRadioSim for Wrapper<T, R>
    where
      T: IRadioSimAsyncServer + Send + Sync + 'static,
      R: binder::binder_impl::BinderAsyncRuntime + Send + Sync + 'static,
    {
      fn r#areUiccApplicationsEnabled<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#areUiccApplicationsEnabled(_arg_serial))
      }
      fn r#changeIccPin2ForApp<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_serial: i32, _arg_oldPin2: &'l1 str, _arg_newPin2: &'l2 str, _arg_aid: &'l3 str) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#changeIccPin2ForApp(_arg_serial, _arg_oldPin2, _arg_newPin2, _arg_aid))
      }
      fn r#changeIccPinForApp<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_serial: i32, _arg_oldPin: &'l1 str, _arg_newPin: &'l2 str, _arg_aid: &'l3 str) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#changeIccPinForApp(_arg_serial, _arg_oldPin, _arg_newPin, _arg_aid))
      }
      fn r#enableUiccApplications<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#enableUiccApplications(_arg_serial, _arg_enable))
      }
      fn r#getAllowedCarriers<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getAllowedCarriers(_arg_serial))
      }
      fn r#getCdmaSubscription<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getCdmaSubscription(_arg_serial))
      }
      fn r#getCdmaSubscriptionSource<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getCdmaSubscriptionSource(_arg_serial))
      }
      fn r#getFacilityLockForApp<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_serial: i32, _arg_facility: &'l1 str, _arg_password: &'l2 str, _arg_serviceClass: i32, _arg_appId: &'l3 str) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getFacilityLockForApp(_arg_serial, _arg_facility, _arg_password, _arg_serviceClass, _arg_appId))
      }
      fn r#getIccCardStatus<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getIccCardStatus(_arg_serial))
      }
      fn r#getImsiForApp<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_aid: &'l1 str) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getImsiForApp(_arg_serial, _arg_aid))
      }
      fn r#getSimPhonebookCapacity<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getSimPhonebookCapacity(_arg_serial))
      }
      fn r#getSimPhonebookRecords<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getSimPhonebookRecords(_arg_serial))
      }
      fn r#iccCloseLogicalChannel<'a, >(&'a self, _arg_serial: i32, _arg_channelId: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#iccCloseLogicalChannel(_arg_serial, _arg_channelId))
      }
      fn r#iccIoForApp<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_iccIo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_5_IccIo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#iccIoForApp(_arg_serial, _arg_iccIo))
      }
      fn r#iccOpenLogicalChannel<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_aid: &'l1 str, _arg_p2: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#iccOpenLogicalChannel(_arg_serial, _arg_aid, _arg_p2))
      }
      fn r#iccTransmitApduBasicChannel<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_message: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_7_SimApdu) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#iccTransmitApduBasicChannel(_arg_serial, _arg_message))
      }
      fn r#iccTransmitApduLogicalChannel<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_message: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_7_SimApdu) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#iccTransmitApduLogicalChannel(_arg_serial, _arg_message))
      }
      fn r#reportStkServiceIsRunning<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#reportStkServiceIsRunning(_arg_serial))
      }
      fn r#requestIccSimAuthentication<'a, 'l1, 'l2, >(&'a self, _arg_serial: i32, _arg_authContext: i32, _arg_authData: &'l1 str, _arg_aid: &'l2 str) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#requestIccSimAuthentication(_arg_serial, _arg_authContext, _arg_authData, _arg_aid))
      }
      fn r#responseAcknowledgement<'a, >(&'a self) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#responseAcknowledgement())
      }
      fn r#sendEnvelope<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_contents: &'l1 str) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#sendEnvelope(_arg_serial, _arg_contents))
      }
      fn r#sendEnvelopeWithStatus<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_contents: &'l1 str) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#sendEnvelopeWithStatus(_arg_serial, _arg_contents))
      }
      fn r#sendTerminalResponseToSim<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_contents: &'l1 str) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#sendTerminalResponseToSim(_arg_serial, _arg_contents))
      }
      fn r#setAllowedCarriers<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_carriers: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_CarrierRestrictions, _arg_multiSimPolicy: crate::mangled::_7_android_8_hardware_5_radio_3_sim_21_SimLockMultiSimPolicy) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setAllowedCarriers(_arg_serial, _arg_carriers, _arg_multiSimPolicy))
      }
      fn r#setCarrierInfoForImsiEncryption<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_imsiEncryptionInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_18_ImsiEncryptionInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setCarrierInfoForImsiEncryption(_arg_serial, _arg_imsiEncryptionInfo))
      }
      fn r#setCdmaSubscriptionSource<'a, >(&'a self, _arg_serial: i32, _arg_cdmaSub: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setCdmaSubscriptionSource(_arg_serial, _arg_cdmaSub))
      }
      fn r#setFacilityLockForApp<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_serial: i32, _arg_facility: &'l1 str, _arg_lockState: bool, _arg_password: &'l2 str, _arg_serviceClass: i32, _arg_appId: &'l3 str) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setFacilityLockForApp(_arg_serial, _arg_facility, _arg_lockState, _arg_password, _arg_serviceClass, _arg_appId))
      }
      fn r#setResponseFunctions<'a, 'l1, 'l2, >(&'a self, _arg_radioSimResponse: &'l1 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_3_sim_17_IRadioSimResponse>, _arg_radioSimIndication: &'l2 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_IRadioSimIndication>) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setResponseFunctions(_arg_radioSimResponse, _arg_radioSimIndication))
      }
      fn r#setSimCardPower<'a, >(&'a self, _arg_serial: i32, _arg_powerUp: crate::mangled::_7_android_8_hardware_5_radio_3_sim_14_CardPowerState) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setSimCardPower(_arg_serial, _arg_powerUp))
      }
      fn r#setUiccSubscription<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_uiccSub: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_SelectUiccSub) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setUiccSubscription(_arg_serial, _arg_uiccSub))
      }
      fn r#supplyIccPin2ForApp<'a, 'l1, 'l2, >(&'a self, _arg_serial: i32, _arg_pin2: &'l1 str, _arg_aid: &'l2 str) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#supplyIccPin2ForApp(_arg_serial, _arg_pin2, _arg_aid))
      }
      fn r#supplyIccPinForApp<'a, 'l1, 'l2, >(&'a self, _arg_serial: i32, _arg_pin: &'l1 str, _arg_aid: &'l2 str) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#supplyIccPinForApp(_arg_serial, _arg_pin, _arg_aid))
      }
      fn r#supplyIccPuk2ForApp<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_serial: i32, _arg_puk2: &'l1 str, _arg_pin2: &'l2 str, _arg_aid: &'l3 str) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#supplyIccPuk2ForApp(_arg_serial, _arg_puk2, _arg_pin2, _arg_aid))
      }
      fn r#supplyIccPukForApp<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_serial: i32, _arg_puk: &'l1 str, _arg_pin: &'l2 str, _arg_aid: &'l3 str) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#supplyIccPukForApp(_arg_serial, _arg_puk, _arg_pin, _arg_aid))
      }
      fn r#supplySimDepersonalization<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_persoType: crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_PersoSubstate, _arg_controlKey: &'l1 str) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#supplySimDepersonalization(_arg_serial, _arg_persoType, _arg_controlKey))
      }
      fn r#updateSimPhonebookRecords<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_recordInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_PhonebookRecordInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#updateSimPhonebookRecords(_arg_serial, _arg_recordInfo))
      }
      fn r#iccCloseLogicalChannelWithSessionInfo<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_sessionInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_SessionInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#iccCloseLogicalChannelWithSessionInfo(_arg_serial, _arg_sessionInfo))
      }
      fn try_as_async_server(&self) -> Option<&(dyn IRadioSimAsyncServer + Send + Sync)> {
        Some(&self._inner)
      }
    }
    let wrapped = Wrapper { _inner: inner, _rt: rt };
    Self::new_binder(wrapped, features)
  }
  pub fn try_into_local_async<P: binder::BinderAsyncPool + 'static>(_native: binder::binder_impl::Binder<Self>) -> Option<binder::Strong<dyn IRadioSimAsync<P>>> {
    struct Wrapper {
      _native: binder::binder_impl::Binder<BnRadioSim>
    }
    impl binder::Interface for Wrapper {}
    impl<P: binder::BinderAsyncPool> IRadioSimAsync<P> for Wrapper {
      fn r#areUiccApplicationsEnabled<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#areUiccApplicationsEnabled(_arg_serial))
      }
      fn r#changeIccPin2ForApp<'a, >(&'a self, _arg_serial: i32, _arg_oldPin2: &'a str, _arg_newPin2: &'a str, _arg_aid: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#changeIccPin2ForApp(_arg_serial, _arg_oldPin2, _arg_newPin2, _arg_aid))
      }
      fn r#changeIccPinForApp<'a, >(&'a self, _arg_serial: i32, _arg_oldPin: &'a str, _arg_newPin: &'a str, _arg_aid: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#changeIccPinForApp(_arg_serial, _arg_oldPin, _arg_newPin, _arg_aid))
      }
      fn r#enableUiccApplications<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#enableUiccApplications(_arg_serial, _arg_enable))
      }
      fn r#getAllowedCarriers<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getAllowedCarriers(_arg_serial))
      }
      fn r#getCdmaSubscription<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getCdmaSubscription(_arg_serial))
      }
      fn r#getCdmaSubscriptionSource<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getCdmaSubscriptionSource(_arg_serial))
      }
      fn r#getFacilityLockForApp<'a, >(&'a self, _arg_serial: i32, _arg_facility: &'a str, _arg_password: &'a str, _arg_serviceClass: i32, _arg_appId: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getFacilityLockForApp(_arg_serial, _arg_facility, _arg_password, _arg_serviceClass, _arg_appId))
      }
      fn r#getIccCardStatus<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getIccCardStatus(_arg_serial))
      }
      fn r#getImsiForApp<'a, >(&'a self, _arg_serial: i32, _arg_aid: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getImsiForApp(_arg_serial, _arg_aid))
      }
      fn r#getSimPhonebookCapacity<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getSimPhonebookCapacity(_arg_serial))
      }
      fn r#getSimPhonebookRecords<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getSimPhonebookRecords(_arg_serial))
      }
      fn r#iccCloseLogicalChannel<'a, >(&'a self, _arg_serial: i32, _arg_channelId: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#iccCloseLogicalChannel(_arg_serial, _arg_channelId))
      }
      fn r#iccIoForApp<'a, >(&'a self, _arg_serial: i32, _arg_iccIo: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_5_IccIo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#iccIoForApp(_arg_serial, _arg_iccIo))
      }
      fn r#iccOpenLogicalChannel<'a, >(&'a self, _arg_serial: i32, _arg_aid: &'a str, _arg_p2: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#iccOpenLogicalChannel(_arg_serial, _arg_aid, _arg_p2))
      }
      fn r#iccTransmitApduBasicChannel<'a, >(&'a self, _arg_serial: i32, _arg_message: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_7_SimApdu) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#iccTransmitApduBasicChannel(_arg_serial, _arg_message))
      }
      fn r#iccTransmitApduLogicalChannel<'a, >(&'a self, _arg_serial: i32, _arg_message: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_7_SimApdu) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#iccTransmitApduLogicalChannel(_arg_serial, _arg_message))
      }
      fn r#reportStkServiceIsRunning<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#reportStkServiceIsRunning(_arg_serial))
      }
      fn r#requestIccSimAuthentication<'a, >(&'a self, _arg_serial: i32, _arg_authContext: i32, _arg_authData: &'a str, _arg_aid: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#requestIccSimAuthentication(_arg_serial, _arg_authContext, _arg_authData, _arg_aid))
      }
      fn r#responseAcknowledgement<'a, >(&'a self) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#responseAcknowledgement())
      }
      fn r#sendEnvelope<'a, >(&'a self, _arg_serial: i32, _arg_contents: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#sendEnvelope(_arg_serial, _arg_contents))
      }
      fn r#sendEnvelopeWithStatus<'a, >(&'a self, _arg_serial: i32, _arg_contents: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#sendEnvelopeWithStatus(_arg_serial, _arg_contents))
      }
      fn r#sendTerminalResponseToSim<'a, >(&'a self, _arg_serial: i32, _arg_contents: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#sendTerminalResponseToSim(_arg_serial, _arg_contents))
      }
      fn r#setAllowedCarriers<'a, >(&'a self, _arg_serial: i32, _arg_carriers: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_CarrierRestrictions, _arg_multiSimPolicy: crate::mangled::_7_android_8_hardware_5_radio_3_sim_21_SimLockMultiSimPolicy) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setAllowedCarriers(_arg_serial, _arg_carriers, _arg_multiSimPolicy))
      }
      fn r#setCarrierInfoForImsiEncryption<'a, >(&'a self, _arg_serial: i32, _arg_imsiEncryptionInfo: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_18_ImsiEncryptionInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setCarrierInfoForImsiEncryption(_arg_serial, _arg_imsiEncryptionInfo))
      }
      fn r#setCdmaSubscriptionSource<'a, >(&'a self, _arg_serial: i32, _arg_cdmaSub: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setCdmaSubscriptionSource(_arg_serial, _arg_cdmaSub))
      }
      fn r#setFacilityLockForApp<'a, >(&'a self, _arg_serial: i32, _arg_facility: &'a str, _arg_lockState: bool, _arg_password: &'a str, _arg_serviceClass: i32, _arg_appId: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setFacilityLockForApp(_arg_serial, _arg_facility, _arg_lockState, _arg_password, _arg_serviceClass, _arg_appId))
      }
      fn r#setResponseFunctions<'a, >(&'a self, _arg_radioSimResponse: &'a binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_3_sim_17_IRadioSimResponse>, _arg_radioSimIndication: &'a binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_IRadioSimIndication>) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setResponseFunctions(_arg_radioSimResponse, _arg_radioSimIndication))
      }
      fn r#setSimCardPower<'a, >(&'a self, _arg_serial: i32, _arg_powerUp: crate::mangled::_7_android_8_hardware_5_radio_3_sim_14_CardPowerState) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setSimCardPower(_arg_serial, _arg_powerUp))
      }
      fn r#setUiccSubscription<'a, >(&'a self, _arg_serial: i32, _arg_uiccSub: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_SelectUiccSub) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setUiccSubscription(_arg_serial, _arg_uiccSub))
      }
      fn r#supplyIccPin2ForApp<'a, >(&'a self, _arg_serial: i32, _arg_pin2: &'a str, _arg_aid: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#supplyIccPin2ForApp(_arg_serial, _arg_pin2, _arg_aid))
      }
      fn r#supplyIccPinForApp<'a, >(&'a self, _arg_serial: i32, _arg_pin: &'a str, _arg_aid: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#supplyIccPinForApp(_arg_serial, _arg_pin, _arg_aid))
      }
      fn r#supplyIccPuk2ForApp<'a, >(&'a self, _arg_serial: i32, _arg_puk2: &'a str, _arg_pin2: &'a str, _arg_aid: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#supplyIccPuk2ForApp(_arg_serial, _arg_puk2, _arg_pin2, _arg_aid))
      }
      fn r#supplyIccPukForApp<'a, >(&'a self, _arg_serial: i32, _arg_puk: &'a str, _arg_pin: &'a str, _arg_aid: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#supplyIccPukForApp(_arg_serial, _arg_puk, _arg_pin, _arg_aid))
      }
      fn r#supplySimDepersonalization<'a, >(&'a self, _arg_serial: i32, _arg_persoType: crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_PersoSubstate, _arg_controlKey: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#supplySimDepersonalization(_arg_serial, _arg_persoType, _arg_controlKey))
      }
      fn r#updateSimPhonebookRecords<'a, >(&'a self, _arg_serial: i32, _arg_recordInfo: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_PhonebookRecordInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#updateSimPhonebookRecords(_arg_serial, _arg_recordInfo))
      }
      fn r#iccCloseLogicalChannelWithSessionInfo<'a, >(&'a self, _arg_serial: i32, _arg_sessionInfo: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_SessionInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#iccCloseLogicalChannelWithSessionInfo(_arg_serial, _arg_sessionInfo))
      }
    }
    if _native.try_as_async_server().is_some() {
      Some(binder::Strong::new(Box::new(Wrapper { _native }) as Box<dyn IRadioSimAsync<P>>))
    } else {
      None
    }
  }
}
pub mod transactions {
  pub const r#areUiccApplicationsEnabled: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 0;
  pub const r#changeIccPin2ForApp: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 1;
  pub const r#changeIccPinForApp: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 2;
  pub const r#enableUiccApplications: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 3;
  pub const r#getAllowedCarriers: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 4;
  pub const r#getCdmaSubscription: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 5;
  pub const r#getCdmaSubscriptionSource: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 6;
  pub const r#getFacilityLockForApp: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 7;
  pub const r#getIccCardStatus: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 8;
  pub const r#getImsiForApp: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 9;
  pub const r#getSimPhonebookCapacity: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 10;
  pub const r#getSimPhonebookRecords: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 11;
  pub const r#iccCloseLogicalChannel: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 12;
  pub const r#iccIoForApp: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 13;
  pub const r#iccOpenLogicalChannel: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 14;
  pub const r#iccTransmitApduBasicChannel: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 15;
  pub const r#iccTransmitApduLogicalChannel: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 16;
  pub const r#reportStkServiceIsRunning: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 17;
  pub const r#requestIccSimAuthentication: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 18;
  pub const r#responseAcknowledgement: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 19;
  pub const r#sendEnvelope: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 20;
  pub const r#sendEnvelopeWithStatus: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 21;
  pub const r#sendTerminalResponseToSim: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 22;
  pub const r#setAllowedCarriers: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 23;
  pub const r#setCarrierInfoForImsiEncryption: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 24;
  pub const r#setCdmaSubscriptionSource: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 25;
  pub const r#setFacilityLockForApp: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 26;
  pub const r#setResponseFunctions: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 27;
  pub const r#setSimCardPower: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 28;
  pub const r#setUiccSubscription: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 29;
  pub const r#supplyIccPin2ForApp: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 30;
  pub const r#supplyIccPinForApp: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 31;
  pub const r#supplyIccPuk2ForApp: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 32;
  pub const r#supplyIccPukForApp: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 33;
  pub const r#supplySimDepersonalization: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 34;
  pub const r#updateSimPhonebookRecords: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 35;
  pub const r#iccCloseLogicalChannelWithSessionInfo: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 36;
  pub const r#getInterfaceVersion: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 16777214;
}
pub const VERSION: i32 = 3;
impl BpRadioSim {
  fn build_parcel_areUiccApplicationsEnabled(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_areUiccApplicationsEnabled(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_changeIccPin2ForApp(&self, _arg_serial: i32, _arg_oldPin2: &str, _arg_newPin2: &str, _arg_aid: &str) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(_arg_oldPin2)?;
    aidl_data.write(_arg_newPin2)?;
    aidl_data.write(_arg_aid)?;
    Ok(aidl_data)
  }
  fn read_response_changeIccPin2ForApp(&self, _arg_serial: i32, _arg_oldPin2: &str, _arg_newPin2: &str, _arg_aid: &str, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_changeIccPinForApp(&self, _arg_serial: i32, _arg_oldPin: &str, _arg_newPin: &str, _arg_aid: &str) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(_arg_oldPin)?;
    aidl_data.write(_arg_newPin)?;
    aidl_data.write(_arg_aid)?;
    Ok(aidl_data)
  }
  fn read_response_changeIccPinForApp(&self, _arg_serial: i32, _arg_oldPin: &str, _arg_newPin: &str, _arg_aid: &str, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_enableUiccApplications(&self, _arg_serial: i32, _arg_enable: bool) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(&_arg_enable)?;
    Ok(aidl_data)
  }
  fn read_response_enableUiccApplications(&self, _arg_serial: i32, _arg_enable: bool, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getAllowedCarriers(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_getAllowedCarriers(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getCdmaSubscription(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_getCdmaSubscription(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getCdmaSubscriptionSource(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_getCdmaSubscriptionSource(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getFacilityLockForApp(&self, _arg_serial: i32, _arg_facility: &str, _arg_password: &str, _arg_serviceClass: i32, _arg_appId: &str) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(_arg_facility)?;
    aidl_data.write(_arg_password)?;
    aidl_data.write(&_arg_serviceClass)?;
    aidl_data.write(_arg_appId)?;
    Ok(aidl_data)
  }
  fn read_response_getFacilityLockForApp(&self, _arg_serial: i32, _arg_facility: &str, _arg_password: &str, _arg_serviceClass: i32, _arg_appId: &str, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getIccCardStatus(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_getIccCardStatus(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getImsiForApp(&self, _arg_serial: i32, _arg_aid: &str) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(_arg_aid)?;
    Ok(aidl_data)
  }
  fn read_response_getImsiForApp(&self, _arg_serial: i32, _arg_aid: &str, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getSimPhonebookCapacity(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_getSimPhonebookCapacity(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getSimPhonebookRecords(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_getSimPhonebookRecords(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_iccCloseLogicalChannel(&self, _arg_serial: i32, _arg_channelId: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(&_arg_channelId)?;
    Ok(aidl_data)
  }
  fn read_response_iccCloseLogicalChannel(&self, _arg_serial: i32, _arg_channelId: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_iccIoForApp(&self, _arg_serial: i32, _arg_iccIo: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_5_IccIo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(_arg_iccIo)?;
    Ok(aidl_data)
  }
  fn read_response_iccIoForApp(&self, _arg_serial: i32, _arg_iccIo: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_5_IccIo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_iccOpenLogicalChannel(&self, _arg_serial: i32, _arg_aid: &str, _arg_p2: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(_arg_aid)?;
    aidl_data.write(&_arg_p2)?;
    Ok(aidl_data)
  }
  fn read_response_iccOpenLogicalChannel(&self, _arg_serial: i32, _arg_aid: &str, _arg_p2: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_iccTransmitApduBasicChannel(&self, _arg_serial: i32, _arg_message: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_7_SimApdu) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(_arg_message)?;
    Ok(aidl_data)
  }
  fn read_response_iccTransmitApduBasicChannel(&self, _arg_serial: i32, _arg_message: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_7_SimApdu, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_iccTransmitApduLogicalChannel(&self, _arg_serial: i32, _arg_message: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_7_SimApdu) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(_arg_message)?;
    Ok(aidl_data)
  }
  fn read_response_iccTransmitApduLogicalChannel(&self, _arg_serial: i32, _arg_message: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_7_SimApdu, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_reportStkServiceIsRunning(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_reportStkServiceIsRunning(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_requestIccSimAuthentication(&self, _arg_serial: i32, _arg_authContext: i32, _arg_authData: &str, _arg_aid: &str) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(&_arg_authContext)?;
    aidl_data.write(_arg_authData)?;
    aidl_data.write(_arg_aid)?;
    Ok(aidl_data)
  }
  fn read_response_requestIccSimAuthentication(&self, _arg_serial: i32, _arg_authContext: i32, _arg_authData: &str, _arg_aid: &str, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_responseAcknowledgement(&self) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    Ok(aidl_data)
  }
  fn read_response_responseAcknowledgement(&self, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_sendEnvelope(&self, _arg_serial: i32, _arg_contents: &str) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(_arg_contents)?;
    Ok(aidl_data)
  }
  fn read_response_sendEnvelope(&self, _arg_serial: i32, _arg_contents: &str, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_sendEnvelopeWithStatus(&self, _arg_serial: i32, _arg_contents: &str) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(_arg_contents)?;
    Ok(aidl_data)
  }
  fn read_response_sendEnvelopeWithStatus(&self, _arg_serial: i32, _arg_contents: &str, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_sendTerminalResponseToSim(&self, _arg_serial: i32, _arg_contents: &str) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(_arg_contents)?;
    Ok(aidl_data)
  }
  fn read_response_sendTerminalResponseToSim(&self, _arg_serial: i32, _arg_contents: &str, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setAllowedCarriers(&self, _arg_serial: i32, _arg_carriers: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_CarrierRestrictions, _arg_multiSimPolicy: crate::mangled::_7_android_8_hardware_5_radio_3_sim_21_SimLockMultiSimPolicy) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(_arg_carriers)?;
    aidl_data.write(&_arg_multiSimPolicy)?;
    Ok(aidl_data)
  }
  fn read_response_setAllowedCarriers(&self, _arg_serial: i32, _arg_carriers: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_CarrierRestrictions, _arg_multiSimPolicy: crate::mangled::_7_android_8_hardware_5_radio_3_sim_21_SimLockMultiSimPolicy, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setCarrierInfoForImsiEncryption(&self, _arg_serial: i32, _arg_imsiEncryptionInfo: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_18_ImsiEncryptionInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(_arg_imsiEncryptionInfo)?;
    Ok(aidl_data)
  }
  fn read_response_setCarrierInfoForImsiEncryption(&self, _arg_serial: i32, _arg_imsiEncryptionInfo: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_18_ImsiEncryptionInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setCdmaSubscriptionSource(&self, _arg_serial: i32, _arg_cdmaSub: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(&_arg_cdmaSub)?;
    Ok(aidl_data)
  }
  fn read_response_setCdmaSubscriptionSource(&self, _arg_serial: i32, _arg_cdmaSub: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setFacilityLockForApp(&self, _arg_serial: i32, _arg_facility: &str, _arg_lockState: bool, _arg_password: &str, _arg_serviceClass: i32, _arg_appId: &str) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(_arg_facility)?;
    aidl_data.write(&_arg_lockState)?;
    aidl_data.write(_arg_password)?;
    aidl_data.write(&_arg_serviceClass)?;
    aidl_data.write(_arg_appId)?;
    Ok(aidl_data)
  }
  fn read_response_setFacilityLockForApp(&self, _arg_serial: i32, _arg_facility: &str, _arg_lockState: bool, _arg_password: &str, _arg_serviceClass: i32, _arg_appId: &str, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setResponseFunctions(&self, _arg_radioSimResponse: &binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_3_sim_17_IRadioSimResponse>, _arg_radioSimIndication: &binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_IRadioSimIndication>) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_radioSimResponse)?;
    aidl_data.write(_arg_radioSimIndication)?;
    Ok(aidl_data)
  }
  fn read_response_setResponseFunctions(&self, _arg_radioSimResponse: &binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_3_sim_17_IRadioSimResponse>, _arg_radioSimIndication: &binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_IRadioSimIndication>, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setSimCardPower(&self, _arg_serial: i32, _arg_powerUp: crate::mangled::_7_android_8_hardware_5_radio_3_sim_14_CardPowerState) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(&_arg_powerUp)?;
    Ok(aidl_data)
  }
  fn read_response_setSimCardPower(&self, _arg_serial: i32, _arg_powerUp: crate::mangled::_7_android_8_hardware_5_radio_3_sim_14_CardPowerState, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setUiccSubscription(&self, _arg_serial: i32, _arg_uiccSub: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_SelectUiccSub) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(_arg_uiccSub)?;
    Ok(aidl_data)
  }
  fn read_response_setUiccSubscription(&self, _arg_serial: i32, _arg_uiccSub: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_SelectUiccSub, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_supplyIccPin2ForApp(&self, _arg_serial: i32, _arg_pin2: &str, _arg_aid: &str) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(_arg_pin2)?;
    aidl_data.write(_arg_aid)?;
    Ok(aidl_data)
  }
  fn read_response_supplyIccPin2ForApp(&self, _arg_serial: i32, _arg_pin2: &str, _arg_aid: &str, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_supplyIccPinForApp(&self, _arg_serial: i32, _arg_pin: &str, _arg_aid: &str) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(_arg_pin)?;
    aidl_data.write(_arg_aid)?;
    Ok(aidl_data)
  }
  fn read_response_supplyIccPinForApp(&self, _arg_serial: i32, _arg_pin: &str, _arg_aid: &str, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_supplyIccPuk2ForApp(&self, _arg_serial: i32, _arg_puk2: &str, _arg_pin2: &str, _arg_aid: &str) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(_arg_puk2)?;
    aidl_data.write(_arg_pin2)?;
    aidl_data.write(_arg_aid)?;
    Ok(aidl_data)
  }
  fn read_response_supplyIccPuk2ForApp(&self, _arg_serial: i32, _arg_puk2: &str, _arg_pin2: &str, _arg_aid: &str, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_supplyIccPukForApp(&self, _arg_serial: i32, _arg_puk: &str, _arg_pin: &str, _arg_aid: &str) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(_arg_puk)?;
    aidl_data.write(_arg_pin)?;
    aidl_data.write(_arg_aid)?;
    Ok(aidl_data)
  }
  fn read_response_supplyIccPukForApp(&self, _arg_serial: i32, _arg_puk: &str, _arg_pin: &str, _arg_aid: &str, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_supplySimDepersonalization(&self, _arg_serial: i32, _arg_persoType: crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_PersoSubstate, _arg_controlKey: &str) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(&_arg_persoType)?;
    aidl_data.write(_arg_controlKey)?;
    Ok(aidl_data)
  }
  fn read_response_supplySimDepersonalization(&self, _arg_serial: i32, _arg_persoType: crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_PersoSubstate, _arg_controlKey: &str, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_updateSimPhonebookRecords(&self, _arg_serial: i32, _arg_recordInfo: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_PhonebookRecordInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(_arg_recordInfo)?;
    Ok(aidl_data)
  }
  fn read_response_updateSimPhonebookRecords(&self, _arg_serial: i32, _arg_recordInfo: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_PhonebookRecordInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_iccCloseLogicalChannelWithSessionInfo(&self, _arg_serial: i32, _arg_sessionInfo: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_SessionInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(_arg_sessionInfo)?;
    Ok(aidl_data)
  }
  fn read_response_iccCloseLogicalChannelWithSessionInfo(&self, _arg_serial: i32, _arg_sessionInfo: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_SessionInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getInterfaceVersion(&self) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    Ok(aidl_data)
  }
  fn read_response_getInterfaceVersion(&self, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<i32> {
    let _aidl_reply = _aidl_reply?;
    let _aidl_status: binder::Status = _aidl_reply.read()?;
    if !_aidl_status.is_ok() { return Err(_aidl_status); }
    let _aidl_return: i32 = _aidl_reply.read()?;
    self.cached_version.store(_aidl_return, core::sync::atomic::Ordering::Relaxed);
    Ok(_aidl_return)
  }
}
impl IRadioSim for BpRadioSim {
  fn r#areUiccApplicationsEnabled<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_areUiccApplicationsEnabled(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#areUiccApplicationsEnabled, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_areUiccApplicationsEnabled(_arg_serial, _aidl_reply)
  }
  fn r#changeIccPin2ForApp<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_serial: i32, _arg_oldPin2: &'l1 str, _arg_newPin2: &'l2 str, _arg_aid: &'l3 str) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_changeIccPin2ForApp(_arg_serial, _arg_oldPin2, _arg_newPin2, _arg_aid)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#changeIccPin2ForApp, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_changeIccPin2ForApp(_arg_serial, _arg_oldPin2, _arg_newPin2, _arg_aid, _aidl_reply)
  }
  fn r#changeIccPinForApp<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_serial: i32, _arg_oldPin: &'l1 str, _arg_newPin: &'l2 str, _arg_aid: &'l3 str) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_changeIccPinForApp(_arg_serial, _arg_oldPin, _arg_newPin, _arg_aid)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#changeIccPinForApp, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_changeIccPinForApp(_arg_serial, _arg_oldPin, _arg_newPin, _arg_aid, _aidl_reply)
  }
  fn r#enableUiccApplications<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_enableUiccApplications(_arg_serial, _arg_enable)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#enableUiccApplications, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_enableUiccApplications(_arg_serial, _arg_enable, _aidl_reply)
  }
  fn r#getAllowedCarriers<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getAllowedCarriers(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getAllowedCarriers, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getAllowedCarriers(_arg_serial, _aidl_reply)
  }
  fn r#getCdmaSubscription<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getCdmaSubscription(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getCdmaSubscription, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getCdmaSubscription(_arg_serial, _aidl_reply)
  }
  fn r#getCdmaSubscriptionSource<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getCdmaSubscriptionSource(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getCdmaSubscriptionSource, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getCdmaSubscriptionSource(_arg_serial, _aidl_reply)
  }
  fn r#getFacilityLockForApp<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_serial: i32, _arg_facility: &'l1 str, _arg_password: &'l2 str, _arg_serviceClass: i32, _arg_appId: &'l3 str) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getFacilityLockForApp(_arg_serial, _arg_facility, _arg_password, _arg_serviceClass, _arg_appId)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getFacilityLockForApp, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getFacilityLockForApp(_arg_serial, _arg_facility, _arg_password, _arg_serviceClass, _arg_appId, _aidl_reply)
  }
  fn r#getIccCardStatus<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getIccCardStatus(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getIccCardStatus, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getIccCardStatus(_arg_serial, _aidl_reply)
  }
  fn r#getImsiForApp<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_aid: &'l1 str) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getImsiForApp(_arg_serial, _arg_aid)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getImsiForApp, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getImsiForApp(_arg_serial, _arg_aid, _aidl_reply)
  }
  fn r#getSimPhonebookCapacity<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getSimPhonebookCapacity(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getSimPhonebookCapacity, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getSimPhonebookCapacity(_arg_serial, _aidl_reply)
  }
  fn r#getSimPhonebookRecords<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getSimPhonebookRecords(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getSimPhonebookRecords, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getSimPhonebookRecords(_arg_serial, _aidl_reply)
  }
  fn r#iccCloseLogicalChannel<'a, >(&'a self, _arg_serial: i32, _arg_channelId: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_iccCloseLogicalChannel(_arg_serial, _arg_channelId)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#iccCloseLogicalChannel, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_iccCloseLogicalChannel(_arg_serial, _arg_channelId, _aidl_reply)
  }
  fn r#iccIoForApp<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_iccIo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_5_IccIo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_iccIoForApp(_arg_serial, _arg_iccIo)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#iccIoForApp, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_iccIoForApp(_arg_serial, _arg_iccIo, _aidl_reply)
  }
  fn r#iccOpenLogicalChannel<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_aid: &'l1 str, _arg_p2: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_iccOpenLogicalChannel(_arg_serial, _arg_aid, _arg_p2)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#iccOpenLogicalChannel, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_iccOpenLogicalChannel(_arg_serial, _arg_aid, _arg_p2, _aidl_reply)
  }
  fn r#iccTransmitApduBasicChannel<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_message: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_7_SimApdu) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_iccTransmitApduBasicChannel(_arg_serial, _arg_message)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#iccTransmitApduBasicChannel, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_iccTransmitApduBasicChannel(_arg_serial, _arg_message, _aidl_reply)
  }
  fn r#iccTransmitApduLogicalChannel<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_message: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_7_SimApdu) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_iccTransmitApduLogicalChannel(_arg_serial, _arg_message)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#iccTransmitApduLogicalChannel, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_iccTransmitApduLogicalChannel(_arg_serial, _arg_message, _aidl_reply)
  }
  fn r#reportStkServiceIsRunning<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_reportStkServiceIsRunning(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#reportStkServiceIsRunning, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_reportStkServiceIsRunning(_arg_serial, _aidl_reply)
  }
  fn r#requestIccSimAuthentication<'a, 'l1, 'l2, >(&'a self, _arg_serial: i32, _arg_authContext: i32, _arg_authData: &'l1 str, _arg_aid: &'l2 str) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_requestIccSimAuthentication(_arg_serial, _arg_authContext, _arg_authData, _arg_aid)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#requestIccSimAuthentication, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_requestIccSimAuthentication(_arg_serial, _arg_authContext, _arg_authData, _arg_aid, _aidl_reply)
  }
  fn r#responseAcknowledgement<'a, >(&'a self) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_responseAcknowledgement()?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#responseAcknowledgement, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_responseAcknowledgement(_aidl_reply)
  }
  fn r#sendEnvelope<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_contents: &'l1 str) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_sendEnvelope(_arg_serial, _arg_contents)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#sendEnvelope, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_sendEnvelope(_arg_serial, _arg_contents, _aidl_reply)
  }
  fn r#sendEnvelopeWithStatus<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_contents: &'l1 str) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_sendEnvelopeWithStatus(_arg_serial, _arg_contents)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#sendEnvelopeWithStatus, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_sendEnvelopeWithStatus(_arg_serial, _arg_contents, _aidl_reply)
  }
  fn r#sendTerminalResponseToSim<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_contents: &'l1 str) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_sendTerminalResponseToSim(_arg_serial, _arg_contents)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#sendTerminalResponseToSim, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_sendTerminalResponseToSim(_arg_serial, _arg_contents, _aidl_reply)
  }
  fn r#setAllowedCarriers<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_carriers: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_CarrierRestrictions, _arg_multiSimPolicy: crate::mangled::_7_android_8_hardware_5_radio_3_sim_21_SimLockMultiSimPolicy) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setAllowedCarriers(_arg_serial, _arg_carriers, _arg_multiSimPolicy)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setAllowedCarriers, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setAllowedCarriers(_arg_serial, _arg_carriers, _arg_multiSimPolicy, _aidl_reply)
  }
  fn r#setCarrierInfoForImsiEncryption<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_imsiEncryptionInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_18_ImsiEncryptionInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setCarrierInfoForImsiEncryption(_arg_serial, _arg_imsiEncryptionInfo)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setCarrierInfoForImsiEncryption, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setCarrierInfoForImsiEncryption(_arg_serial, _arg_imsiEncryptionInfo, _aidl_reply)
  }
  fn r#setCdmaSubscriptionSource<'a, >(&'a self, _arg_serial: i32, _arg_cdmaSub: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setCdmaSubscriptionSource(_arg_serial, _arg_cdmaSub)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setCdmaSubscriptionSource, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setCdmaSubscriptionSource(_arg_serial, _arg_cdmaSub, _aidl_reply)
  }
  fn r#setFacilityLockForApp<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_serial: i32, _arg_facility: &'l1 str, _arg_lockState: bool, _arg_password: &'l2 str, _arg_serviceClass: i32, _arg_appId: &'l3 str) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setFacilityLockForApp(_arg_serial, _arg_facility, _arg_lockState, _arg_password, _arg_serviceClass, _arg_appId)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setFacilityLockForApp, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setFacilityLockForApp(_arg_serial, _arg_facility, _arg_lockState, _arg_password, _arg_serviceClass, _arg_appId, _aidl_reply)
  }
  fn r#setResponseFunctions<'a, 'l1, 'l2, >(&'a self, _arg_radioSimResponse: &'l1 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_3_sim_17_IRadioSimResponse>, _arg_radioSimIndication: &'l2 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_IRadioSimIndication>) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setResponseFunctions(_arg_radioSimResponse, _arg_radioSimIndication)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setResponseFunctions, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setResponseFunctions(_arg_radioSimResponse, _arg_radioSimIndication, _aidl_reply)
  }
  fn r#setSimCardPower<'a, >(&'a self, _arg_serial: i32, _arg_powerUp: crate::mangled::_7_android_8_hardware_5_radio_3_sim_14_CardPowerState) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setSimCardPower(_arg_serial, _arg_powerUp)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setSimCardPower, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setSimCardPower(_arg_serial, _arg_powerUp, _aidl_reply)
  }
  fn r#setUiccSubscription<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_uiccSub: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_SelectUiccSub) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setUiccSubscription(_arg_serial, _arg_uiccSub)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setUiccSubscription, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setUiccSubscription(_arg_serial, _arg_uiccSub, _aidl_reply)
  }
  fn r#supplyIccPin2ForApp<'a, 'l1, 'l2, >(&'a self, _arg_serial: i32, _arg_pin2: &'l1 str, _arg_aid: &'l2 str) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_supplyIccPin2ForApp(_arg_serial, _arg_pin2, _arg_aid)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#supplyIccPin2ForApp, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_supplyIccPin2ForApp(_arg_serial, _arg_pin2, _arg_aid, _aidl_reply)
  }
  fn r#supplyIccPinForApp<'a, 'l1, 'l2, >(&'a self, _arg_serial: i32, _arg_pin: &'l1 str, _arg_aid: &'l2 str) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_supplyIccPinForApp(_arg_serial, _arg_pin, _arg_aid)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#supplyIccPinForApp, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_supplyIccPinForApp(_arg_serial, _arg_pin, _arg_aid, _aidl_reply)
  }
  fn r#supplyIccPuk2ForApp<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_serial: i32, _arg_puk2: &'l1 str, _arg_pin2: &'l2 str, _arg_aid: &'l3 str) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_supplyIccPuk2ForApp(_arg_serial, _arg_puk2, _arg_pin2, _arg_aid)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#supplyIccPuk2ForApp, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_supplyIccPuk2ForApp(_arg_serial, _arg_puk2, _arg_pin2, _arg_aid, _aidl_reply)
  }
  fn r#supplyIccPukForApp<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_serial: i32, _arg_puk: &'l1 str, _arg_pin: &'l2 str, _arg_aid: &'l3 str) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_supplyIccPukForApp(_arg_serial, _arg_puk, _arg_pin, _arg_aid)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#supplyIccPukForApp, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_supplyIccPukForApp(_arg_serial, _arg_puk, _arg_pin, _arg_aid, _aidl_reply)
  }
  fn r#supplySimDepersonalization<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_persoType: crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_PersoSubstate, _arg_controlKey: &'l1 str) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_supplySimDepersonalization(_arg_serial, _arg_persoType, _arg_controlKey)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#supplySimDepersonalization, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_supplySimDepersonalization(_arg_serial, _arg_persoType, _arg_controlKey, _aidl_reply)
  }
  fn r#updateSimPhonebookRecords<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_recordInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_PhonebookRecordInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_updateSimPhonebookRecords(_arg_serial, _arg_recordInfo)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#updateSimPhonebookRecords, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_updateSimPhonebookRecords(_arg_serial, _arg_recordInfo, _aidl_reply)
  }
  fn r#iccCloseLogicalChannelWithSessionInfo<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_sessionInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_SessionInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_iccCloseLogicalChannelWithSessionInfo(_arg_serial, _arg_sessionInfo)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#iccCloseLogicalChannelWithSessionInfo, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_iccCloseLogicalChannelWithSessionInfo(_arg_serial, _arg_sessionInfo, _aidl_reply)
  }
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> {
    let _aidl_version = self.cached_version.load(core::sync::atomic::Ordering::Relaxed);
    if _aidl_version != -1 { return Ok(_aidl_version); }
    let _aidl_data = self.build_parcel_getInterfaceVersion()?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getInterfaceVersion, _aidl_data, FLAG_PRIVATE_LOCAL);
    self.read_response_getInterfaceVersion(_aidl_reply)
  }
}
impl<P: binder::BinderAsyncPool> IRadioSimAsync<P> for BpRadioSim {
  fn r#areUiccApplicationsEnabled<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_areUiccApplicationsEnabled(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#areUiccApplicationsEnabled, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_areUiccApplicationsEnabled(_arg_serial, _aidl_reply)
      }
    )
  }
  fn r#changeIccPin2ForApp<'a, >(&'a self, _arg_serial: i32, _arg_oldPin2: &'a str, _arg_newPin2: &'a str, _arg_aid: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_changeIccPin2ForApp(_arg_serial, _arg_oldPin2, _arg_newPin2, _arg_aid) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#changeIccPin2ForApp, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_changeIccPin2ForApp(_arg_serial, _arg_oldPin2, _arg_newPin2, _arg_aid, _aidl_reply)
      }
    )
  }
  fn r#changeIccPinForApp<'a, >(&'a self, _arg_serial: i32, _arg_oldPin: &'a str, _arg_newPin: &'a str, _arg_aid: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_changeIccPinForApp(_arg_serial, _arg_oldPin, _arg_newPin, _arg_aid) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#changeIccPinForApp, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_changeIccPinForApp(_arg_serial, _arg_oldPin, _arg_newPin, _arg_aid, _aidl_reply)
      }
    )
  }
  fn r#enableUiccApplications<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_enableUiccApplications(_arg_serial, _arg_enable) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#enableUiccApplications, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_enableUiccApplications(_arg_serial, _arg_enable, _aidl_reply)
      }
    )
  }
  fn r#getAllowedCarriers<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getAllowedCarriers(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getAllowedCarriers, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getAllowedCarriers(_arg_serial, _aidl_reply)
      }
    )
  }
  fn r#getCdmaSubscription<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getCdmaSubscription(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getCdmaSubscription, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getCdmaSubscription(_arg_serial, _aidl_reply)
      }
    )
  }
  fn r#getCdmaSubscriptionSource<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getCdmaSubscriptionSource(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getCdmaSubscriptionSource, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getCdmaSubscriptionSource(_arg_serial, _aidl_reply)
      }
    )
  }
  fn r#getFacilityLockForApp<'a, >(&'a self, _arg_serial: i32, _arg_facility: &'a str, _arg_password: &'a str, _arg_serviceClass: i32, _arg_appId: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getFacilityLockForApp(_arg_serial, _arg_facility, _arg_password, _arg_serviceClass, _arg_appId) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getFacilityLockForApp, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getFacilityLockForApp(_arg_serial, _arg_facility, _arg_password, _arg_serviceClass, _arg_appId, _aidl_reply)
      }
    )
  }
  fn r#getIccCardStatus<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getIccCardStatus(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getIccCardStatus, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getIccCardStatus(_arg_serial, _aidl_reply)
      }
    )
  }
  fn r#getImsiForApp<'a, >(&'a self, _arg_serial: i32, _arg_aid: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getImsiForApp(_arg_serial, _arg_aid) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getImsiForApp, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getImsiForApp(_arg_serial, _arg_aid, _aidl_reply)
      }
    )
  }
  fn r#getSimPhonebookCapacity<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getSimPhonebookCapacity(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getSimPhonebookCapacity, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getSimPhonebookCapacity(_arg_serial, _aidl_reply)
      }
    )
  }
  fn r#getSimPhonebookRecords<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getSimPhonebookRecords(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getSimPhonebookRecords, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getSimPhonebookRecords(_arg_serial, _aidl_reply)
      }
    )
  }
  fn r#iccCloseLogicalChannel<'a, >(&'a self, _arg_serial: i32, _arg_channelId: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_iccCloseLogicalChannel(_arg_serial, _arg_channelId) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#iccCloseLogicalChannel, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_iccCloseLogicalChannel(_arg_serial, _arg_channelId, _aidl_reply)
      }
    )
  }
  fn r#iccIoForApp<'a, >(&'a self, _arg_serial: i32, _arg_iccIo: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_5_IccIo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_iccIoForApp(_arg_serial, _arg_iccIo) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#iccIoForApp, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_iccIoForApp(_arg_serial, _arg_iccIo, _aidl_reply)
      }
    )
  }
  fn r#iccOpenLogicalChannel<'a, >(&'a self, _arg_serial: i32, _arg_aid: &'a str, _arg_p2: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_iccOpenLogicalChannel(_arg_serial, _arg_aid, _arg_p2) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#iccOpenLogicalChannel, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_iccOpenLogicalChannel(_arg_serial, _arg_aid, _arg_p2, _aidl_reply)
      }
    )
  }
  fn r#iccTransmitApduBasicChannel<'a, >(&'a self, _arg_serial: i32, _arg_message: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_7_SimApdu) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_iccTransmitApduBasicChannel(_arg_serial, _arg_message) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#iccTransmitApduBasicChannel, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_iccTransmitApduBasicChannel(_arg_serial, _arg_message, _aidl_reply)
      }
    )
  }
  fn r#iccTransmitApduLogicalChannel<'a, >(&'a self, _arg_serial: i32, _arg_message: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_7_SimApdu) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_iccTransmitApduLogicalChannel(_arg_serial, _arg_message) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#iccTransmitApduLogicalChannel, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_iccTransmitApduLogicalChannel(_arg_serial, _arg_message, _aidl_reply)
      }
    )
  }
  fn r#reportStkServiceIsRunning<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_reportStkServiceIsRunning(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#reportStkServiceIsRunning, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_reportStkServiceIsRunning(_arg_serial, _aidl_reply)
      }
    )
  }
  fn r#requestIccSimAuthentication<'a, >(&'a self, _arg_serial: i32, _arg_authContext: i32, _arg_authData: &'a str, _arg_aid: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_requestIccSimAuthentication(_arg_serial, _arg_authContext, _arg_authData, _arg_aid) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#requestIccSimAuthentication, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_requestIccSimAuthentication(_arg_serial, _arg_authContext, _arg_authData, _arg_aid, _aidl_reply)
      }
    )
  }
  fn r#responseAcknowledgement<'a, >(&'a self) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_responseAcknowledgement() {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#responseAcknowledgement, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_responseAcknowledgement(_aidl_reply)
      }
    )
  }
  fn r#sendEnvelope<'a, >(&'a self, _arg_serial: i32, _arg_contents: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_sendEnvelope(_arg_serial, _arg_contents) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#sendEnvelope, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_sendEnvelope(_arg_serial, _arg_contents, _aidl_reply)
      }
    )
  }
  fn r#sendEnvelopeWithStatus<'a, >(&'a self, _arg_serial: i32, _arg_contents: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_sendEnvelopeWithStatus(_arg_serial, _arg_contents) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#sendEnvelopeWithStatus, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_sendEnvelopeWithStatus(_arg_serial, _arg_contents, _aidl_reply)
      }
    )
  }
  fn r#sendTerminalResponseToSim<'a, >(&'a self, _arg_serial: i32, _arg_contents: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_sendTerminalResponseToSim(_arg_serial, _arg_contents) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#sendTerminalResponseToSim, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_sendTerminalResponseToSim(_arg_serial, _arg_contents, _aidl_reply)
      }
    )
  }
  fn r#setAllowedCarriers<'a, >(&'a self, _arg_serial: i32, _arg_carriers: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_CarrierRestrictions, _arg_multiSimPolicy: crate::mangled::_7_android_8_hardware_5_radio_3_sim_21_SimLockMultiSimPolicy) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setAllowedCarriers(_arg_serial, _arg_carriers, _arg_multiSimPolicy) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setAllowedCarriers, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setAllowedCarriers(_arg_serial, _arg_carriers, _arg_multiSimPolicy, _aidl_reply)
      }
    )
  }
  fn r#setCarrierInfoForImsiEncryption<'a, >(&'a self, _arg_serial: i32, _arg_imsiEncryptionInfo: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_18_ImsiEncryptionInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setCarrierInfoForImsiEncryption(_arg_serial, _arg_imsiEncryptionInfo) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setCarrierInfoForImsiEncryption, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setCarrierInfoForImsiEncryption(_arg_serial, _arg_imsiEncryptionInfo, _aidl_reply)
      }
    )
  }
  fn r#setCdmaSubscriptionSource<'a, >(&'a self, _arg_serial: i32, _arg_cdmaSub: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setCdmaSubscriptionSource(_arg_serial, _arg_cdmaSub) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setCdmaSubscriptionSource, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setCdmaSubscriptionSource(_arg_serial, _arg_cdmaSub, _aidl_reply)
      }
    )
  }
  fn r#setFacilityLockForApp<'a, >(&'a self, _arg_serial: i32, _arg_facility: &'a str, _arg_lockState: bool, _arg_password: &'a str, _arg_serviceClass: i32, _arg_appId: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setFacilityLockForApp(_arg_serial, _arg_facility, _arg_lockState, _arg_password, _arg_serviceClass, _arg_appId) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setFacilityLockForApp, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setFacilityLockForApp(_arg_serial, _arg_facility, _arg_lockState, _arg_password, _arg_serviceClass, _arg_appId, _aidl_reply)
      }
    )
  }
  fn r#setResponseFunctions<'a, >(&'a self, _arg_radioSimResponse: &'a binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_3_sim_17_IRadioSimResponse>, _arg_radioSimIndication: &'a binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_IRadioSimIndication>) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setResponseFunctions(_arg_radioSimResponse, _arg_radioSimIndication) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setResponseFunctions, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setResponseFunctions(_arg_radioSimResponse, _arg_radioSimIndication, _aidl_reply)
      }
    )
  }
  fn r#setSimCardPower<'a, >(&'a self, _arg_serial: i32, _arg_powerUp: crate::mangled::_7_android_8_hardware_5_radio_3_sim_14_CardPowerState) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setSimCardPower(_arg_serial, _arg_powerUp) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setSimCardPower, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setSimCardPower(_arg_serial, _arg_powerUp, _aidl_reply)
      }
    )
  }
  fn r#setUiccSubscription<'a, >(&'a self, _arg_serial: i32, _arg_uiccSub: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_SelectUiccSub) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setUiccSubscription(_arg_serial, _arg_uiccSub) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setUiccSubscription, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setUiccSubscription(_arg_serial, _arg_uiccSub, _aidl_reply)
      }
    )
  }
  fn r#supplyIccPin2ForApp<'a, >(&'a self, _arg_serial: i32, _arg_pin2: &'a str, _arg_aid: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_supplyIccPin2ForApp(_arg_serial, _arg_pin2, _arg_aid) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#supplyIccPin2ForApp, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_supplyIccPin2ForApp(_arg_serial, _arg_pin2, _arg_aid, _aidl_reply)
      }
    )
  }
  fn r#supplyIccPinForApp<'a, >(&'a self, _arg_serial: i32, _arg_pin: &'a str, _arg_aid: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_supplyIccPinForApp(_arg_serial, _arg_pin, _arg_aid) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#supplyIccPinForApp, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_supplyIccPinForApp(_arg_serial, _arg_pin, _arg_aid, _aidl_reply)
      }
    )
  }
  fn r#supplyIccPuk2ForApp<'a, >(&'a self, _arg_serial: i32, _arg_puk2: &'a str, _arg_pin2: &'a str, _arg_aid: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_supplyIccPuk2ForApp(_arg_serial, _arg_puk2, _arg_pin2, _arg_aid) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#supplyIccPuk2ForApp, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_supplyIccPuk2ForApp(_arg_serial, _arg_puk2, _arg_pin2, _arg_aid, _aidl_reply)
      }
    )
  }
  fn r#supplyIccPukForApp<'a, >(&'a self, _arg_serial: i32, _arg_puk: &'a str, _arg_pin: &'a str, _arg_aid: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_supplyIccPukForApp(_arg_serial, _arg_puk, _arg_pin, _arg_aid) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#supplyIccPukForApp, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_supplyIccPukForApp(_arg_serial, _arg_puk, _arg_pin, _arg_aid, _aidl_reply)
      }
    )
  }
  fn r#supplySimDepersonalization<'a, >(&'a self, _arg_serial: i32, _arg_persoType: crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_PersoSubstate, _arg_controlKey: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_supplySimDepersonalization(_arg_serial, _arg_persoType, _arg_controlKey) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#supplySimDepersonalization, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_supplySimDepersonalization(_arg_serial, _arg_persoType, _arg_controlKey, _aidl_reply)
      }
    )
  }
  fn r#updateSimPhonebookRecords<'a, >(&'a self, _arg_serial: i32, _arg_recordInfo: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_PhonebookRecordInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_updateSimPhonebookRecords(_arg_serial, _arg_recordInfo) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#updateSimPhonebookRecords, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_updateSimPhonebookRecords(_arg_serial, _arg_recordInfo, _aidl_reply)
      }
    )
  }
  fn r#iccCloseLogicalChannelWithSessionInfo<'a, >(&'a self, _arg_serial: i32, _arg_sessionInfo: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_SessionInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_iccCloseLogicalChannelWithSessionInfo(_arg_serial, _arg_sessionInfo) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#iccCloseLogicalChannelWithSessionInfo, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_iccCloseLogicalChannelWithSessionInfo(_arg_serial, _arg_sessionInfo, _aidl_reply)
      }
    )
  }
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::BoxFuture<'a, binder::Result<i32>> {
    let _aidl_version = self.cached_version.load(core::sync::atomic::Ordering::Relaxed);
    if _aidl_version != -1 { return Box::pin(core::future::ready(Ok(_aidl_version))); }
    let _aidl_data = match self.build_parcel_getInterfaceVersion() {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getInterfaceVersion, _aidl_data, FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getInterfaceVersion(_aidl_reply)
      }
    )
  }
}
impl IRadioSim for binder::binder_impl::Binder<BnRadioSim> {
  fn r#areUiccApplicationsEnabled<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#areUiccApplicationsEnabled(_arg_serial) }
  fn r#changeIccPin2ForApp<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_serial: i32, _arg_oldPin2: &'l1 str, _arg_newPin2: &'l2 str, _arg_aid: &'l3 str) -> binder::Result<()> { self.0.r#changeIccPin2ForApp(_arg_serial, _arg_oldPin2, _arg_newPin2, _arg_aid) }
  fn r#changeIccPinForApp<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_serial: i32, _arg_oldPin: &'l1 str, _arg_newPin: &'l2 str, _arg_aid: &'l3 str) -> binder::Result<()> { self.0.r#changeIccPinForApp(_arg_serial, _arg_oldPin, _arg_newPin, _arg_aid) }
  fn r#enableUiccApplications<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::Result<()> { self.0.r#enableUiccApplications(_arg_serial, _arg_enable) }
  fn r#getAllowedCarriers<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#getAllowedCarriers(_arg_serial) }
  fn r#getCdmaSubscription<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#getCdmaSubscription(_arg_serial) }
  fn r#getCdmaSubscriptionSource<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#getCdmaSubscriptionSource(_arg_serial) }
  fn r#getFacilityLockForApp<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_serial: i32, _arg_facility: &'l1 str, _arg_password: &'l2 str, _arg_serviceClass: i32, _arg_appId: &'l3 str) -> binder::Result<()> { self.0.r#getFacilityLockForApp(_arg_serial, _arg_facility, _arg_password, _arg_serviceClass, _arg_appId) }
  fn r#getIccCardStatus<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#getIccCardStatus(_arg_serial) }
  fn r#getImsiForApp<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_aid: &'l1 str) -> binder::Result<()> { self.0.r#getImsiForApp(_arg_serial, _arg_aid) }
  fn r#getSimPhonebookCapacity<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#getSimPhonebookCapacity(_arg_serial) }
  fn r#getSimPhonebookRecords<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#getSimPhonebookRecords(_arg_serial) }
  fn r#iccCloseLogicalChannel<'a, >(&'a self, _arg_serial: i32, _arg_channelId: i32) -> binder::Result<()> { self.0.r#iccCloseLogicalChannel(_arg_serial, _arg_channelId) }
  fn r#iccIoForApp<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_iccIo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_5_IccIo) -> binder::Result<()> { self.0.r#iccIoForApp(_arg_serial, _arg_iccIo) }
  fn r#iccOpenLogicalChannel<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_aid: &'l1 str, _arg_p2: i32) -> binder::Result<()> { self.0.r#iccOpenLogicalChannel(_arg_serial, _arg_aid, _arg_p2) }
  fn r#iccTransmitApduBasicChannel<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_message: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_7_SimApdu) -> binder::Result<()> { self.0.r#iccTransmitApduBasicChannel(_arg_serial, _arg_message) }
  fn r#iccTransmitApduLogicalChannel<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_message: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_7_SimApdu) -> binder::Result<()> { self.0.r#iccTransmitApduLogicalChannel(_arg_serial, _arg_message) }
  fn r#reportStkServiceIsRunning<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#reportStkServiceIsRunning(_arg_serial) }
  fn r#requestIccSimAuthentication<'a, 'l1, 'l2, >(&'a self, _arg_serial: i32, _arg_authContext: i32, _arg_authData: &'l1 str, _arg_aid: &'l2 str) -> binder::Result<()> { self.0.r#requestIccSimAuthentication(_arg_serial, _arg_authContext, _arg_authData, _arg_aid) }
  fn r#responseAcknowledgement<'a, >(&'a self) -> binder::Result<()> { self.0.r#responseAcknowledgement() }
  fn r#sendEnvelope<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_contents: &'l1 str) -> binder::Result<()> { self.0.r#sendEnvelope(_arg_serial, _arg_contents) }
  fn r#sendEnvelopeWithStatus<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_contents: &'l1 str) -> binder::Result<()> { self.0.r#sendEnvelopeWithStatus(_arg_serial, _arg_contents) }
  fn r#sendTerminalResponseToSim<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_contents: &'l1 str) -> binder::Result<()> { self.0.r#sendTerminalResponseToSim(_arg_serial, _arg_contents) }
  fn r#setAllowedCarriers<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_carriers: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_CarrierRestrictions, _arg_multiSimPolicy: crate::mangled::_7_android_8_hardware_5_radio_3_sim_21_SimLockMultiSimPolicy) -> binder::Result<()> { self.0.r#setAllowedCarriers(_arg_serial, _arg_carriers, _arg_multiSimPolicy) }
  fn r#setCarrierInfoForImsiEncryption<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_imsiEncryptionInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_18_ImsiEncryptionInfo) -> binder::Result<()> { self.0.r#setCarrierInfoForImsiEncryption(_arg_serial, _arg_imsiEncryptionInfo) }
  fn r#setCdmaSubscriptionSource<'a, >(&'a self, _arg_serial: i32, _arg_cdmaSub: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource) -> binder::Result<()> { self.0.r#setCdmaSubscriptionSource(_arg_serial, _arg_cdmaSub) }
  fn r#setFacilityLockForApp<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_serial: i32, _arg_facility: &'l1 str, _arg_lockState: bool, _arg_password: &'l2 str, _arg_serviceClass: i32, _arg_appId: &'l3 str) -> binder::Result<()> { self.0.r#setFacilityLockForApp(_arg_serial, _arg_facility, _arg_lockState, _arg_password, _arg_serviceClass, _arg_appId) }
  fn r#setResponseFunctions<'a, 'l1, 'l2, >(&'a self, _arg_radioSimResponse: &'l1 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_3_sim_17_IRadioSimResponse>, _arg_radioSimIndication: &'l2 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_IRadioSimIndication>) -> binder::Result<()> { self.0.r#setResponseFunctions(_arg_radioSimResponse, _arg_radioSimIndication) }
  fn r#setSimCardPower<'a, >(&'a self, _arg_serial: i32, _arg_powerUp: crate::mangled::_7_android_8_hardware_5_radio_3_sim_14_CardPowerState) -> binder::Result<()> { self.0.r#setSimCardPower(_arg_serial, _arg_powerUp) }
  fn r#setUiccSubscription<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_uiccSub: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_SelectUiccSub) -> binder::Result<()> { self.0.r#setUiccSubscription(_arg_serial, _arg_uiccSub) }
  fn r#supplyIccPin2ForApp<'a, 'l1, 'l2, >(&'a self, _arg_serial: i32, _arg_pin2: &'l1 str, _arg_aid: &'l2 str) -> binder::Result<()> { self.0.r#supplyIccPin2ForApp(_arg_serial, _arg_pin2, _arg_aid) }
  fn r#supplyIccPinForApp<'a, 'l1, 'l2, >(&'a self, _arg_serial: i32, _arg_pin: &'l1 str, _arg_aid: &'l2 str) -> binder::Result<()> { self.0.r#supplyIccPinForApp(_arg_serial, _arg_pin, _arg_aid) }
  fn r#supplyIccPuk2ForApp<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_serial: i32, _arg_puk2: &'l1 str, _arg_pin2: &'l2 str, _arg_aid: &'l3 str) -> binder::Result<()> { self.0.r#supplyIccPuk2ForApp(_arg_serial, _arg_puk2, _arg_pin2, _arg_aid) }
  fn r#supplyIccPukForApp<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_serial: i32, _arg_puk: &'l1 str, _arg_pin: &'l2 str, _arg_aid: &'l3 str) -> binder::Result<()> { self.0.r#supplyIccPukForApp(_arg_serial, _arg_puk, _arg_pin, _arg_aid) }
  fn r#supplySimDepersonalization<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_persoType: crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_PersoSubstate, _arg_controlKey: &'l1 str) -> binder::Result<()> { self.0.r#supplySimDepersonalization(_arg_serial, _arg_persoType, _arg_controlKey) }
  fn r#updateSimPhonebookRecords<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_recordInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_PhonebookRecordInfo) -> binder::Result<()> { self.0.r#updateSimPhonebookRecords(_arg_serial, _arg_recordInfo) }
  fn r#iccCloseLogicalChannelWithSessionInfo<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_sessionInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_SessionInfo) -> binder::Result<()> { self.0.r#iccCloseLogicalChannelWithSessionInfo(_arg_serial, _arg_sessionInfo) }
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> { self.0.r#getInterfaceVersion() }
}
fn on_transact(_aidl_service: &dyn IRadioSim, _aidl_code: binder::binder_impl::TransactionCode, _aidl_data: &binder::binder_impl::BorrowedParcel<'_>, _aidl_reply: &mut binder::binder_impl::BorrowedParcel<'_>) -> core::result::Result<(), binder::StatusCode> {
  match _aidl_code {
    transactions::r#areUiccApplicationsEnabled => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#areUiccApplicationsEnabled(_arg_serial);
      Ok(())
    }
    transactions::r#changeIccPin2ForApp => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_oldPin2: alloc::string::String = _aidl_data.read()?;
      let _arg_newPin2: alloc::string::String = _aidl_data.read()?;
      let _arg_aid: alloc::string::String = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#changeIccPin2ForApp(_arg_serial, &_arg_oldPin2, &_arg_newPin2, &_arg_aid);
      Ok(())
    }
    transactions::r#changeIccPinForApp => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_oldPin: alloc::string::String = _aidl_data.read()?;
      let _arg_newPin: alloc::string::String = _aidl_data.read()?;
      let _arg_aid: alloc::string::String = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#changeIccPinForApp(_arg_serial, &_arg_oldPin, &_arg_newPin, &_arg_aid);
      Ok(())
    }
    transactions::r#enableUiccApplications => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_enable: bool = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#enableUiccApplications(_arg_serial, _arg_enable);
      Ok(())
    }
    transactions::r#getAllowedCarriers => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getAllowedCarriers(_arg_serial);
      Ok(())
    }
    transactions::r#getCdmaSubscription => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getCdmaSubscription(_arg_serial);
      Ok(())
    }
    transactions::r#getCdmaSubscriptionSource => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getCdmaSubscriptionSource(_arg_serial);
      Ok(())
    }
    transactions::r#getFacilityLockForApp => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_facility: alloc::string::String = _aidl_data.read()?;
      let _arg_password: alloc::string::String = _aidl_data.read()?;
      let _arg_serviceClass: i32 = _aidl_data.read()?;
      let _arg_appId: alloc::string::String = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getFacilityLockForApp(_arg_serial, &_arg_facility, &_arg_password, _arg_serviceClass, &_arg_appId);
      Ok(())
    }
    transactions::r#getIccCardStatus => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getIccCardStatus(_arg_serial);
      Ok(())
    }
    transactions::r#getImsiForApp => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_aid: alloc::string::String = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getImsiForApp(_arg_serial, &_arg_aid);
      Ok(())
    }
    transactions::r#getSimPhonebookCapacity => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getSimPhonebookCapacity(_arg_serial);
      Ok(())
    }
    transactions::r#getSimPhonebookRecords => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getSimPhonebookRecords(_arg_serial);
      Ok(())
    }
    transactions::r#iccCloseLogicalChannel => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_channelId: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#iccCloseLogicalChannel(_arg_serial, _arg_channelId);
      Ok(())
    }
    transactions::r#iccIoForApp => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_iccIo: crate::mangled::_7_android_8_hardware_5_radio_3_sim_5_IccIo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#iccIoForApp(_arg_serial, &_arg_iccIo);
      Ok(())
    }
    transactions::r#iccOpenLogicalChannel => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_aid: alloc::string::String = _aidl_data.read()?;
      let _arg_p2: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#iccOpenLogicalChannel(_arg_serial, &_arg_aid, _arg_p2);
      Ok(())
    }
    transactions::r#iccTransmitApduBasicChannel => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_message: crate::mangled::_7_android_8_hardware_5_radio_3_sim_7_SimApdu = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#iccTransmitApduBasicChannel(_arg_serial, &_arg_message);
      Ok(())
    }
    transactions::r#iccTransmitApduLogicalChannel => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_message: crate::mangled::_7_android_8_hardware_5_radio_3_sim_7_SimApdu = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#iccTransmitApduLogicalChannel(_arg_serial, &_arg_message);
      Ok(())
    }
    transactions::r#reportStkServiceIsRunning => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#reportStkServiceIsRunning(_arg_serial);
      Ok(())
    }
    transactions::r#requestIccSimAuthentication => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_authContext: i32 = _aidl_data.read()?;
      let _arg_authData: alloc::string::String = _aidl_data.read()?;
      let _arg_aid: alloc::string::String = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#requestIccSimAuthentication(_arg_serial, _arg_authContext, &_arg_authData, &_arg_aid);
      Ok(())
    }
    transactions::r#responseAcknowledgement => {
      let _aidl_return = _aidl_service.r#responseAcknowledgement();
      Ok(())
    }
    transactions::r#sendEnvelope => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_contents: alloc::string::String = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#sendEnvelope(_arg_serial, &_arg_contents);
      Ok(())
    }
    transactions::r#sendEnvelopeWithStatus => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_contents: alloc::string::String = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#sendEnvelopeWithStatus(_arg_serial, &_arg_contents);
      Ok(())
    }
    transactions::r#sendTerminalResponseToSim => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_contents: alloc::string::String = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#sendTerminalResponseToSim(_arg_serial, &_arg_contents);
      Ok(())
    }
    transactions::r#setAllowedCarriers => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_carriers: crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_CarrierRestrictions = _aidl_data.read()?;
      let _arg_multiSimPolicy: crate::mangled::_7_android_8_hardware_5_radio_3_sim_21_SimLockMultiSimPolicy = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setAllowedCarriers(_arg_serial, &_arg_carriers, _arg_multiSimPolicy);
      Ok(())
    }
    transactions::r#setCarrierInfoForImsiEncryption => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_imsiEncryptionInfo: crate::mangled::_7_android_8_hardware_5_radio_3_sim_18_ImsiEncryptionInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setCarrierInfoForImsiEncryption(_arg_serial, &_arg_imsiEncryptionInfo);
      Ok(())
    }
    transactions::r#setCdmaSubscriptionSource => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_cdmaSub: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setCdmaSubscriptionSource(_arg_serial, _arg_cdmaSub);
      Ok(())
    }
    transactions::r#setFacilityLockForApp => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_facility: alloc::string::String = _aidl_data.read()?;
      let _arg_lockState: bool = _aidl_data.read()?;
      let _arg_password: alloc::string::String = _aidl_data.read()?;
      let _arg_serviceClass: i32 = _aidl_data.read()?;
      let _arg_appId: alloc::string::String = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setFacilityLockForApp(_arg_serial, &_arg_facility, _arg_lockState, &_arg_password, _arg_serviceClass, &_arg_appId);
      Ok(())
    }
    transactions::r#setResponseFunctions => {
      let _arg_radioSimResponse: binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_3_sim_17_IRadioSimResponse> = _aidl_data.read()?;
      let _arg_radioSimIndication: binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_IRadioSimIndication> = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setResponseFunctions(&_arg_radioSimResponse, &_arg_radioSimIndication);
      Ok(())
    }
    transactions::r#setSimCardPower => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_powerUp: crate::mangled::_7_android_8_hardware_5_radio_3_sim_14_CardPowerState = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setSimCardPower(_arg_serial, _arg_powerUp);
      Ok(())
    }
    transactions::r#setUiccSubscription => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_uiccSub: crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_SelectUiccSub = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setUiccSubscription(_arg_serial, &_arg_uiccSub);
      Ok(())
    }
    transactions::r#supplyIccPin2ForApp => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_pin2: alloc::string::String = _aidl_data.read()?;
      let _arg_aid: alloc::string::String = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#supplyIccPin2ForApp(_arg_serial, &_arg_pin2, &_arg_aid);
      Ok(())
    }
    transactions::r#supplyIccPinForApp => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_pin: alloc::string::String = _aidl_data.read()?;
      let _arg_aid: alloc::string::String = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#supplyIccPinForApp(_arg_serial, &_arg_pin, &_arg_aid);
      Ok(())
    }
    transactions::r#supplyIccPuk2ForApp => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_puk2: alloc::string::String = _aidl_data.read()?;
      let _arg_pin2: alloc::string::String = _aidl_data.read()?;
      let _arg_aid: alloc::string::String = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#supplyIccPuk2ForApp(_arg_serial, &_arg_puk2, &_arg_pin2, &_arg_aid);
      Ok(())
    }
    transactions::r#supplyIccPukForApp => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_puk: alloc::string::String = _aidl_data.read()?;
      let _arg_pin: alloc::string::String = _aidl_data.read()?;
      let _arg_aid: alloc::string::String = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#supplyIccPukForApp(_arg_serial, &_arg_puk, &_arg_pin, &_arg_aid);
      Ok(())
    }
    transactions::r#supplySimDepersonalization => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_persoType: crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_PersoSubstate = _aidl_data.read()?;
      let _arg_controlKey: alloc::string::String = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#supplySimDepersonalization(_arg_serial, _arg_persoType, &_arg_controlKey);
      Ok(())
    }
    transactions::r#updateSimPhonebookRecords => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_recordInfo: crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_PhonebookRecordInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#updateSimPhonebookRecords(_arg_serial, &_arg_recordInfo);
      Ok(())
    }
    transactions::r#iccCloseLogicalChannelWithSessionInfo => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_sessionInfo: crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_SessionInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#iccCloseLogicalChannelWithSessionInfo(_arg_serial, &_arg_sessionInfo);
      Ok(())
    }
    transactions::r#getInterfaceVersion => {
      let _aidl_return = _aidl_service.r#getInterfaceVersion();
      match &_aidl_return {
        Ok(_aidl_return) => {
          _aidl_reply.write(&binder::Status::from(binder::StatusCode::OK))?;
          _aidl_reply.write(_aidl_return)?;
        }
        Err(_aidl_status) => _aidl_reply.write(_aidl_status)?
      }
      Ok(())
    }
    _ => Err(binder::StatusCode::UNKNOWN_TRANSACTION)
  }
}
pub(crate) mod mangled {
 pub use super::r#IRadioSim as _7_android_8_hardware_5_radio_3_sim_9_IRadioSim;
}
