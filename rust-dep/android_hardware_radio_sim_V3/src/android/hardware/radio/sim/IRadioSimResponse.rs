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
  IRadioSimResponse["android.hardware.radio.sim.IRadioSimResponse"] {
    native: BnRadioSimResponse(on_transact),
    proxy: BpRadioSimResponse {
      cached_version: core::sync::atomic::AtomicI32 = core::sync::atomic::AtomicI32::new(-1)
    },
    async: IRadioSimResponseAsync(try_into_local_async),
    stability: binder::binder_impl::Stability::Vintf,
  }
}
pub trait IRadioSimResponse: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.sim.IRadioSimResponse" }
  fn r#acknowledgeRequest<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#areUiccApplicationsEnabledResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enabled: bool) -> binder::Result<()>;
  fn r#changeIccPin2ForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<()>;
  fn r#changeIccPinForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<()>;
  fn r#enableUiccApplicationsResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#getAllowedCarriersResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_carriers: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_CarrierRestrictions, _arg_multiSimPolicy: crate::mangled::_7_android_8_hardware_5_radio_3_sim_21_SimLockMultiSimPolicy) -> binder::Result<()>;
  fn r#getCdmaSubscriptionResponse<'a, 'l1, 'l2, 'l3, 'l4, 'l5, 'l6, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_mdn: &'l2 str, _arg_hSid: &'l3 str, _arg_hNid: &'l4 str, _arg_min: &'l5 str, _arg_prl: &'l6 str) -> binder::Result<()>;
  fn r#getCdmaSubscriptionSourceResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_source: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource) -> binder::Result<()>;
  fn r#getFacilityLockForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_response: i32) -> binder::Result<()>;
  fn r#getIccCardStatusResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_cardStatus: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_10_CardStatus) -> binder::Result<()>;
  fn r#getImsiForAppResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_imsi: &'l2 str) -> binder::Result<()>;
  fn r#getSimPhonebookCapacityResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_capacity: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_17_PhonebookCapacity) -> binder::Result<()>;
  fn r#getSimPhonebookRecordsResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  #[deprecated = "use iccCloseLogicalChannelWithSessionInfoResponse instead."]
  fn r#iccCloseLogicalChannelResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#iccIoForAppResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_iccIo: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::Result<()>;
  fn r#iccOpenLogicalChannelResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_channelId: i32, _arg_selectResponse: &'l2 [u8]) -> binder::Result<()>;
  fn r#iccTransmitApduBasicChannelResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::Result<()>;
  fn r#iccTransmitApduLogicalChannelResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::Result<()>;
  fn r#reportStkServiceIsRunningResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#requestIccSimAuthenticationResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::Result<()>;
  fn r#sendEnvelopeResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_commandResponse: &'l2 str) -> binder::Result<()>;
  fn r#sendEnvelopeWithStatusResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_iccIo: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::Result<()>;
  fn r#sendTerminalResponseToSimResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#setAllowedCarriersResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#setCarrierInfoForImsiEncryptionResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#setCdmaSubscriptionSourceResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#setFacilityLockForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_retry: i32) -> binder::Result<()>;
  fn r#setSimCardPowerResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#setUiccSubscriptionResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#supplyIccPin2ForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<()>;
  fn r#supplyIccPinForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<()>;
  fn r#supplyIccPuk2ForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<()>;
  fn r#supplyIccPukForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<()>;
  fn r#supplySimDepersonalizationResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_persoType: crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_PersoSubstate, _arg_remainingRetries: i32) -> binder::Result<()>;
  fn r#updateSimPhonebookRecordsResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_updatedRecordIndex: i32) -> binder::Result<()>;
  fn r#iccCloseLogicalChannelWithSessionInfoResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> {
    Ok(VERSION)
  }
  fn try_as_async_server<'a>(&'a self) -> Option<&'a (dyn IRadioSimResponseAsyncServer + Send + Sync)> {
    None
  }
}
pub trait IRadioSimResponseAsync<P>: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.sim.IRadioSimResponse" }
  fn r#acknowledgeRequest<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#areUiccApplicationsEnabledResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enabled: bool) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#changeIccPin2ForAppResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#changeIccPinForAppResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#enableUiccApplicationsResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getAllowedCarriersResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_carriers: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_CarrierRestrictions, _arg_multiSimPolicy: crate::mangled::_7_android_8_hardware_5_radio_3_sim_21_SimLockMultiSimPolicy) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getCdmaSubscriptionResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_mdn: &'a str, _arg_hSid: &'a str, _arg_hNid: &'a str, _arg_min: &'a str, _arg_prl: &'a str) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getCdmaSubscriptionSourceResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_source: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getFacilityLockForAppResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_response: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getIccCardStatusResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_cardStatus: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_10_CardStatus) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getImsiForAppResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_imsi: &'a str) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getSimPhonebookCapacityResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_capacity: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_17_PhonebookCapacity) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getSimPhonebookRecordsResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  #[deprecated = "use iccCloseLogicalChannelWithSessionInfoResponse instead."]
  fn r#iccCloseLogicalChannelResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#iccIoForAppResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_iccIo: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#iccOpenLogicalChannelResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_channelId: i32, _arg_selectResponse: &'a [u8]) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#iccTransmitApduBasicChannelResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#iccTransmitApduLogicalChannelResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#reportStkServiceIsRunningResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#requestIccSimAuthenticationResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#sendEnvelopeResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_commandResponse: &'a str) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#sendEnvelopeWithStatusResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_iccIo: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#sendTerminalResponseToSimResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setAllowedCarriersResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setCarrierInfoForImsiEncryptionResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setCdmaSubscriptionSourceResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setFacilityLockForAppResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_retry: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setSimCardPowerResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setUiccSubscriptionResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#supplyIccPin2ForAppResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#supplyIccPinForAppResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#supplyIccPuk2ForAppResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#supplyIccPukForAppResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#supplySimDepersonalizationResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_persoType: crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_PersoSubstate, _arg_remainingRetries: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#updateSimPhonebookRecordsResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_updatedRecordIndex: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#iccCloseLogicalChannelWithSessionInfoResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::BoxFuture<'a, binder::Result<i32>> {
    Box::pin(async move { Ok(VERSION) })
  }
}
#[::async_trait::async_trait]
pub trait IRadioSimResponseAsyncServer: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.sim.IRadioSimResponse" }
  async fn r#acknowledgeRequest<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#areUiccApplicationsEnabledResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enabled: bool) -> binder::Result<()>;
  async fn r#changeIccPin2ForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<()>;
  async fn r#changeIccPinForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<()>;
  async fn r#enableUiccApplicationsResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#getAllowedCarriersResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_carriers: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_CarrierRestrictions, _arg_multiSimPolicy: crate::mangled::_7_android_8_hardware_5_radio_3_sim_21_SimLockMultiSimPolicy) -> binder::Result<()>;
  async fn r#getCdmaSubscriptionResponse<'a, 'l1, 'l2, 'l3, 'l4, 'l5, 'l6, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_mdn: &'l2 str, _arg_hSid: &'l3 str, _arg_hNid: &'l4 str, _arg_min: &'l5 str, _arg_prl: &'l6 str) -> binder::Result<()>;
  async fn r#getCdmaSubscriptionSourceResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_source: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource) -> binder::Result<()>;
  async fn r#getFacilityLockForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_response: i32) -> binder::Result<()>;
  async fn r#getIccCardStatusResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_cardStatus: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_10_CardStatus) -> binder::Result<()>;
  async fn r#getImsiForAppResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_imsi: &'l2 str) -> binder::Result<()>;
  async fn r#getSimPhonebookCapacityResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_capacity: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_17_PhonebookCapacity) -> binder::Result<()>;
  async fn r#getSimPhonebookRecordsResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  #[deprecated = "use iccCloseLogicalChannelWithSessionInfoResponse instead."]
  async fn r#iccCloseLogicalChannelResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#iccIoForAppResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_iccIo: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::Result<()>;
  async fn r#iccOpenLogicalChannelResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_channelId: i32, _arg_selectResponse: &'l2 [u8]) -> binder::Result<()>;
  async fn r#iccTransmitApduBasicChannelResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::Result<()>;
  async fn r#iccTransmitApduLogicalChannelResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::Result<()>;
  async fn r#reportStkServiceIsRunningResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#requestIccSimAuthenticationResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::Result<()>;
  async fn r#sendEnvelopeResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_commandResponse: &'l2 str) -> binder::Result<()>;
  async fn r#sendEnvelopeWithStatusResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_iccIo: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::Result<()>;
  async fn r#sendTerminalResponseToSimResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#setAllowedCarriersResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#setCarrierInfoForImsiEncryptionResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#setCdmaSubscriptionSourceResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#setFacilityLockForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_retry: i32) -> binder::Result<()>;
  async fn r#setSimCardPowerResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#setUiccSubscriptionResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#supplyIccPin2ForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<()>;
  async fn r#supplyIccPinForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<()>;
  async fn r#supplyIccPuk2ForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<()>;
  async fn r#supplyIccPukForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<()>;
  async fn r#supplySimDepersonalizationResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_persoType: crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_PersoSubstate, _arg_remainingRetries: i32) -> binder::Result<()>;
  async fn r#updateSimPhonebookRecordsResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_updatedRecordIndex: i32) -> binder::Result<()>;
  async fn r#iccCloseLogicalChannelWithSessionInfoResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
}
impl BnRadioSimResponse {
  /// Create a new async binder service.
  pub fn new_async_binder<T, R>(inner: T, rt: R, features: binder::BinderFeatures) -> binder::Strong<dyn IRadioSimResponse>
  where
    T: IRadioSimResponseAsyncServer + binder::Interface + Send + Sync + 'static,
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
    impl<T, R> IRadioSimResponse for Wrapper<T, R>
    where
      T: IRadioSimResponseAsyncServer + Send + Sync + 'static,
      R: binder::binder_impl::BinderAsyncRuntime + Send + Sync + 'static,
    {
      fn r#acknowledgeRequest<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#acknowledgeRequest(_arg_serial))
      }
      fn r#areUiccApplicationsEnabledResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enabled: bool) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#areUiccApplicationsEnabledResponse(_arg_info, _arg_enabled))
      }
      fn r#changeIccPin2ForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#changeIccPin2ForAppResponse(_arg_info, _arg_remainingRetries))
      }
      fn r#changeIccPinForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#changeIccPinForAppResponse(_arg_info, _arg_remainingRetries))
      }
      fn r#enableUiccApplicationsResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#enableUiccApplicationsResponse(_arg_info))
      }
      fn r#getAllowedCarriersResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_carriers: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_CarrierRestrictions, _arg_multiSimPolicy: crate::mangled::_7_android_8_hardware_5_radio_3_sim_21_SimLockMultiSimPolicy) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getAllowedCarriersResponse(_arg_info, _arg_carriers, _arg_multiSimPolicy))
      }
      fn r#getCdmaSubscriptionResponse<'a, 'l1, 'l2, 'l3, 'l4, 'l5, 'l6, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_mdn: &'l2 str, _arg_hSid: &'l3 str, _arg_hNid: &'l4 str, _arg_min: &'l5 str, _arg_prl: &'l6 str) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getCdmaSubscriptionResponse(_arg_info, _arg_mdn, _arg_hSid, _arg_hNid, _arg_min, _arg_prl))
      }
      fn r#getCdmaSubscriptionSourceResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_source: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getCdmaSubscriptionSourceResponse(_arg_info, _arg_source))
      }
      fn r#getFacilityLockForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_response: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getFacilityLockForAppResponse(_arg_info, _arg_response))
      }
      fn r#getIccCardStatusResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_cardStatus: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_10_CardStatus) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getIccCardStatusResponse(_arg_info, _arg_cardStatus))
      }
      fn r#getImsiForAppResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_imsi: &'l2 str) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getImsiForAppResponse(_arg_info, _arg_imsi))
      }
      fn r#getSimPhonebookCapacityResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_capacity: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_17_PhonebookCapacity) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getSimPhonebookCapacityResponse(_arg_info, _arg_capacity))
      }
      fn r#getSimPhonebookRecordsResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getSimPhonebookRecordsResponse(_arg_info))
      }
      fn r#iccCloseLogicalChannelResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#iccCloseLogicalChannelResponse(_arg_info))
      }
      fn r#iccIoForAppResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_iccIo: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#iccIoForAppResponse(_arg_info, _arg_iccIo))
      }
      fn r#iccOpenLogicalChannelResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_channelId: i32, _arg_selectResponse: &'l2 [u8]) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#iccOpenLogicalChannelResponse(_arg_info, _arg_channelId, _arg_selectResponse))
      }
      fn r#iccTransmitApduBasicChannelResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#iccTransmitApduBasicChannelResponse(_arg_info, _arg_result))
      }
      fn r#iccTransmitApduLogicalChannelResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#iccTransmitApduLogicalChannelResponse(_arg_info, _arg_result))
      }
      fn r#reportStkServiceIsRunningResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#reportStkServiceIsRunningResponse(_arg_info))
      }
      fn r#requestIccSimAuthenticationResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#requestIccSimAuthenticationResponse(_arg_info, _arg_result))
      }
      fn r#sendEnvelopeResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_commandResponse: &'l2 str) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#sendEnvelopeResponse(_arg_info, _arg_commandResponse))
      }
      fn r#sendEnvelopeWithStatusResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_iccIo: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#sendEnvelopeWithStatusResponse(_arg_info, _arg_iccIo))
      }
      fn r#sendTerminalResponseToSimResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#sendTerminalResponseToSimResponse(_arg_info))
      }
      fn r#setAllowedCarriersResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setAllowedCarriersResponse(_arg_info))
      }
      fn r#setCarrierInfoForImsiEncryptionResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setCarrierInfoForImsiEncryptionResponse(_arg_info))
      }
      fn r#setCdmaSubscriptionSourceResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setCdmaSubscriptionSourceResponse(_arg_info))
      }
      fn r#setFacilityLockForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_retry: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setFacilityLockForAppResponse(_arg_info, _arg_retry))
      }
      fn r#setSimCardPowerResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setSimCardPowerResponse(_arg_info))
      }
      fn r#setUiccSubscriptionResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setUiccSubscriptionResponse(_arg_info))
      }
      fn r#supplyIccPin2ForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#supplyIccPin2ForAppResponse(_arg_info, _arg_remainingRetries))
      }
      fn r#supplyIccPinForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#supplyIccPinForAppResponse(_arg_info, _arg_remainingRetries))
      }
      fn r#supplyIccPuk2ForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#supplyIccPuk2ForAppResponse(_arg_info, _arg_remainingRetries))
      }
      fn r#supplyIccPukForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#supplyIccPukForAppResponse(_arg_info, _arg_remainingRetries))
      }
      fn r#supplySimDepersonalizationResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_persoType: crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_PersoSubstate, _arg_remainingRetries: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#supplySimDepersonalizationResponse(_arg_info, _arg_persoType, _arg_remainingRetries))
      }
      fn r#updateSimPhonebookRecordsResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_updatedRecordIndex: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#updateSimPhonebookRecordsResponse(_arg_info, _arg_updatedRecordIndex))
      }
      fn r#iccCloseLogicalChannelWithSessionInfoResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#iccCloseLogicalChannelWithSessionInfoResponse(_arg_info))
      }
      fn try_as_async_server(&self) -> Option<&(dyn IRadioSimResponseAsyncServer + Send + Sync)> {
        Some(&self._inner)
      }
    }
    let wrapped = Wrapper { _inner: inner, _rt: rt };
    Self::new_binder(wrapped, features)
  }
  pub fn try_into_local_async<P: binder::BinderAsyncPool + 'static>(_native: binder::binder_impl::Binder<Self>) -> Option<binder::Strong<dyn IRadioSimResponseAsync<P>>> {
    struct Wrapper {
      _native: binder::binder_impl::Binder<BnRadioSimResponse>
    }
    impl binder::Interface for Wrapper {}
    impl<P: binder::BinderAsyncPool> IRadioSimResponseAsync<P> for Wrapper {
      fn r#acknowledgeRequest<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#acknowledgeRequest(_arg_serial))
      }
      fn r#areUiccApplicationsEnabledResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enabled: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#areUiccApplicationsEnabledResponse(_arg_info, _arg_enabled))
      }
      fn r#changeIccPin2ForAppResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#changeIccPin2ForAppResponse(_arg_info, _arg_remainingRetries))
      }
      fn r#changeIccPinForAppResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#changeIccPinForAppResponse(_arg_info, _arg_remainingRetries))
      }
      fn r#enableUiccApplicationsResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#enableUiccApplicationsResponse(_arg_info))
      }
      fn r#getAllowedCarriersResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_carriers: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_CarrierRestrictions, _arg_multiSimPolicy: crate::mangled::_7_android_8_hardware_5_radio_3_sim_21_SimLockMultiSimPolicy) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getAllowedCarriersResponse(_arg_info, _arg_carriers, _arg_multiSimPolicy))
      }
      fn r#getCdmaSubscriptionResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_mdn: &'a str, _arg_hSid: &'a str, _arg_hNid: &'a str, _arg_min: &'a str, _arg_prl: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getCdmaSubscriptionResponse(_arg_info, _arg_mdn, _arg_hSid, _arg_hNid, _arg_min, _arg_prl))
      }
      fn r#getCdmaSubscriptionSourceResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_source: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getCdmaSubscriptionSourceResponse(_arg_info, _arg_source))
      }
      fn r#getFacilityLockForAppResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_response: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getFacilityLockForAppResponse(_arg_info, _arg_response))
      }
      fn r#getIccCardStatusResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_cardStatus: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_10_CardStatus) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getIccCardStatusResponse(_arg_info, _arg_cardStatus))
      }
      fn r#getImsiForAppResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_imsi: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getImsiForAppResponse(_arg_info, _arg_imsi))
      }
      fn r#getSimPhonebookCapacityResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_capacity: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_17_PhonebookCapacity) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getSimPhonebookCapacityResponse(_arg_info, _arg_capacity))
      }
      fn r#getSimPhonebookRecordsResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getSimPhonebookRecordsResponse(_arg_info))
      }
      fn r#iccCloseLogicalChannelResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#iccCloseLogicalChannelResponse(_arg_info))
      }
      fn r#iccIoForAppResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_iccIo: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#iccIoForAppResponse(_arg_info, _arg_iccIo))
      }
      fn r#iccOpenLogicalChannelResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_channelId: i32, _arg_selectResponse: &'a [u8]) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#iccOpenLogicalChannelResponse(_arg_info, _arg_channelId, _arg_selectResponse))
      }
      fn r#iccTransmitApduBasicChannelResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#iccTransmitApduBasicChannelResponse(_arg_info, _arg_result))
      }
      fn r#iccTransmitApduLogicalChannelResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#iccTransmitApduLogicalChannelResponse(_arg_info, _arg_result))
      }
      fn r#reportStkServiceIsRunningResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#reportStkServiceIsRunningResponse(_arg_info))
      }
      fn r#requestIccSimAuthenticationResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#requestIccSimAuthenticationResponse(_arg_info, _arg_result))
      }
      fn r#sendEnvelopeResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_commandResponse: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#sendEnvelopeResponse(_arg_info, _arg_commandResponse))
      }
      fn r#sendEnvelopeWithStatusResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_iccIo: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#sendEnvelopeWithStatusResponse(_arg_info, _arg_iccIo))
      }
      fn r#sendTerminalResponseToSimResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#sendTerminalResponseToSimResponse(_arg_info))
      }
      fn r#setAllowedCarriersResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setAllowedCarriersResponse(_arg_info))
      }
      fn r#setCarrierInfoForImsiEncryptionResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setCarrierInfoForImsiEncryptionResponse(_arg_info))
      }
      fn r#setCdmaSubscriptionSourceResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setCdmaSubscriptionSourceResponse(_arg_info))
      }
      fn r#setFacilityLockForAppResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_retry: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setFacilityLockForAppResponse(_arg_info, _arg_retry))
      }
      fn r#setSimCardPowerResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setSimCardPowerResponse(_arg_info))
      }
      fn r#setUiccSubscriptionResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setUiccSubscriptionResponse(_arg_info))
      }
      fn r#supplyIccPin2ForAppResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#supplyIccPin2ForAppResponse(_arg_info, _arg_remainingRetries))
      }
      fn r#supplyIccPinForAppResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#supplyIccPinForAppResponse(_arg_info, _arg_remainingRetries))
      }
      fn r#supplyIccPuk2ForAppResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#supplyIccPuk2ForAppResponse(_arg_info, _arg_remainingRetries))
      }
      fn r#supplyIccPukForAppResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#supplyIccPukForAppResponse(_arg_info, _arg_remainingRetries))
      }
      fn r#supplySimDepersonalizationResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_persoType: crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_PersoSubstate, _arg_remainingRetries: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#supplySimDepersonalizationResponse(_arg_info, _arg_persoType, _arg_remainingRetries))
      }
      fn r#updateSimPhonebookRecordsResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_updatedRecordIndex: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#updateSimPhonebookRecordsResponse(_arg_info, _arg_updatedRecordIndex))
      }
      fn r#iccCloseLogicalChannelWithSessionInfoResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#iccCloseLogicalChannelWithSessionInfoResponse(_arg_info))
      }
    }
    if _native.try_as_async_server().is_some() {
      Some(binder::Strong::new(Box::new(Wrapper { _native }) as Box<dyn IRadioSimResponseAsync<P>>))
    } else {
      None
    }
  }
}
pub mod transactions {
  pub const r#acknowledgeRequest: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 0;
  pub const r#areUiccApplicationsEnabledResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 1;
  pub const r#changeIccPin2ForAppResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 2;
  pub const r#changeIccPinForAppResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 3;
  pub const r#enableUiccApplicationsResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 4;
  pub const r#getAllowedCarriersResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 5;
  pub const r#getCdmaSubscriptionResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 6;
  pub const r#getCdmaSubscriptionSourceResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 7;
  pub const r#getFacilityLockForAppResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 8;
  pub const r#getIccCardStatusResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 9;
  pub const r#getImsiForAppResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 10;
  pub const r#getSimPhonebookCapacityResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 11;
  pub const r#getSimPhonebookRecordsResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 12;
  pub const r#iccCloseLogicalChannelResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 13;
  pub const r#iccIoForAppResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 14;
  pub const r#iccOpenLogicalChannelResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 15;
  pub const r#iccTransmitApduBasicChannelResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 16;
  pub const r#iccTransmitApduLogicalChannelResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 17;
  pub const r#reportStkServiceIsRunningResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 18;
  pub const r#requestIccSimAuthenticationResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 19;
  pub const r#sendEnvelopeResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 20;
  pub const r#sendEnvelopeWithStatusResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 21;
  pub const r#sendTerminalResponseToSimResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 22;
  pub const r#setAllowedCarriersResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 23;
  pub const r#setCarrierInfoForImsiEncryptionResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 24;
  pub const r#setCdmaSubscriptionSourceResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 25;
  pub const r#setFacilityLockForAppResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 26;
  pub const r#setSimCardPowerResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 27;
  pub const r#setUiccSubscriptionResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 28;
  pub const r#supplyIccPin2ForAppResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 29;
  pub const r#supplyIccPinForAppResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 30;
  pub const r#supplyIccPuk2ForAppResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 31;
  pub const r#supplyIccPukForAppResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 32;
  pub const r#supplySimDepersonalizationResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 33;
  pub const r#updateSimPhonebookRecordsResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 34;
  pub const r#iccCloseLogicalChannelWithSessionInfoResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 35;
  pub const r#getInterfaceVersion: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 16777214;
}
pub const VERSION: i32 = 3;
impl BpRadioSimResponse {
  fn build_parcel_acknowledgeRequest(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_acknowledgeRequest(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_areUiccApplicationsEnabledResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enabled: bool) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(&_arg_enabled)?;
    Ok(aidl_data)
  }
  fn read_response_areUiccApplicationsEnabledResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enabled: bool, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_changeIccPin2ForAppResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(&_arg_remainingRetries)?;
    Ok(aidl_data)
  }
  fn read_response_changeIccPin2ForAppResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_changeIccPinForAppResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(&_arg_remainingRetries)?;
    Ok(aidl_data)
  }
  fn read_response_changeIccPinForAppResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_enableUiccApplicationsResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_enableUiccApplicationsResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getAllowedCarriersResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_carriers: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_CarrierRestrictions, _arg_multiSimPolicy: crate::mangled::_7_android_8_hardware_5_radio_3_sim_21_SimLockMultiSimPolicy) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(_arg_carriers)?;
    aidl_data.write(&_arg_multiSimPolicy)?;
    Ok(aidl_data)
  }
  fn read_response_getAllowedCarriersResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_carriers: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_CarrierRestrictions, _arg_multiSimPolicy: crate::mangled::_7_android_8_hardware_5_radio_3_sim_21_SimLockMultiSimPolicy, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getCdmaSubscriptionResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_mdn: &str, _arg_hSid: &str, _arg_hNid: &str, _arg_min: &str, _arg_prl: &str) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(_arg_mdn)?;
    aidl_data.write(_arg_hSid)?;
    aidl_data.write(_arg_hNid)?;
    aidl_data.write(_arg_min)?;
    aidl_data.write(_arg_prl)?;
    Ok(aidl_data)
  }
  fn read_response_getCdmaSubscriptionResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_mdn: &str, _arg_hSid: &str, _arg_hNid: &str, _arg_min: &str, _arg_prl: &str, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getCdmaSubscriptionSourceResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_source: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(&_arg_source)?;
    Ok(aidl_data)
  }
  fn read_response_getCdmaSubscriptionSourceResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_source: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getFacilityLockForAppResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_response: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(&_arg_response)?;
    Ok(aidl_data)
  }
  fn read_response_getFacilityLockForAppResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_response: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getIccCardStatusResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_cardStatus: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_10_CardStatus) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(_arg_cardStatus)?;
    Ok(aidl_data)
  }
  fn read_response_getIccCardStatusResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_cardStatus: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_10_CardStatus, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getImsiForAppResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_imsi: &str) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(_arg_imsi)?;
    Ok(aidl_data)
  }
  fn read_response_getImsiForAppResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_imsi: &str, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getSimPhonebookCapacityResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_capacity: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_17_PhonebookCapacity) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(_arg_capacity)?;
    Ok(aidl_data)
  }
  fn read_response_getSimPhonebookCapacityResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_capacity: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_17_PhonebookCapacity, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getSimPhonebookRecordsResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_getSimPhonebookRecordsResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_iccCloseLogicalChannelResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_iccCloseLogicalChannelResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_iccIoForAppResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_iccIo: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(_arg_iccIo)?;
    Ok(aidl_data)
  }
  fn read_response_iccIoForAppResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_iccIo: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_iccOpenLogicalChannelResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_channelId: i32, _arg_selectResponse: &[u8]) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(&_arg_channelId)?;
    aidl_data.write(_arg_selectResponse)?;
    Ok(aidl_data)
  }
  fn read_response_iccOpenLogicalChannelResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_channelId: i32, _arg_selectResponse: &[u8], _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_iccTransmitApduBasicChannelResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(_arg_result)?;
    Ok(aidl_data)
  }
  fn read_response_iccTransmitApduBasicChannelResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_iccTransmitApduLogicalChannelResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(_arg_result)?;
    Ok(aidl_data)
  }
  fn read_response_iccTransmitApduLogicalChannelResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_reportStkServiceIsRunningResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_reportStkServiceIsRunningResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_requestIccSimAuthenticationResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(_arg_result)?;
    Ok(aidl_data)
  }
  fn read_response_requestIccSimAuthenticationResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_sendEnvelopeResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_commandResponse: &str) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(_arg_commandResponse)?;
    Ok(aidl_data)
  }
  fn read_response_sendEnvelopeResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_commandResponse: &str, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_sendEnvelopeWithStatusResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_iccIo: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(_arg_iccIo)?;
    Ok(aidl_data)
  }
  fn read_response_sendEnvelopeWithStatusResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_iccIo: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_sendTerminalResponseToSimResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_sendTerminalResponseToSimResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setAllowedCarriersResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_setAllowedCarriersResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setCarrierInfoForImsiEncryptionResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_setCarrierInfoForImsiEncryptionResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setCdmaSubscriptionSourceResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_setCdmaSubscriptionSourceResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setFacilityLockForAppResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_retry: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(&_arg_retry)?;
    Ok(aidl_data)
  }
  fn read_response_setFacilityLockForAppResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_retry: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setSimCardPowerResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_setSimCardPowerResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setUiccSubscriptionResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_setUiccSubscriptionResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_supplyIccPin2ForAppResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(&_arg_remainingRetries)?;
    Ok(aidl_data)
  }
  fn read_response_supplyIccPin2ForAppResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_supplyIccPinForAppResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(&_arg_remainingRetries)?;
    Ok(aidl_data)
  }
  fn read_response_supplyIccPinForAppResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_supplyIccPuk2ForAppResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(&_arg_remainingRetries)?;
    Ok(aidl_data)
  }
  fn read_response_supplyIccPuk2ForAppResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_supplyIccPukForAppResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(&_arg_remainingRetries)?;
    Ok(aidl_data)
  }
  fn read_response_supplyIccPukForAppResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_supplySimDepersonalizationResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_persoType: crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_PersoSubstate, _arg_remainingRetries: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(&_arg_persoType)?;
    aidl_data.write(&_arg_remainingRetries)?;
    Ok(aidl_data)
  }
  fn read_response_supplySimDepersonalizationResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_persoType: crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_PersoSubstate, _arg_remainingRetries: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_updateSimPhonebookRecordsResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_updatedRecordIndex: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(&_arg_updatedRecordIndex)?;
    Ok(aidl_data)
  }
  fn read_response_updateSimPhonebookRecordsResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_updatedRecordIndex: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_iccCloseLogicalChannelWithSessionInfoResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_iccCloseLogicalChannelWithSessionInfoResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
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
impl IRadioSimResponse for BpRadioSimResponse {
  fn r#acknowledgeRequest<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_acknowledgeRequest(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#acknowledgeRequest, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_acknowledgeRequest(_arg_serial, _aidl_reply)
  }
  fn r#areUiccApplicationsEnabledResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enabled: bool) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_areUiccApplicationsEnabledResponse(_arg_info, _arg_enabled)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#areUiccApplicationsEnabledResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_areUiccApplicationsEnabledResponse(_arg_info, _arg_enabled, _aidl_reply)
  }
  fn r#changeIccPin2ForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_changeIccPin2ForAppResponse(_arg_info, _arg_remainingRetries)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#changeIccPin2ForAppResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_changeIccPin2ForAppResponse(_arg_info, _arg_remainingRetries, _aidl_reply)
  }
  fn r#changeIccPinForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_changeIccPinForAppResponse(_arg_info, _arg_remainingRetries)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#changeIccPinForAppResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_changeIccPinForAppResponse(_arg_info, _arg_remainingRetries, _aidl_reply)
  }
  fn r#enableUiccApplicationsResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_enableUiccApplicationsResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#enableUiccApplicationsResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_enableUiccApplicationsResponse(_arg_info, _aidl_reply)
  }
  fn r#getAllowedCarriersResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_carriers: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_CarrierRestrictions, _arg_multiSimPolicy: crate::mangled::_7_android_8_hardware_5_radio_3_sim_21_SimLockMultiSimPolicy) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getAllowedCarriersResponse(_arg_info, _arg_carriers, _arg_multiSimPolicy)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getAllowedCarriersResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getAllowedCarriersResponse(_arg_info, _arg_carriers, _arg_multiSimPolicy, _aidl_reply)
  }
  fn r#getCdmaSubscriptionResponse<'a, 'l1, 'l2, 'l3, 'l4, 'l5, 'l6, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_mdn: &'l2 str, _arg_hSid: &'l3 str, _arg_hNid: &'l4 str, _arg_min: &'l5 str, _arg_prl: &'l6 str) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getCdmaSubscriptionResponse(_arg_info, _arg_mdn, _arg_hSid, _arg_hNid, _arg_min, _arg_prl)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getCdmaSubscriptionResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getCdmaSubscriptionResponse(_arg_info, _arg_mdn, _arg_hSid, _arg_hNid, _arg_min, _arg_prl, _aidl_reply)
  }
  fn r#getCdmaSubscriptionSourceResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_source: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getCdmaSubscriptionSourceResponse(_arg_info, _arg_source)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getCdmaSubscriptionSourceResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getCdmaSubscriptionSourceResponse(_arg_info, _arg_source, _aidl_reply)
  }
  fn r#getFacilityLockForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_response: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getFacilityLockForAppResponse(_arg_info, _arg_response)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getFacilityLockForAppResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getFacilityLockForAppResponse(_arg_info, _arg_response, _aidl_reply)
  }
  fn r#getIccCardStatusResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_cardStatus: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_10_CardStatus) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getIccCardStatusResponse(_arg_info, _arg_cardStatus)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getIccCardStatusResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getIccCardStatusResponse(_arg_info, _arg_cardStatus, _aidl_reply)
  }
  fn r#getImsiForAppResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_imsi: &'l2 str) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getImsiForAppResponse(_arg_info, _arg_imsi)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getImsiForAppResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getImsiForAppResponse(_arg_info, _arg_imsi, _aidl_reply)
  }
  fn r#getSimPhonebookCapacityResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_capacity: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_17_PhonebookCapacity) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getSimPhonebookCapacityResponse(_arg_info, _arg_capacity)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getSimPhonebookCapacityResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getSimPhonebookCapacityResponse(_arg_info, _arg_capacity, _aidl_reply)
  }
  fn r#getSimPhonebookRecordsResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getSimPhonebookRecordsResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getSimPhonebookRecordsResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getSimPhonebookRecordsResponse(_arg_info, _aidl_reply)
  }
  fn r#iccCloseLogicalChannelResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_iccCloseLogicalChannelResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#iccCloseLogicalChannelResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_iccCloseLogicalChannelResponse(_arg_info, _aidl_reply)
  }
  fn r#iccIoForAppResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_iccIo: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_iccIoForAppResponse(_arg_info, _arg_iccIo)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#iccIoForAppResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_iccIoForAppResponse(_arg_info, _arg_iccIo, _aidl_reply)
  }
  fn r#iccOpenLogicalChannelResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_channelId: i32, _arg_selectResponse: &'l2 [u8]) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_iccOpenLogicalChannelResponse(_arg_info, _arg_channelId, _arg_selectResponse)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#iccOpenLogicalChannelResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_iccOpenLogicalChannelResponse(_arg_info, _arg_channelId, _arg_selectResponse, _aidl_reply)
  }
  fn r#iccTransmitApduBasicChannelResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_iccTransmitApduBasicChannelResponse(_arg_info, _arg_result)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#iccTransmitApduBasicChannelResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_iccTransmitApduBasicChannelResponse(_arg_info, _arg_result, _aidl_reply)
  }
  fn r#iccTransmitApduLogicalChannelResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_iccTransmitApduLogicalChannelResponse(_arg_info, _arg_result)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#iccTransmitApduLogicalChannelResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_iccTransmitApduLogicalChannelResponse(_arg_info, _arg_result, _aidl_reply)
  }
  fn r#reportStkServiceIsRunningResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_reportStkServiceIsRunningResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#reportStkServiceIsRunningResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_reportStkServiceIsRunningResponse(_arg_info, _aidl_reply)
  }
  fn r#requestIccSimAuthenticationResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_requestIccSimAuthenticationResponse(_arg_info, _arg_result)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#requestIccSimAuthenticationResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_requestIccSimAuthenticationResponse(_arg_info, _arg_result, _aidl_reply)
  }
  fn r#sendEnvelopeResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_commandResponse: &'l2 str) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_sendEnvelopeResponse(_arg_info, _arg_commandResponse)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#sendEnvelopeResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_sendEnvelopeResponse(_arg_info, _arg_commandResponse, _aidl_reply)
  }
  fn r#sendEnvelopeWithStatusResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_iccIo: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_sendEnvelopeWithStatusResponse(_arg_info, _arg_iccIo)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#sendEnvelopeWithStatusResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_sendEnvelopeWithStatusResponse(_arg_info, _arg_iccIo, _aidl_reply)
  }
  fn r#sendTerminalResponseToSimResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_sendTerminalResponseToSimResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#sendTerminalResponseToSimResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_sendTerminalResponseToSimResponse(_arg_info, _aidl_reply)
  }
  fn r#setAllowedCarriersResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setAllowedCarriersResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setAllowedCarriersResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setAllowedCarriersResponse(_arg_info, _aidl_reply)
  }
  fn r#setCarrierInfoForImsiEncryptionResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setCarrierInfoForImsiEncryptionResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setCarrierInfoForImsiEncryptionResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setCarrierInfoForImsiEncryptionResponse(_arg_info, _aidl_reply)
  }
  fn r#setCdmaSubscriptionSourceResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setCdmaSubscriptionSourceResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setCdmaSubscriptionSourceResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setCdmaSubscriptionSourceResponse(_arg_info, _aidl_reply)
  }
  fn r#setFacilityLockForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_retry: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setFacilityLockForAppResponse(_arg_info, _arg_retry)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setFacilityLockForAppResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setFacilityLockForAppResponse(_arg_info, _arg_retry, _aidl_reply)
  }
  fn r#setSimCardPowerResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setSimCardPowerResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setSimCardPowerResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setSimCardPowerResponse(_arg_info, _aidl_reply)
  }
  fn r#setUiccSubscriptionResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setUiccSubscriptionResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setUiccSubscriptionResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setUiccSubscriptionResponse(_arg_info, _aidl_reply)
  }
  fn r#supplyIccPin2ForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_supplyIccPin2ForAppResponse(_arg_info, _arg_remainingRetries)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#supplyIccPin2ForAppResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_supplyIccPin2ForAppResponse(_arg_info, _arg_remainingRetries, _aidl_reply)
  }
  fn r#supplyIccPinForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_supplyIccPinForAppResponse(_arg_info, _arg_remainingRetries)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#supplyIccPinForAppResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_supplyIccPinForAppResponse(_arg_info, _arg_remainingRetries, _aidl_reply)
  }
  fn r#supplyIccPuk2ForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_supplyIccPuk2ForAppResponse(_arg_info, _arg_remainingRetries)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#supplyIccPuk2ForAppResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_supplyIccPuk2ForAppResponse(_arg_info, _arg_remainingRetries, _aidl_reply)
  }
  fn r#supplyIccPukForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_supplyIccPukForAppResponse(_arg_info, _arg_remainingRetries)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#supplyIccPukForAppResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_supplyIccPukForAppResponse(_arg_info, _arg_remainingRetries, _aidl_reply)
  }
  fn r#supplySimDepersonalizationResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_persoType: crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_PersoSubstate, _arg_remainingRetries: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_supplySimDepersonalizationResponse(_arg_info, _arg_persoType, _arg_remainingRetries)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#supplySimDepersonalizationResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_supplySimDepersonalizationResponse(_arg_info, _arg_persoType, _arg_remainingRetries, _aidl_reply)
  }
  fn r#updateSimPhonebookRecordsResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_updatedRecordIndex: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_updateSimPhonebookRecordsResponse(_arg_info, _arg_updatedRecordIndex)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#updateSimPhonebookRecordsResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_updateSimPhonebookRecordsResponse(_arg_info, _arg_updatedRecordIndex, _aidl_reply)
  }
  fn r#iccCloseLogicalChannelWithSessionInfoResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_iccCloseLogicalChannelWithSessionInfoResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#iccCloseLogicalChannelWithSessionInfoResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_iccCloseLogicalChannelWithSessionInfoResponse(_arg_info, _aidl_reply)
  }
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> {
    let _aidl_version = self.cached_version.load(core::sync::atomic::Ordering::Relaxed);
    if _aidl_version != -1 { return Ok(_aidl_version); }
    let _aidl_data = self.build_parcel_getInterfaceVersion()?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getInterfaceVersion, _aidl_data, FLAG_PRIVATE_LOCAL);
    self.read_response_getInterfaceVersion(_aidl_reply)
  }
}
impl<P: binder::BinderAsyncPool> IRadioSimResponseAsync<P> for BpRadioSimResponse {
  fn r#acknowledgeRequest<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_acknowledgeRequest(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#acknowledgeRequest, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_acknowledgeRequest(_arg_serial, _aidl_reply)
      }
    )
  }
  fn r#areUiccApplicationsEnabledResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enabled: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_areUiccApplicationsEnabledResponse(_arg_info, _arg_enabled) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#areUiccApplicationsEnabledResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_areUiccApplicationsEnabledResponse(_arg_info, _arg_enabled, _aidl_reply)
      }
    )
  }
  fn r#changeIccPin2ForAppResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_changeIccPin2ForAppResponse(_arg_info, _arg_remainingRetries) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#changeIccPin2ForAppResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_changeIccPin2ForAppResponse(_arg_info, _arg_remainingRetries, _aidl_reply)
      }
    )
  }
  fn r#changeIccPinForAppResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_changeIccPinForAppResponse(_arg_info, _arg_remainingRetries) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#changeIccPinForAppResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_changeIccPinForAppResponse(_arg_info, _arg_remainingRetries, _aidl_reply)
      }
    )
  }
  fn r#enableUiccApplicationsResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_enableUiccApplicationsResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#enableUiccApplicationsResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_enableUiccApplicationsResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#getAllowedCarriersResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_carriers: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_CarrierRestrictions, _arg_multiSimPolicy: crate::mangled::_7_android_8_hardware_5_radio_3_sim_21_SimLockMultiSimPolicy) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getAllowedCarriersResponse(_arg_info, _arg_carriers, _arg_multiSimPolicy) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getAllowedCarriersResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getAllowedCarriersResponse(_arg_info, _arg_carriers, _arg_multiSimPolicy, _aidl_reply)
      }
    )
  }
  fn r#getCdmaSubscriptionResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_mdn: &'a str, _arg_hSid: &'a str, _arg_hNid: &'a str, _arg_min: &'a str, _arg_prl: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getCdmaSubscriptionResponse(_arg_info, _arg_mdn, _arg_hSid, _arg_hNid, _arg_min, _arg_prl) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getCdmaSubscriptionResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getCdmaSubscriptionResponse(_arg_info, _arg_mdn, _arg_hSid, _arg_hNid, _arg_min, _arg_prl, _aidl_reply)
      }
    )
  }
  fn r#getCdmaSubscriptionSourceResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_source: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getCdmaSubscriptionSourceResponse(_arg_info, _arg_source) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getCdmaSubscriptionSourceResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getCdmaSubscriptionSourceResponse(_arg_info, _arg_source, _aidl_reply)
      }
    )
  }
  fn r#getFacilityLockForAppResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_response: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getFacilityLockForAppResponse(_arg_info, _arg_response) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getFacilityLockForAppResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getFacilityLockForAppResponse(_arg_info, _arg_response, _aidl_reply)
      }
    )
  }
  fn r#getIccCardStatusResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_cardStatus: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_10_CardStatus) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getIccCardStatusResponse(_arg_info, _arg_cardStatus) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getIccCardStatusResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getIccCardStatusResponse(_arg_info, _arg_cardStatus, _aidl_reply)
      }
    )
  }
  fn r#getImsiForAppResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_imsi: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getImsiForAppResponse(_arg_info, _arg_imsi) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getImsiForAppResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getImsiForAppResponse(_arg_info, _arg_imsi, _aidl_reply)
      }
    )
  }
  fn r#getSimPhonebookCapacityResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_capacity: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_17_PhonebookCapacity) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getSimPhonebookCapacityResponse(_arg_info, _arg_capacity) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getSimPhonebookCapacityResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getSimPhonebookCapacityResponse(_arg_info, _arg_capacity, _aidl_reply)
      }
    )
  }
  fn r#getSimPhonebookRecordsResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getSimPhonebookRecordsResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getSimPhonebookRecordsResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getSimPhonebookRecordsResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#iccCloseLogicalChannelResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_iccCloseLogicalChannelResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#iccCloseLogicalChannelResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_iccCloseLogicalChannelResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#iccIoForAppResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_iccIo: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_iccIoForAppResponse(_arg_info, _arg_iccIo) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#iccIoForAppResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_iccIoForAppResponse(_arg_info, _arg_iccIo, _aidl_reply)
      }
    )
  }
  fn r#iccOpenLogicalChannelResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_channelId: i32, _arg_selectResponse: &'a [u8]) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_iccOpenLogicalChannelResponse(_arg_info, _arg_channelId, _arg_selectResponse) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#iccOpenLogicalChannelResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_iccOpenLogicalChannelResponse(_arg_info, _arg_channelId, _arg_selectResponse, _aidl_reply)
      }
    )
  }
  fn r#iccTransmitApduBasicChannelResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_iccTransmitApduBasicChannelResponse(_arg_info, _arg_result) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#iccTransmitApduBasicChannelResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_iccTransmitApduBasicChannelResponse(_arg_info, _arg_result, _aidl_reply)
      }
    )
  }
  fn r#iccTransmitApduLogicalChannelResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_iccTransmitApduLogicalChannelResponse(_arg_info, _arg_result) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#iccTransmitApduLogicalChannelResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_iccTransmitApduLogicalChannelResponse(_arg_info, _arg_result, _aidl_reply)
      }
    )
  }
  fn r#reportStkServiceIsRunningResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_reportStkServiceIsRunningResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#reportStkServiceIsRunningResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_reportStkServiceIsRunningResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#requestIccSimAuthenticationResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_requestIccSimAuthenticationResponse(_arg_info, _arg_result) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#requestIccSimAuthenticationResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_requestIccSimAuthenticationResponse(_arg_info, _arg_result, _aidl_reply)
      }
    )
  }
  fn r#sendEnvelopeResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_commandResponse: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_sendEnvelopeResponse(_arg_info, _arg_commandResponse) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#sendEnvelopeResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_sendEnvelopeResponse(_arg_info, _arg_commandResponse, _aidl_reply)
      }
    )
  }
  fn r#sendEnvelopeWithStatusResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_iccIo: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_sendEnvelopeWithStatusResponse(_arg_info, _arg_iccIo) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#sendEnvelopeWithStatusResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_sendEnvelopeWithStatusResponse(_arg_info, _arg_iccIo, _aidl_reply)
      }
    )
  }
  fn r#sendTerminalResponseToSimResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_sendTerminalResponseToSimResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#sendTerminalResponseToSimResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_sendTerminalResponseToSimResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#setAllowedCarriersResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setAllowedCarriersResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setAllowedCarriersResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setAllowedCarriersResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#setCarrierInfoForImsiEncryptionResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setCarrierInfoForImsiEncryptionResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setCarrierInfoForImsiEncryptionResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setCarrierInfoForImsiEncryptionResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#setCdmaSubscriptionSourceResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setCdmaSubscriptionSourceResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setCdmaSubscriptionSourceResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setCdmaSubscriptionSourceResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#setFacilityLockForAppResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_retry: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setFacilityLockForAppResponse(_arg_info, _arg_retry) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setFacilityLockForAppResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setFacilityLockForAppResponse(_arg_info, _arg_retry, _aidl_reply)
      }
    )
  }
  fn r#setSimCardPowerResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setSimCardPowerResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setSimCardPowerResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setSimCardPowerResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#setUiccSubscriptionResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setUiccSubscriptionResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setUiccSubscriptionResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setUiccSubscriptionResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#supplyIccPin2ForAppResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_supplyIccPin2ForAppResponse(_arg_info, _arg_remainingRetries) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#supplyIccPin2ForAppResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_supplyIccPin2ForAppResponse(_arg_info, _arg_remainingRetries, _aidl_reply)
      }
    )
  }
  fn r#supplyIccPinForAppResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_supplyIccPinForAppResponse(_arg_info, _arg_remainingRetries) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#supplyIccPinForAppResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_supplyIccPinForAppResponse(_arg_info, _arg_remainingRetries, _aidl_reply)
      }
    )
  }
  fn r#supplyIccPuk2ForAppResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_supplyIccPuk2ForAppResponse(_arg_info, _arg_remainingRetries) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#supplyIccPuk2ForAppResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_supplyIccPuk2ForAppResponse(_arg_info, _arg_remainingRetries, _aidl_reply)
      }
    )
  }
  fn r#supplyIccPukForAppResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_supplyIccPukForAppResponse(_arg_info, _arg_remainingRetries) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#supplyIccPukForAppResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_supplyIccPukForAppResponse(_arg_info, _arg_remainingRetries, _aidl_reply)
      }
    )
  }
  fn r#supplySimDepersonalizationResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_persoType: crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_PersoSubstate, _arg_remainingRetries: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_supplySimDepersonalizationResponse(_arg_info, _arg_persoType, _arg_remainingRetries) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#supplySimDepersonalizationResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_supplySimDepersonalizationResponse(_arg_info, _arg_persoType, _arg_remainingRetries, _aidl_reply)
      }
    )
  }
  fn r#updateSimPhonebookRecordsResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_updatedRecordIndex: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_updateSimPhonebookRecordsResponse(_arg_info, _arg_updatedRecordIndex) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#updateSimPhonebookRecordsResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_updateSimPhonebookRecordsResponse(_arg_info, _arg_updatedRecordIndex, _aidl_reply)
      }
    )
  }
  fn r#iccCloseLogicalChannelWithSessionInfoResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_iccCloseLogicalChannelWithSessionInfoResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#iccCloseLogicalChannelWithSessionInfoResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_iccCloseLogicalChannelWithSessionInfoResponse(_arg_info, _aidl_reply)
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
impl IRadioSimResponse for binder::binder_impl::Binder<BnRadioSimResponse> {
  fn r#acknowledgeRequest<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#acknowledgeRequest(_arg_serial) }
  fn r#areUiccApplicationsEnabledResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enabled: bool) -> binder::Result<()> { self.0.r#areUiccApplicationsEnabledResponse(_arg_info, _arg_enabled) }
  fn r#changeIccPin2ForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<()> { self.0.r#changeIccPin2ForAppResponse(_arg_info, _arg_remainingRetries) }
  fn r#changeIccPinForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<()> { self.0.r#changeIccPinForAppResponse(_arg_info, _arg_remainingRetries) }
  fn r#enableUiccApplicationsResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#enableUiccApplicationsResponse(_arg_info) }
  fn r#getAllowedCarriersResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_carriers: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_CarrierRestrictions, _arg_multiSimPolicy: crate::mangled::_7_android_8_hardware_5_radio_3_sim_21_SimLockMultiSimPolicy) -> binder::Result<()> { self.0.r#getAllowedCarriersResponse(_arg_info, _arg_carriers, _arg_multiSimPolicy) }
  fn r#getCdmaSubscriptionResponse<'a, 'l1, 'l2, 'l3, 'l4, 'l5, 'l6, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_mdn: &'l2 str, _arg_hSid: &'l3 str, _arg_hNid: &'l4 str, _arg_min: &'l5 str, _arg_prl: &'l6 str) -> binder::Result<()> { self.0.r#getCdmaSubscriptionResponse(_arg_info, _arg_mdn, _arg_hSid, _arg_hNid, _arg_min, _arg_prl) }
  fn r#getCdmaSubscriptionSourceResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_source: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource) -> binder::Result<()> { self.0.r#getCdmaSubscriptionSourceResponse(_arg_info, _arg_source) }
  fn r#getFacilityLockForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_response: i32) -> binder::Result<()> { self.0.r#getFacilityLockForAppResponse(_arg_info, _arg_response) }
  fn r#getIccCardStatusResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_cardStatus: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_10_CardStatus) -> binder::Result<()> { self.0.r#getIccCardStatusResponse(_arg_info, _arg_cardStatus) }
  fn r#getImsiForAppResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_imsi: &'l2 str) -> binder::Result<()> { self.0.r#getImsiForAppResponse(_arg_info, _arg_imsi) }
  fn r#getSimPhonebookCapacityResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_capacity: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_17_PhonebookCapacity) -> binder::Result<()> { self.0.r#getSimPhonebookCapacityResponse(_arg_info, _arg_capacity) }
  fn r#getSimPhonebookRecordsResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#getSimPhonebookRecordsResponse(_arg_info) }
  fn r#iccCloseLogicalChannelResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#iccCloseLogicalChannelResponse(_arg_info) }
  fn r#iccIoForAppResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_iccIo: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::Result<()> { self.0.r#iccIoForAppResponse(_arg_info, _arg_iccIo) }
  fn r#iccOpenLogicalChannelResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_channelId: i32, _arg_selectResponse: &'l2 [u8]) -> binder::Result<()> { self.0.r#iccOpenLogicalChannelResponse(_arg_info, _arg_channelId, _arg_selectResponse) }
  fn r#iccTransmitApduBasicChannelResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::Result<()> { self.0.r#iccTransmitApduBasicChannelResponse(_arg_info, _arg_result) }
  fn r#iccTransmitApduLogicalChannelResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::Result<()> { self.0.r#iccTransmitApduLogicalChannelResponse(_arg_info, _arg_result) }
  fn r#reportStkServiceIsRunningResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#reportStkServiceIsRunningResponse(_arg_info) }
  fn r#requestIccSimAuthenticationResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::Result<()> { self.0.r#requestIccSimAuthenticationResponse(_arg_info, _arg_result) }
  fn r#sendEnvelopeResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_commandResponse: &'l2 str) -> binder::Result<()> { self.0.r#sendEnvelopeResponse(_arg_info, _arg_commandResponse) }
  fn r#sendEnvelopeWithStatusResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_iccIo: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::Result<()> { self.0.r#sendEnvelopeWithStatusResponse(_arg_info, _arg_iccIo) }
  fn r#sendTerminalResponseToSimResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#sendTerminalResponseToSimResponse(_arg_info) }
  fn r#setAllowedCarriersResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#setAllowedCarriersResponse(_arg_info) }
  fn r#setCarrierInfoForImsiEncryptionResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#setCarrierInfoForImsiEncryptionResponse(_arg_info) }
  fn r#setCdmaSubscriptionSourceResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#setCdmaSubscriptionSourceResponse(_arg_info) }
  fn r#setFacilityLockForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_retry: i32) -> binder::Result<()> { self.0.r#setFacilityLockForAppResponse(_arg_info, _arg_retry) }
  fn r#setSimCardPowerResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#setSimCardPowerResponse(_arg_info) }
  fn r#setUiccSubscriptionResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#setUiccSubscriptionResponse(_arg_info) }
  fn r#supplyIccPin2ForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<()> { self.0.r#supplyIccPin2ForAppResponse(_arg_info, _arg_remainingRetries) }
  fn r#supplyIccPinForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<()> { self.0.r#supplyIccPinForAppResponse(_arg_info, _arg_remainingRetries) }
  fn r#supplyIccPuk2ForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<()> { self.0.r#supplyIccPuk2ForAppResponse(_arg_info, _arg_remainingRetries) }
  fn r#supplyIccPukForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<()> { self.0.r#supplyIccPukForAppResponse(_arg_info, _arg_remainingRetries) }
  fn r#supplySimDepersonalizationResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_persoType: crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_PersoSubstate, _arg_remainingRetries: i32) -> binder::Result<()> { self.0.r#supplySimDepersonalizationResponse(_arg_info, _arg_persoType, _arg_remainingRetries) }
  fn r#updateSimPhonebookRecordsResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_updatedRecordIndex: i32) -> binder::Result<()> { self.0.r#updateSimPhonebookRecordsResponse(_arg_info, _arg_updatedRecordIndex) }
  fn r#iccCloseLogicalChannelWithSessionInfoResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#iccCloseLogicalChannelWithSessionInfoResponse(_arg_info) }
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> { self.0.r#getInterfaceVersion() }
}
fn on_transact(_aidl_service: &dyn IRadioSimResponse, _aidl_code: binder::binder_impl::TransactionCode, _aidl_data: &binder::binder_impl::BorrowedParcel<'_>, _aidl_reply: &mut binder::binder_impl::BorrowedParcel<'_>) -> core::result::Result<(), binder::StatusCode> {
  match _aidl_code {
    transactions::r#acknowledgeRequest => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#acknowledgeRequest(_arg_serial);
      Ok(())
    }
    transactions::r#areUiccApplicationsEnabledResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_enabled: bool = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#areUiccApplicationsEnabledResponse(&_arg_info, _arg_enabled);
      Ok(())
    }
    transactions::r#changeIccPin2ForAppResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_remainingRetries: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#changeIccPin2ForAppResponse(&_arg_info, _arg_remainingRetries);
      Ok(())
    }
    transactions::r#changeIccPinForAppResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_remainingRetries: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#changeIccPinForAppResponse(&_arg_info, _arg_remainingRetries);
      Ok(())
    }
    transactions::r#enableUiccApplicationsResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#enableUiccApplicationsResponse(&_arg_info);
      Ok(())
    }
    transactions::r#getAllowedCarriersResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_carriers: crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_CarrierRestrictions = _aidl_data.read()?;
      let _arg_multiSimPolicy: crate::mangled::_7_android_8_hardware_5_radio_3_sim_21_SimLockMultiSimPolicy = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getAllowedCarriersResponse(&_arg_info, &_arg_carriers, _arg_multiSimPolicy);
      Ok(())
    }
    transactions::r#getCdmaSubscriptionResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_mdn: alloc::string::String = _aidl_data.read()?;
      let _arg_hSid: alloc::string::String = _aidl_data.read()?;
      let _arg_hNid: alloc::string::String = _aidl_data.read()?;
      let _arg_min: alloc::string::String = _aidl_data.read()?;
      let _arg_prl: alloc::string::String = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getCdmaSubscriptionResponse(&_arg_info, &_arg_mdn, &_arg_hSid, &_arg_hNid, &_arg_min, &_arg_prl);
      Ok(())
    }
    transactions::r#getCdmaSubscriptionSourceResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_source: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getCdmaSubscriptionSourceResponse(&_arg_info, _arg_source);
      Ok(())
    }
    transactions::r#getFacilityLockForAppResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_response: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getFacilityLockForAppResponse(&_arg_info, _arg_response);
      Ok(())
    }
    transactions::r#getIccCardStatusResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_cardStatus: crate::mangled::_7_android_8_hardware_5_radio_3_sim_10_CardStatus = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getIccCardStatusResponse(&_arg_info, &_arg_cardStatus);
      Ok(())
    }
    transactions::r#getImsiForAppResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_imsi: alloc::string::String = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getImsiForAppResponse(&_arg_info, &_arg_imsi);
      Ok(())
    }
    transactions::r#getSimPhonebookCapacityResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_capacity: crate::mangled::_7_android_8_hardware_5_radio_3_sim_17_PhonebookCapacity = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getSimPhonebookCapacityResponse(&_arg_info, &_arg_capacity);
      Ok(())
    }
    transactions::r#getSimPhonebookRecordsResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getSimPhonebookRecordsResponse(&_arg_info);
      Ok(())
    }
    transactions::r#iccCloseLogicalChannelResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#iccCloseLogicalChannelResponse(&_arg_info);
      Ok(())
    }
    transactions::r#iccIoForAppResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_iccIo: crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#iccIoForAppResponse(&_arg_info, &_arg_iccIo);
      Ok(())
    }
    transactions::r#iccOpenLogicalChannelResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_channelId: i32 = _aidl_data.read()?;
      let _arg_selectResponse: alloc::vec::Vec<u8> = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#iccOpenLogicalChannelResponse(&_arg_info, _arg_channelId, &_arg_selectResponse);
      Ok(())
    }
    transactions::r#iccTransmitApduBasicChannelResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_result: crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#iccTransmitApduBasicChannelResponse(&_arg_info, &_arg_result);
      Ok(())
    }
    transactions::r#iccTransmitApduLogicalChannelResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_result: crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#iccTransmitApduLogicalChannelResponse(&_arg_info, &_arg_result);
      Ok(())
    }
    transactions::r#reportStkServiceIsRunningResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#reportStkServiceIsRunningResponse(&_arg_info);
      Ok(())
    }
    transactions::r#requestIccSimAuthenticationResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_result: crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#requestIccSimAuthenticationResponse(&_arg_info, &_arg_result);
      Ok(())
    }
    transactions::r#sendEnvelopeResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_commandResponse: alloc::string::String = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#sendEnvelopeResponse(&_arg_info, &_arg_commandResponse);
      Ok(())
    }
    transactions::r#sendEnvelopeWithStatusResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_iccIo: crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#sendEnvelopeWithStatusResponse(&_arg_info, &_arg_iccIo);
      Ok(())
    }
    transactions::r#sendTerminalResponseToSimResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#sendTerminalResponseToSimResponse(&_arg_info);
      Ok(())
    }
    transactions::r#setAllowedCarriersResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setAllowedCarriersResponse(&_arg_info);
      Ok(())
    }
    transactions::r#setCarrierInfoForImsiEncryptionResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setCarrierInfoForImsiEncryptionResponse(&_arg_info);
      Ok(())
    }
    transactions::r#setCdmaSubscriptionSourceResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setCdmaSubscriptionSourceResponse(&_arg_info);
      Ok(())
    }
    transactions::r#setFacilityLockForAppResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_retry: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setFacilityLockForAppResponse(&_arg_info, _arg_retry);
      Ok(())
    }
    transactions::r#setSimCardPowerResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setSimCardPowerResponse(&_arg_info);
      Ok(())
    }
    transactions::r#setUiccSubscriptionResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setUiccSubscriptionResponse(&_arg_info);
      Ok(())
    }
    transactions::r#supplyIccPin2ForAppResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_remainingRetries: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#supplyIccPin2ForAppResponse(&_arg_info, _arg_remainingRetries);
      Ok(())
    }
    transactions::r#supplyIccPinForAppResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_remainingRetries: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#supplyIccPinForAppResponse(&_arg_info, _arg_remainingRetries);
      Ok(())
    }
    transactions::r#supplyIccPuk2ForAppResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_remainingRetries: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#supplyIccPuk2ForAppResponse(&_arg_info, _arg_remainingRetries);
      Ok(())
    }
    transactions::r#supplyIccPukForAppResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_remainingRetries: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#supplyIccPukForAppResponse(&_arg_info, _arg_remainingRetries);
      Ok(())
    }
    transactions::r#supplySimDepersonalizationResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_persoType: crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_PersoSubstate = _aidl_data.read()?;
      let _arg_remainingRetries: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#supplySimDepersonalizationResponse(&_arg_info, _arg_persoType, _arg_remainingRetries);
      Ok(())
    }
    transactions::r#updateSimPhonebookRecordsResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_updatedRecordIndex: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#updateSimPhonebookRecordsResponse(&_arg_info, _arg_updatedRecordIndex);
      Ok(())
    }
    transactions::r#iccCloseLogicalChannelWithSessionInfoResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#iccCloseLogicalChannelWithSessionInfoResponse(&_arg_info);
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
 pub use super::r#IRadioSimResponse as _7_android_8_hardware_5_radio_3_sim_17_IRadioSimResponse;
}
