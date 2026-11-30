/*
 * This file is auto-generated.  DO NOT MODIFY.
 * Using: /home/vlw/project/mainline/out/host/linux-x86/bin/aidl --lang=rust --structured --stability=vintf --version=3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.voice/3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio/3 -o /tmp/aidl_v3_android_hardware_radio_voice /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.voice/3/android/hardware/radio/voice/AudioQuality.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.voice/3/android/hardware/radio/voice/Call.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.voice/3/android/hardware/radio/voice/CallForwardInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.voice/3/android/hardware/radio/voice/CdmaCallWaiting.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.voice/3/android/hardware/radio/voice/CdmaDisplayInfoRecord.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.voice/3/android/hardware/radio/voice/CdmaInformationRecord.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.voice/3/android/hardware/radio/voice/CdmaLineControlInfoRecord.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.voice/3/android/hardware/radio/voice/CdmaNumberInfoRecord.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.voice/3/android/hardware/radio/voice/CdmaOtaProvisionStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.voice/3/android/hardware/radio/voice/CdmaRedirectingNumberInfoRecord.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.voice/3/android/hardware/radio/voice/CdmaSignalInfoRecord.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.voice/3/android/hardware/radio/voice/CdmaT53AudioControlInfoRecord.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.voice/3/android/hardware/radio/voice/CdmaT53ClirInfoRecord.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.voice/3/android/hardware/radio/voice/CfData.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.voice/3/android/hardware/radio/voice/ClipStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.voice/3/android/hardware/radio/voice/Dial.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.voice/3/android/hardware/radio/voice/EmergencyCallRouting.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.voice/3/android/hardware/radio/voice/EmergencyNumber.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.voice/3/android/hardware/radio/voice/EmergencyServiceCategory.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.voice/3/android/hardware/radio/voice/IRadioVoice.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.voice/3/android/hardware/radio/voice/IRadioVoiceIndication.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.voice/3/android/hardware/radio/voice/IRadioVoiceResponse.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.voice/3/android/hardware/radio/voice/LastCallFailCause.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.voice/3/android/hardware/radio/voice/LastCallFailCauseInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.voice/3/android/hardware/radio/voice/SrvccState.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.voice/3/android/hardware/radio/voice/SsInfoData.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.voice/3/android/hardware/radio/voice/StkCcUnsolSsResult.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.voice/3/android/hardware/radio/voice/TtyMode.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.voice/3/android/hardware/radio/voice/UssdModeType.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.voice/3/android/hardware/radio/voice/UusInfo.aidl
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
  IRadioVoiceResponse["android.hardware.radio.voice.IRadioVoiceResponse"] {
    native: BnRadioVoiceResponse(on_transact),
    proxy: BpRadioVoiceResponse {
      cached_version: core::sync::atomic::AtomicI32 = core::sync::atomic::AtomicI32::new(-1)
    },
    async: IRadioVoiceResponseAsync(try_into_local_async),
    stability: binder::binder_impl::Stability::Vintf,
  }
}
pub trait IRadioVoiceResponse: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.voice.IRadioVoiceResponse" }
  fn r#acceptCallResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#acknowledgeRequest<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#cancelPendingUssdResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#conferenceResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#dialResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#emergencyDialResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#exitEmergencyCallbackModeResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#explicitCallTransferResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#getCallForwardStatusResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_callForwardInfos: &'l2 [crate::mangled::_7_android_8_hardware_5_radio_5_voice_15_CallForwardInfo]) -> binder::Result<()>;
  fn r#getCallWaitingResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enable: bool, _arg_serviceClass: i32) -> binder::Result<()>;
  fn r#getClipResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_status: crate::mangled::_7_android_8_hardware_5_radio_5_voice_10_ClipStatus) -> binder::Result<()>;
  fn r#getClirResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_n: i32, _arg_m: i32) -> binder::Result<()>;
  fn r#getCurrentCallsResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_calls: &'l2 [crate::mangled::_7_android_8_hardware_5_radio_5_voice_4_Call]) -> binder::Result<()>;
  fn r#getLastCallFailCauseResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_failCauseinfo: &'l2 crate::mangled::_7_android_8_hardware_5_radio_5_voice_21_LastCallFailCauseInfo) -> binder::Result<()>;
  fn r#getMuteResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enable: bool) -> binder::Result<()>;
  fn r#getPreferredVoicePrivacyResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enable: bool) -> binder::Result<()>;
  fn r#getTtyModeResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_mode: crate::mangled::_7_android_8_hardware_5_radio_5_voice_7_TtyMode) -> binder::Result<()>;
  fn r#handleStkCallSetupRequestFromSimResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#hangupConnectionResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#hangupForegroundResumeBackgroundResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#hangupWaitingOrBackgroundResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#isVoNrEnabledResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enable: bool) -> binder::Result<()>;
  fn r#rejectCallResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#sendBurstDtmfResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#sendCdmaFeatureCodeResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#sendDtmfResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#sendUssdResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#separateConnectionResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#setCallForwardResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#setCallWaitingResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#setClirResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#setMuteResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#setPreferredVoicePrivacyResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#setTtyModeResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#setVoNrEnabledResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#startDtmfResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#stopDtmfResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#switchWaitingOrHoldingAndActiveResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> {
    Ok(VERSION)
  }
  fn try_as_async_server<'a>(&'a self) -> Option<&'a (dyn IRadioVoiceResponseAsyncServer + Send + Sync)> {
    None
  }
}
pub trait IRadioVoiceResponseAsync<P>: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.voice.IRadioVoiceResponse" }
  fn r#acceptCallResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#acknowledgeRequest<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#cancelPendingUssdResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#conferenceResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#dialResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#emergencyDialResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#exitEmergencyCallbackModeResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#explicitCallTransferResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getCallForwardStatusResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_callForwardInfos: &'a [crate::mangled::_7_android_8_hardware_5_radio_5_voice_15_CallForwardInfo]) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getCallWaitingResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enable: bool, _arg_serviceClass: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getClipResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_status: crate::mangled::_7_android_8_hardware_5_radio_5_voice_10_ClipStatus) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getClirResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_n: i32, _arg_m: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getCurrentCallsResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_calls: &'a [crate::mangled::_7_android_8_hardware_5_radio_5_voice_4_Call]) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getLastCallFailCauseResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_failCauseinfo: &'a crate::mangled::_7_android_8_hardware_5_radio_5_voice_21_LastCallFailCauseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getMuteResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enable: bool) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getPreferredVoicePrivacyResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enable: bool) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getTtyModeResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_mode: crate::mangled::_7_android_8_hardware_5_radio_5_voice_7_TtyMode) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#handleStkCallSetupRequestFromSimResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#hangupConnectionResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#hangupForegroundResumeBackgroundResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#hangupWaitingOrBackgroundResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#isVoNrEnabledResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enable: bool) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#rejectCallResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#sendBurstDtmfResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#sendCdmaFeatureCodeResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#sendDtmfResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#sendUssdResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#separateConnectionResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setCallForwardResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setCallWaitingResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setClirResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setMuteResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setPreferredVoicePrivacyResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setTtyModeResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setVoNrEnabledResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#startDtmfResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#stopDtmfResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#switchWaitingOrHoldingAndActiveResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::BoxFuture<'a, binder::Result<i32>> {
    Box::pin(async move { Ok(VERSION) })
  }
}
#[::async_trait::async_trait]
pub trait IRadioVoiceResponseAsyncServer: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.voice.IRadioVoiceResponse" }
  async fn r#acceptCallResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#acknowledgeRequest<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#cancelPendingUssdResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#conferenceResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#dialResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#emergencyDialResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#exitEmergencyCallbackModeResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#explicitCallTransferResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#getCallForwardStatusResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_callForwardInfos: &'l2 [crate::mangled::_7_android_8_hardware_5_radio_5_voice_15_CallForwardInfo]) -> binder::Result<()>;
  async fn r#getCallWaitingResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enable: bool, _arg_serviceClass: i32) -> binder::Result<()>;
  async fn r#getClipResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_status: crate::mangled::_7_android_8_hardware_5_radio_5_voice_10_ClipStatus) -> binder::Result<()>;
  async fn r#getClirResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_n: i32, _arg_m: i32) -> binder::Result<()>;
  async fn r#getCurrentCallsResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_calls: &'l2 [crate::mangled::_7_android_8_hardware_5_radio_5_voice_4_Call]) -> binder::Result<()>;
  async fn r#getLastCallFailCauseResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_failCauseinfo: &'l2 crate::mangled::_7_android_8_hardware_5_radio_5_voice_21_LastCallFailCauseInfo) -> binder::Result<()>;
  async fn r#getMuteResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enable: bool) -> binder::Result<()>;
  async fn r#getPreferredVoicePrivacyResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enable: bool) -> binder::Result<()>;
  async fn r#getTtyModeResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_mode: crate::mangled::_7_android_8_hardware_5_radio_5_voice_7_TtyMode) -> binder::Result<()>;
  async fn r#handleStkCallSetupRequestFromSimResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#hangupConnectionResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#hangupForegroundResumeBackgroundResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#hangupWaitingOrBackgroundResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#isVoNrEnabledResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enable: bool) -> binder::Result<()>;
  async fn r#rejectCallResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#sendBurstDtmfResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#sendCdmaFeatureCodeResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#sendDtmfResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#sendUssdResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#separateConnectionResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#setCallForwardResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#setCallWaitingResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#setClirResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#setMuteResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#setPreferredVoicePrivacyResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#setTtyModeResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#setVoNrEnabledResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#startDtmfResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#stopDtmfResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#switchWaitingOrHoldingAndActiveResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
}
impl BnRadioVoiceResponse {
  /// Create a new async binder service.
  pub fn new_async_binder<T, R>(inner: T, rt: R, features: binder::BinderFeatures) -> binder::Strong<dyn IRadioVoiceResponse>
  where
    T: IRadioVoiceResponseAsyncServer + binder::Interface + Send + Sync + 'static,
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
    impl<T, R> IRadioVoiceResponse for Wrapper<T, R>
    where
      T: IRadioVoiceResponseAsyncServer + Send + Sync + 'static,
      R: binder::binder_impl::BinderAsyncRuntime + Send + Sync + 'static,
    {
      fn r#acceptCallResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#acceptCallResponse(_arg_info))
      }
      fn r#acknowledgeRequest<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#acknowledgeRequest(_arg_serial))
      }
      fn r#cancelPendingUssdResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#cancelPendingUssdResponse(_arg_info))
      }
      fn r#conferenceResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#conferenceResponse(_arg_info))
      }
      fn r#dialResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#dialResponse(_arg_info))
      }
      fn r#emergencyDialResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#emergencyDialResponse(_arg_info))
      }
      fn r#exitEmergencyCallbackModeResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#exitEmergencyCallbackModeResponse(_arg_info))
      }
      fn r#explicitCallTransferResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#explicitCallTransferResponse(_arg_info))
      }
      fn r#getCallForwardStatusResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_callForwardInfos: &'l2 [crate::mangled::_7_android_8_hardware_5_radio_5_voice_15_CallForwardInfo]) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getCallForwardStatusResponse(_arg_info, _arg_callForwardInfos))
      }
      fn r#getCallWaitingResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enable: bool, _arg_serviceClass: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getCallWaitingResponse(_arg_info, _arg_enable, _arg_serviceClass))
      }
      fn r#getClipResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_status: crate::mangled::_7_android_8_hardware_5_radio_5_voice_10_ClipStatus) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getClipResponse(_arg_info, _arg_status))
      }
      fn r#getClirResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_n: i32, _arg_m: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getClirResponse(_arg_info, _arg_n, _arg_m))
      }
      fn r#getCurrentCallsResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_calls: &'l2 [crate::mangled::_7_android_8_hardware_5_radio_5_voice_4_Call]) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getCurrentCallsResponse(_arg_info, _arg_calls))
      }
      fn r#getLastCallFailCauseResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_failCauseinfo: &'l2 crate::mangled::_7_android_8_hardware_5_radio_5_voice_21_LastCallFailCauseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getLastCallFailCauseResponse(_arg_info, _arg_failCauseinfo))
      }
      fn r#getMuteResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enable: bool) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getMuteResponse(_arg_info, _arg_enable))
      }
      fn r#getPreferredVoicePrivacyResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enable: bool) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getPreferredVoicePrivacyResponse(_arg_info, _arg_enable))
      }
      fn r#getTtyModeResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_mode: crate::mangled::_7_android_8_hardware_5_radio_5_voice_7_TtyMode) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getTtyModeResponse(_arg_info, _arg_mode))
      }
      fn r#handleStkCallSetupRequestFromSimResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#handleStkCallSetupRequestFromSimResponse(_arg_info))
      }
      fn r#hangupConnectionResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#hangupConnectionResponse(_arg_info))
      }
      fn r#hangupForegroundResumeBackgroundResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#hangupForegroundResumeBackgroundResponse(_arg_info))
      }
      fn r#hangupWaitingOrBackgroundResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#hangupWaitingOrBackgroundResponse(_arg_info))
      }
      fn r#isVoNrEnabledResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enable: bool) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#isVoNrEnabledResponse(_arg_info, _arg_enable))
      }
      fn r#rejectCallResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#rejectCallResponse(_arg_info))
      }
      fn r#sendBurstDtmfResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#sendBurstDtmfResponse(_arg_info))
      }
      fn r#sendCdmaFeatureCodeResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#sendCdmaFeatureCodeResponse(_arg_info))
      }
      fn r#sendDtmfResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#sendDtmfResponse(_arg_info))
      }
      fn r#sendUssdResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#sendUssdResponse(_arg_info))
      }
      fn r#separateConnectionResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#separateConnectionResponse(_arg_info))
      }
      fn r#setCallForwardResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setCallForwardResponse(_arg_info))
      }
      fn r#setCallWaitingResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setCallWaitingResponse(_arg_info))
      }
      fn r#setClirResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setClirResponse(_arg_info))
      }
      fn r#setMuteResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setMuteResponse(_arg_info))
      }
      fn r#setPreferredVoicePrivacyResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setPreferredVoicePrivacyResponse(_arg_info))
      }
      fn r#setTtyModeResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setTtyModeResponse(_arg_info))
      }
      fn r#setVoNrEnabledResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setVoNrEnabledResponse(_arg_info))
      }
      fn r#startDtmfResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#startDtmfResponse(_arg_info))
      }
      fn r#stopDtmfResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#stopDtmfResponse(_arg_info))
      }
      fn r#switchWaitingOrHoldingAndActiveResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#switchWaitingOrHoldingAndActiveResponse(_arg_info))
      }
      fn try_as_async_server(&self) -> Option<&(dyn IRadioVoiceResponseAsyncServer + Send + Sync)> {
        Some(&self._inner)
      }
    }
    let wrapped = Wrapper { _inner: inner, _rt: rt };
    Self::new_binder(wrapped, features)
  }
  pub fn try_into_local_async<P: binder::BinderAsyncPool + 'static>(_native: binder::binder_impl::Binder<Self>) -> Option<binder::Strong<dyn IRadioVoiceResponseAsync<P>>> {
    struct Wrapper {
      _native: binder::binder_impl::Binder<BnRadioVoiceResponse>
    }
    impl binder::Interface for Wrapper {}
    impl<P: binder::BinderAsyncPool> IRadioVoiceResponseAsync<P> for Wrapper {
      fn r#acceptCallResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#acceptCallResponse(_arg_info))
      }
      fn r#acknowledgeRequest<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#acknowledgeRequest(_arg_serial))
      }
      fn r#cancelPendingUssdResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#cancelPendingUssdResponse(_arg_info))
      }
      fn r#conferenceResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#conferenceResponse(_arg_info))
      }
      fn r#dialResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#dialResponse(_arg_info))
      }
      fn r#emergencyDialResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#emergencyDialResponse(_arg_info))
      }
      fn r#exitEmergencyCallbackModeResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#exitEmergencyCallbackModeResponse(_arg_info))
      }
      fn r#explicitCallTransferResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#explicitCallTransferResponse(_arg_info))
      }
      fn r#getCallForwardStatusResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_callForwardInfos: &'a [crate::mangled::_7_android_8_hardware_5_radio_5_voice_15_CallForwardInfo]) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getCallForwardStatusResponse(_arg_info, _arg_callForwardInfos))
      }
      fn r#getCallWaitingResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enable: bool, _arg_serviceClass: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getCallWaitingResponse(_arg_info, _arg_enable, _arg_serviceClass))
      }
      fn r#getClipResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_status: crate::mangled::_7_android_8_hardware_5_radio_5_voice_10_ClipStatus) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getClipResponse(_arg_info, _arg_status))
      }
      fn r#getClirResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_n: i32, _arg_m: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getClirResponse(_arg_info, _arg_n, _arg_m))
      }
      fn r#getCurrentCallsResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_calls: &'a [crate::mangled::_7_android_8_hardware_5_radio_5_voice_4_Call]) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getCurrentCallsResponse(_arg_info, _arg_calls))
      }
      fn r#getLastCallFailCauseResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_failCauseinfo: &'a crate::mangled::_7_android_8_hardware_5_radio_5_voice_21_LastCallFailCauseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getLastCallFailCauseResponse(_arg_info, _arg_failCauseinfo))
      }
      fn r#getMuteResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enable: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getMuteResponse(_arg_info, _arg_enable))
      }
      fn r#getPreferredVoicePrivacyResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enable: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getPreferredVoicePrivacyResponse(_arg_info, _arg_enable))
      }
      fn r#getTtyModeResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_mode: crate::mangled::_7_android_8_hardware_5_radio_5_voice_7_TtyMode) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getTtyModeResponse(_arg_info, _arg_mode))
      }
      fn r#handleStkCallSetupRequestFromSimResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#handleStkCallSetupRequestFromSimResponse(_arg_info))
      }
      fn r#hangupConnectionResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#hangupConnectionResponse(_arg_info))
      }
      fn r#hangupForegroundResumeBackgroundResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#hangupForegroundResumeBackgroundResponse(_arg_info))
      }
      fn r#hangupWaitingOrBackgroundResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#hangupWaitingOrBackgroundResponse(_arg_info))
      }
      fn r#isVoNrEnabledResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enable: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#isVoNrEnabledResponse(_arg_info, _arg_enable))
      }
      fn r#rejectCallResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#rejectCallResponse(_arg_info))
      }
      fn r#sendBurstDtmfResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#sendBurstDtmfResponse(_arg_info))
      }
      fn r#sendCdmaFeatureCodeResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#sendCdmaFeatureCodeResponse(_arg_info))
      }
      fn r#sendDtmfResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#sendDtmfResponse(_arg_info))
      }
      fn r#sendUssdResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#sendUssdResponse(_arg_info))
      }
      fn r#separateConnectionResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#separateConnectionResponse(_arg_info))
      }
      fn r#setCallForwardResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setCallForwardResponse(_arg_info))
      }
      fn r#setCallWaitingResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setCallWaitingResponse(_arg_info))
      }
      fn r#setClirResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setClirResponse(_arg_info))
      }
      fn r#setMuteResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setMuteResponse(_arg_info))
      }
      fn r#setPreferredVoicePrivacyResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setPreferredVoicePrivacyResponse(_arg_info))
      }
      fn r#setTtyModeResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setTtyModeResponse(_arg_info))
      }
      fn r#setVoNrEnabledResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setVoNrEnabledResponse(_arg_info))
      }
      fn r#startDtmfResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#startDtmfResponse(_arg_info))
      }
      fn r#stopDtmfResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#stopDtmfResponse(_arg_info))
      }
      fn r#switchWaitingOrHoldingAndActiveResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#switchWaitingOrHoldingAndActiveResponse(_arg_info))
      }
    }
    if _native.try_as_async_server().is_some() {
      Some(binder::Strong::new(Box::new(Wrapper { _native }) as Box<dyn IRadioVoiceResponseAsync<P>>))
    } else {
      None
    }
  }
}
pub mod transactions {
  pub const r#acceptCallResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 0;
  pub const r#acknowledgeRequest: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 1;
  pub const r#cancelPendingUssdResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 2;
  pub const r#conferenceResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 3;
  pub const r#dialResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 4;
  pub const r#emergencyDialResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 5;
  pub const r#exitEmergencyCallbackModeResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 6;
  pub const r#explicitCallTransferResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 7;
  pub const r#getCallForwardStatusResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 8;
  pub const r#getCallWaitingResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 9;
  pub const r#getClipResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 10;
  pub const r#getClirResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 11;
  pub const r#getCurrentCallsResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 12;
  pub const r#getLastCallFailCauseResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 13;
  pub const r#getMuteResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 14;
  pub const r#getPreferredVoicePrivacyResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 15;
  pub const r#getTtyModeResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 16;
  pub const r#handleStkCallSetupRequestFromSimResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 17;
  pub const r#hangupConnectionResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 18;
  pub const r#hangupForegroundResumeBackgroundResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 19;
  pub const r#hangupWaitingOrBackgroundResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 20;
  pub const r#isVoNrEnabledResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 21;
  pub const r#rejectCallResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 22;
  pub const r#sendBurstDtmfResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 23;
  pub const r#sendCdmaFeatureCodeResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 24;
  pub const r#sendDtmfResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 25;
  pub const r#sendUssdResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 26;
  pub const r#separateConnectionResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 27;
  pub const r#setCallForwardResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 28;
  pub const r#setCallWaitingResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 29;
  pub const r#setClirResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 30;
  pub const r#setMuteResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 31;
  pub const r#setPreferredVoicePrivacyResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 32;
  pub const r#setTtyModeResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 33;
  pub const r#setVoNrEnabledResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 34;
  pub const r#startDtmfResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 35;
  pub const r#stopDtmfResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 36;
  pub const r#switchWaitingOrHoldingAndActiveResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 37;
  pub const r#getInterfaceVersion: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 16777214;
}
pub const VERSION: i32 = 3;
impl BpRadioVoiceResponse {
  fn build_parcel_acceptCallResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_acceptCallResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_acknowledgeRequest(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_acknowledgeRequest(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_cancelPendingUssdResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_cancelPendingUssdResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_conferenceResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_conferenceResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_dialResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_dialResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_emergencyDialResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_emergencyDialResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_exitEmergencyCallbackModeResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_exitEmergencyCallbackModeResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_explicitCallTransferResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_explicitCallTransferResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getCallForwardStatusResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_callForwardInfos: &[crate::mangled::_7_android_8_hardware_5_radio_5_voice_15_CallForwardInfo]) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(_arg_callForwardInfos)?;
    Ok(aidl_data)
  }
  fn read_response_getCallForwardStatusResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_callForwardInfos: &[crate::mangled::_7_android_8_hardware_5_radio_5_voice_15_CallForwardInfo], _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getCallWaitingResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enable: bool, _arg_serviceClass: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(&_arg_enable)?;
    aidl_data.write(&_arg_serviceClass)?;
    Ok(aidl_data)
  }
  fn read_response_getCallWaitingResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enable: bool, _arg_serviceClass: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getClipResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_status: crate::mangled::_7_android_8_hardware_5_radio_5_voice_10_ClipStatus) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(&_arg_status)?;
    Ok(aidl_data)
  }
  fn read_response_getClipResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_status: crate::mangled::_7_android_8_hardware_5_radio_5_voice_10_ClipStatus, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getClirResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_n: i32, _arg_m: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(&_arg_n)?;
    aidl_data.write(&_arg_m)?;
    Ok(aidl_data)
  }
  fn read_response_getClirResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_n: i32, _arg_m: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getCurrentCallsResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_calls: &[crate::mangled::_7_android_8_hardware_5_radio_5_voice_4_Call]) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(_arg_calls)?;
    Ok(aidl_data)
  }
  fn read_response_getCurrentCallsResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_calls: &[crate::mangled::_7_android_8_hardware_5_radio_5_voice_4_Call], _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getLastCallFailCauseResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_failCauseinfo: &crate::mangled::_7_android_8_hardware_5_radio_5_voice_21_LastCallFailCauseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(_arg_failCauseinfo)?;
    Ok(aidl_data)
  }
  fn read_response_getLastCallFailCauseResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_failCauseinfo: &crate::mangled::_7_android_8_hardware_5_radio_5_voice_21_LastCallFailCauseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getMuteResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enable: bool) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(&_arg_enable)?;
    Ok(aidl_data)
  }
  fn read_response_getMuteResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enable: bool, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getPreferredVoicePrivacyResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enable: bool) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(&_arg_enable)?;
    Ok(aidl_data)
  }
  fn read_response_getPreferredVoicePrivacyResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enable: bool, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getTtyModeResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_mode: crate::mangled::_7_android_8_hardware_5_radio_5_voice_7_TtyMode) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(&_arg_mode)?;
    Ok(aidl_data)
  }
  fn read_response_getTtyModeResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_mode: crate::mangled::_7_android_8_hardware_5_radio_5_voice_7_TtyMode, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_handleStkCallSetupRequestFromSimResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_handleStkCallSetupRequestFromSimResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_hangupConnectionResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_hangupConnectionResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_hangupForegroundResumeBackgroundResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_hangupForegroundResumeBackgroundResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_hangupWaitingOrBackgroundResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_hangupWaitingOrBackgroundResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_isVoNrEnabledResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enable: bool) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(&_arg_enable)?;
    Ok(aidl_data)
  }
  fn read_response_isVoNrEnabledResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enable: bool, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_rejectCallResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_rejectCallResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_sendBurstDtmfResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_sendBurstDtmfResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_sendCdmaFeatureCodeResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_sendCdmaFeatureCodeResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_sendDtmfResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_sendDtmfResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_sendUssdResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_sendUssdResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_separateConnectionResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_separateConnectionResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setCallForwardResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_setCallForwardResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setCallWaitingResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_setCallWaitingResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setClirResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_setClirResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setMuteResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_setMuteResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setPreferredVoicePrivacyResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_setPreferredVoicePrivacyResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setTtyModeResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_setTtyModeResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setVoNrEnabledResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_setVoNrEnabledResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_startDtmfResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_startDtmfResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_stopDtmfResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_stopDtmfResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_switchWaitingOrHoldingAndActiveResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_switchWaitingOrHoldingAndActiveResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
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
impl IRadioVoiceResponse for BpRadioVoiceResponse {
  fn r#acceptCallResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_acceptCallResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#acceptCallResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_acceptCallResponse(_arg_info, _aidl_reply)
  }
  fn r#acknowledgeRequest<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_acknowledgeRequest(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#acknowledgeRequest, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_acknowledgeRequest(_arg_serial, _aidl_reply)
  }
  fn r#cancelPendingUssdResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_cancelPendingUssdResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#cancelPendingUssdResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_cancelPendingUssdResponse(_arg_info, _aidl_reply)
  }
  fn r#conferenceResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_conferenceResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#conferenceResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_conferenceResponse(_arg_info, _aidl_reply)
  }
  fn r#dialResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_dialResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#dialResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_dialResponse(_arg_info, _aidl_reply)
  }
  fn r#emergencyDialResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_emergencyDialResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#emergencyDialResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_emergencyDialResponse(_arg_info, _aidl_reply)
  }
  fn r#exitEmergencyCallbackModeResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_exitEmergencyCallbackModeResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#exitEmergencyCallbackModeResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_exitEmergencyCallbackModeResponse(_arg_info, _aidl_reply)
  }
  fn r#explicitCallTransferResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_explicitCallTransferResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#explicitCallTransferResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_explicitCallTransferResponse(_arg_info, _aidl_reply)
  }
  fn r#getCallForwardStatusResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_callForwardInfos: &'l2 [crate::mangled::_7_android_8_hardware_5_radio_5_voice_15_CallForwardInfo]) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getCallForwardStatusResponse(_arg_info, _arg_callForwardInfos)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getCallForwardStatusResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getCallForwardStatusResponse(_arg_info, _arg_callForwardInfos, _aidl_reply)
  }
  fn r#getCallWaitingResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enable: bool, _arg_serviceClass: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getCallWaitingResponse(_arg_info, _arg_enable, _arg_serviceClass)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getCallWaitingResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getCallWaitingResponse(_arg_info, _arg_enable, _arg_serviceClass, _aidl_reply)
  }
  fn r#getClipResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_status: crate::mangled::_7_android_8_hardware_5_radio_5_voice_10_ClipStatus) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getClipResponse(_arg_info, _arg_status)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getClipResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getClipResponse(_arg_info, _arg_status, _aidl_reply)
  }
  fn r#getClirResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_n: i32, _arg_m: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getClirResponse(_arg_info, _arg_n, _arg_m)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getClirResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getClirResponse(_arg_info, _arg_n, _arg_m, _aidl_reply)
  }
  fn r#getCurrentCallsResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_calls: &'l2 [crate::mangled::_7_android_8_hardware_5_radio_5_voice_4_Call]) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getCurrentCallsResponse(_arg_info, _arg_calls)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getCurrentCallsResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getCurrentCallsResponse(_arg_info, _arg_calls, _aidl_reply)
  }
  fn r#getLastCallFailCauseResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_failCauseinfo: &'l2 crate::mangled::_7_android_8_hardware_5_radio_5_voice_21_LastCallFailCauseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getLastCallFailCauseResponse(_arg_info, _arg_failCauseinfo)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getLastCallFailCauseResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getLastCallFailCauseResponse(_arg_info, _arg_failCauseinfo, _aidl_reply)
  }
  fn r#getMuteResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enable: bool) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getMuteResponse(_arg_info, _arg_enable)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getMuteResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getMuteResponse(_arg_info, _arg_enable, _aidl_reply)
  }
  fn r#getPreferredVoicePrivacyResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enable: bool) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getPreferredVoicePrivacyResponse(_arg_info, _arg_enable)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getPreferredVoicePrivacyResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getPreferredVoicePrivacyResponse(_arg_info, _arg_enable, _aidl_reply)
  }
  fn r#getTtyModeResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_mode: crate::mangled::_7_android_8_hardware_5_radio_5_voice_7_TtyMode) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getTtyModeResponse(_arg_info, _arg_mode)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getTtyModeResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getTtyModeResponse(_arg_info, _arg_mode, _aidl_reply)
  }
  fn r#handleStkCallSetupRequestFromSimResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_handleStkCallSetupRequestFromSimResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#handleStkCallSetupRequestFromSimResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_handleStkCallSetupRequestFromSimResponse(_arg_info, _aidl_reply)
  }
  fn r#hangupConnectionResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_hangupConnectionResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#hangupConnectionResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_hangupConnectionResponse(_arg_info, _aidl_reply)
  }
  fn r#hangupForegroundResumeBackgroundResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_hangupForegroundResumeBackgroundResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#hangupForegroundResumeBackgroundResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_hangupForegroundResumeBackgroundResponse(_arg_info, _aidl_reply)
  }
  fn r#hangupWaitingOrBackgroundResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_hangupWaitingOrBackgroundResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#hangupWaitingOrBackgroundResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_hangupWaitingOrBackgroundResponse(_arg_info, _aidl_reply)
  }
  fn r#isVoNrEnabledResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enable: bool) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_isVoNrEnabledResponse(_arg_info, _arg_enable)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#isVoNrEnabledResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_isVoNrEnabledResponse(_arg_info, _arg_enable, _aidl_reply)
  }
  fn r#rejectCallResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_rejectCallResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#rejectCallResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_rejectCallResponse(_arg_info, _aidl_reply)
  }
  fn r#sendBurstDtmfResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_sendBurstDtmfResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#sendBurstDtmfResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_sendBurstDtmfResponse(_arg_info, _aidl_reply)
  }
  fn r#sendCdmaFeatureCodeResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_sendCdmaFeatureCodeResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#sendCdmaFeatureCodeResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_sendCdmaFeatureCodeResponse(_arg_info, _aidl_reply)
  }
  fn r#sendDtmfResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_sendDtmfResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#sendDtmfResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_sendDtmfResponse(_arg_info, _aidl_reply)
  }
  fn r#sendUssdResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_sendUssdResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#sendUssdResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_sendUssdResponse(_arg_info, _aidl_reply)
  }
  fn r#separateConnectionResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_separateConnectionResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#separateConnectionResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_separateConnectionResponse(_arg_info, _aidl_reply)
  }
  fn r#setCallForwardResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setCallForwardResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setCallForwardResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setCallForwardResponse(_arg_info, _aidl_reply)
  }
  fn r#setCallWaitingResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setCallWaitingResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setCallWaitingResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setCallWaitingResponse(_arg_info, _aidl_reply)
  }
  fn r#setClirResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setClirResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setClirResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setClirResponse(_arg_info, _aidl_reply)
  }
  fn r#setMuteResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setMuteResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setMuteResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setMuteResponse(_arg_info, _aidl_reply)
  }
  fn r#setPreferredVoicePrivacyResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setPreferredVoicePrivacyResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setPreferredVoicePrivacyResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setPreferredVoicePrivacyResponse(_arg_info, _aidl_reply)
  }
  fn r#setTtyModeResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setTtyModeResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setTtyModeResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setTtyModeResponse(_arg_info, _aidl_reply)
  }
  fn r#setVoNrEnabledResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setVoNrEnabledResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setVoNrEnabledResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setVoNrEnabledResponse(_arg_info, _aidl_reply)
  }
  fn r#startDtmfResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_startDtmfResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#startDtmfResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_startDtmfResponse(_arg_info, _aidl_reply)
  }
  fn r#stopDtmfResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_stopDtmfResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#stopDtmfResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_stopDtmfResponse(_arg_info, _aidl_reply)
  }
  fn r#switchWaitingOrHoldingAndActiveResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_switchWaitingOrHoldingAndActiveResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#switchWaitingOrHoldingAndActiveResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_switchWaitingOrHoldingAndActiveResponse(_arg_info, _aidl_reply)
  }
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> {
    let _aidl_version = self.cached_version.load(core::sync::atomic::Ordering::Relaxed);
    if _aidl_version != -1 { return Ok(_aidl_version); }
    let _aidl_data = self.build_parcel_getInterfaceVersion()?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getInterfaceVersion, _aidl_data, FLAG_PRIVATE_LOCAL);
    self.read_response_getInterfaceVersion(_aidl_reply)
  }
}
impl<P: binder::BinderAsyncPool> IRadioVoiceResponseAsync<P> for BpRadioVoiceResponse {
  fn r#acceptCallResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_acceptCallResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#acceptCallResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_acceptCallResponse(_arg_info, _aidl_reply)
      }
    )
  }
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
  fn r#cancelPendingUssdResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_cancelPendingUssdResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#cancelPendingUssdResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_cancelPendingUssdResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#conferenceResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_conferenceResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#conferenceResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_conferenceResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#dialResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_dialResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#dialResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_dialResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#emergencyDialResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_emergencyDialResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#emergencyDialResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_emergencyDialResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#exitEmergencyCallbackModeResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_exitEmergencyCallbackModeResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#exitEmergencyCallbackModeResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_exitEmergencyCallbackModeResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#explicitCallTransferResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_explicitCallTransferResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#explicitCallTransferResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_explicitCallTransferResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#getCallForwardStatusResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_callForwardInfos: &'a [crate::mangled::_7_android_8_hardware_5_radio_5_voice_15_CallForwardInfo]) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getCallForwardStatusResponse(_arg_info, _arg_callForwardInfos) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getCallForwardStatusResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getCallForwardStatusResponse(_arg_info, _arg_callForwardInfos, _aidl_reply)
      }
    )
  }
  fn r#getCallWaitingResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enable: bool, _arg_serviceClass: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getCallWaitingResponse(_arg_info, _arg_enable, _arg_serviceClass) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getCallWaitingResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getCallWaitingResponse(_arg_info, _arg_enable, _arg_serviceClass, _aidl_reply)
      }
    )
  }
  fn r#getClipResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_status: crate::mangled::_7_android_8_hardware_5_radio_5_voice_10_ClipStatus) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getClipResponse(_arg_info, _arg_status) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getClipResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getClipResponse(_arg_info, _arg_status, _aidl_reply)
      }
    )
  }
  fn r#getClirResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_n: i32, _arg_m: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getClirResponse(_arg_info, _arg_n, _arg_m) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getClirResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getClirResponse(_arg_info, _arg_n, _arg_m, _aidl_reply)
      }
    )
  }
  fn r#getCurrentCallsResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_calls: &'a [crate::mangled::_7_android_8_hardware_5_radio_5_voice_4_Call]) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getCurrentCallsResponse(_arg_info, _arg_calls) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getCurrentCallsResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getCurrentCallsResponse(_arg_info, _arg_calls, _aidl_reply)
      }
    )
  }
  fn r#getLastCallFailCauseResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_failCauseinfo: &'a crate::mangled::_7_android_8_hardware_5_radio_5_voice_21_LastCallFailCauseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getLastCallFailCauseResponse(_arg_info, _arg_failCauseinfo) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getLastCallFailCauseResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getLastCallFailCauseResponse(_arg_info, _arg_failCauseinfo, _aidl_reply)
      }
    )
  }
  fn r#getMuteResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enable: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getMuteResponse(_arg_info, _arg_enable) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getMuteResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getMuteResponse(_arg_info, _arg_enable, _aidl_reply)
      }
    )
  }
  fn r#getPreferredVoicePrivacyResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enable: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getPreferredVoicePrivacyResponse(_arg_info, _arg_enable) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getPreferredVoicePrivacyResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getPreferredVoicePrivacyResponse(_arg_info, _arg_enable, _aidl_reply)
      }
    )
  }
  fn r#getTtyModeResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_mode: crate::mangled::_7_android_8_hardware_5_radio_5_voice_7_TtyMode) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getTtyModeResponse(_arg_info, _arg_mode) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getTtyModeResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getTtyModeResponse(_arg_info, _arg_mode, _aidl_reply)
      }
    )
  }
  fn r#handleStkCallSetupRequestFromSimResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_handleStkCallSetupRequestFromSimResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#handleStkCallSetupRequestFromSimResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_handleStkCallSetupRequestFromSimResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#hangupConnectionResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_hangupConnectionResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#hangupConnectionResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_hangupConnectionResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#hangupForegroundResumeBackgroundResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_hangupForegroundResumeBackgroundResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#hangupForegroundResumeBackgroundResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_hangupForegroundResumeBackgroundResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#hangupWaitingOrBackgroundResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_hangupWaitingOrBackgroundResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#hangupWaitingOrBackgroundResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_hangupWaitingOrBackgroundResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#isVoNrEnabledResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enable: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_isVoNrEnabledResponse(_arg_info, _arg_enable) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#isVoNrEnabledResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_isVoNrEnabledResponse(_arg_info, _arg_enable, _aidl_reply)
      }
    )
  }
  fn r#rejectCallResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_rejectCallResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#rejectCallResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_rejectCallResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#sendBurstDtmfResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_sendBurstDtmfResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#sendBurstDtmfResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_sendBurstDtmfResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#sendCdmaFeatureCodeResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_sendCdmaFeatureCodeResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#sendCdmaFeatureCodeResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_sendCdmaFeatureCodeResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#sendDtmfResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_sendDtmfResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#sendDtmfResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_sendDtmfResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#sendUssdResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_sendUssdResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#sendUssdResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_sendUssdResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#separateConnectionResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_separateConnectionResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#separateConnectionResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_separateConnectionResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#setCallForwardResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setCallForwardResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setCallForwardResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setCallForwardResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#setCallWaitingResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setCallWaitingResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setCallWaitingResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setCallWaitingResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#setClirResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setClirResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setClirResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setClirResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#setMuteResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setMuteResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setMuteResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setMuteResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#setPreferredVoicePrivacyResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setPreferredVoicePrivacyResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setPreferredVoicePrivacyResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setPreferredVoicePrivacyResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#setTtyModeResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setTtyModeResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setTtyModeResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setTtyModeResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#setVoNrEnabledResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setVoNrEnabledResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setVoNrEnabledResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setVoNrEnabledResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#startDtmfResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_startDtmfResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#startDtmfResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_startDtmfResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#stopDtmfResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_stopDtmfResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#stopDtmfResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_stopDtmfResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#switchWaitingOrHoldingAndActiveResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_switchWaitingOrHoldingAndActiveResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#switchWaitingOrHoldingAndActiveResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_switchWaitingOrHoldingAndActiveResponse(_arg_info, _aidl_reply)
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
impl IRadioVoiceResponse for binder::binder_impl::Binder<BnRadioVoiceResponse> {
  fn r#acceptCallResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#acceptCallResponse(_arg_info) }
  fn r#acknowledgeRequest<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#acknowledgeRequest(_arg_serial) }
  fn r#cancelPendingUssdResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#cancelPendingUssdResponse(_arg_info) }
  fn r#conferenceResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#conferenceResponse(_arg_info) }
  fn r#dialResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#dialResponse(_arg_info) }
  fn r#emergencyDialResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#emergencyDialResponse(_arg_info) }
  fn r#exitEmergencyCallbackModeResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#exitEmergencyCallbackModeResponse(_arg_info) }
  fn r#explicitCallTransferResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#explicitCallTransferResponse(_arg_info) }
  fn r#getCallForwardStatusResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_callForwardInfos: &'l2 [crate::mangled::_7_android_8_hardware_5_radio_5_voice_15_CallForwardInfo]) -> binder::Result<()> { self.0.r#getCallForwardStatusResponse(_arg_info, _arg_callForwardInfos) }
  fn r#getCallWaitingResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enable: bool, _arg_serviceClass: i32) -> binder::Result<()> { self.0.r#getCallWaitingResponse(_arg_info, _arg_enable, _arg_serviceClass) }
  fn r#getClipResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_status: crate::mangled::_7_android_8_hardware_5_radio_5_voice_10_ClipStatus) -> binder::Result<()> { self.0.r#getClipResponse(_arg_info, _arg_status) }
  fn r#getClirResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_n: i32, _arg_m: i32) -> binder::Result<()> { self.0.r#getClirResponse(_arg_info, _arg_n, _arg_m) }
  fn r#getCurrentCallsResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_calls: &'l2 [crate::mangled::_7_android_8_hardware_5_radio_5_voice_4_Call]) -> binder::Result<()> { self.0.r#getCurrentCallsResponse(_arg_info, _arg_calls) }
  fn r#getLastCallFailCauseResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_failCauseinfo: &'l2 crate::mangled::_7_android_8_hardware_5_radio_5_voice_21_LastCallFailCauseInfo) -> binder::Result<()> { self.0.r#getLastCallFailCauseResponse(_arg_info, _arg_failCauseinfo) }
  fn r#getMuteResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enable: bool) -> binder::Result<()> { self.0.r#getMuteResponse(_arg_info, _arg_enable) }
  fn r#getPreferredVoicePrivacyResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enable: bool) -> binder::Result<()> { self.0.r#getPreferredVoicePrivacyResponse(_arg_info, _arg_enable) }
  fn r#getTtyModeResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_mode: crate::mangled::_7_android_8_hardware_5_radio_5_voice_7_TtyMode) -> binder::Result<()> { self.0.r#getTtyModeResponse(_arg_info, _arg_mode) }
  fn r#handleStkCallSetupRequestFromSimResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#handleStkCallSetupRequestFromSimResponse(_arg_info) }
  fn r#hangupConnectionResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#hangupConnectionResponse(_arg_info) }
  fn r#hangupForegroundResumeBackgroundResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#hangupForegroundResumeBackgroundResponse(_arg_info) }
  fn r#hangupWaitingOrBackgroundResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#hangupWaitingOrBackgroundResponse(_arg_info) }
  fn r#isVoNrEnabledResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enable: bool) -> binder::Result<()> { self.0.r#isVoNrEnabledResponse(_arg_info, _arg_enable) }
  fn r#rejectCallResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#rejectCallResponse(_arg_info) }
  fn r#sendBurstDtmfResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#sendBurstDtmfResponse(_arg_info) }
  fn r#sendCdmaFeatureCodeResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#sendCdmaFeatureCodeResponse(_arg_info) }
  fn r#sendDtmfResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#sendDtmfResponse(_arg_info) }
  fn r#sendUssdResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#sendUssdResponse(_arg_info) }
  fn r#separateConnectionResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#separateConnectionResponse(_arg_info) }
  fn r#setCallForwardResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#setCallForwardResponse(_arg_info) }
  fn r#setCallWaitingResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#setCallWaitingResponse(_arg_info) }
  fn r#setClirResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#setClirResponse(_arg_info) }
  fn r#setMuteResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#setMuteResponse(_arg_info) }
  fn r#setPreferredVoicePrivacyResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#setPreferredVoicePrivacyResponse(_arg_info) }
  fn r#setTtyModeResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#setTtyModeResponse(_arg_info) }
  fn r#setVoNrEnabledResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#setVoNrEnabledResponse(_arg_info) }
  fn r#startDtmfResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#startDtmfResponse(_arg_info) }
  fn r#stopDtmfResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#stopDtmfResponse(_arg_info) }
  fn r#switchWaitingOrHoldingAndActiveResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#switchWaitingOrHoldingAndActiveResponse(_arg_info) }
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> { self.0.r#getInterfaceVersion() }
}
fn on_transact(_aidl_service: &dyn IRadioVoiceResponse, _aidl_code: binder::binder_impl::TransactionCode, _aidl_data: &binder::binder_impl::BorrowedParcel<'_>, _aidl_reply: &mut binder::binder_impl::BorrowedParcel<'_>) -> core::result::Result<(), binder::StatusCode> {
  match _aidl_code {
    transactions::r#acceptCallResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#acceptCallResponse(&_arg_info);
      Ok(())
    }
    transactions::r#acknowledgeRequest => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#acknowledgeRequest(_arg_serial);
      Ok(())
    }
    transactions::r#cancelPendingUssdResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#cancelPendingUssdResponse(&_arg_info);
      Ok(())
    }
    transactions::r#conferenceResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#conferenceResponse(&_arg_info);
      Ok(())
    }
    transactions::r#dialResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#dialResponse(&_arg_info);
      Ok(())
    }
    transactions::r#emergencyDialResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#emergencyDialResponse(&_arg_info);
      Ok(())
    }
    transactions::r#exitEmergencyCallbackModeResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#exitEmergencyCallbackModeResponse(&_arg_info);
      Ok(())
    }
    transactions::r#explicitCallTransferResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#explicitCallTransferResponse(&_arg_info);
      Ok(())
    }
    transactions::r#getCallForwardStatusResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_callForwardInfos: alloc::vec::Vec<crate::mangled::_7_android_8_hardware_5_radio_5_voice_15_CallForwardInfo> = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getCallForwardStatusResponse(&_arg_info, &_arg_callForwardInfos);
      Ok(())
    }
    transactions::r#getCallWaitingResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_enable: bool = _aidl_data.read()?;
      let _arg_serviceClass: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getCallWaitingResponse(&_arg_info, _arg_enable, _arg_serviceClass);
      Ok(())
    }
    transactions::r#getClipResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_status: crate::mangled::_7_android_8_hardware_5_radio_5_voice_10_ClipStatus = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getClipResponse(&_arg_info, _arg_status);
      Ok(())
    }
    transactions::r#getClirResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_n: i32 = _aidl_data.read()?;
      let _arg_m: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getClirResponse(&_arg_info, _arg_n, _arg_m);
      Ok(())
    }
    transactions::r#getCurrentCallsResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_calls: alloc::vec::Vec<crate::mangled::_7_android_8_hardware_5_radio_5_voice_4_Call> = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getCurrentCallsResponse(&_arg_info, &_arg_calls);
      Ok(())
    }
    transactions::r#getLastCallFailCauseResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_failCauseinfo: crate::mangled::_7_android_8_hardware_5_radio_5_voice_21_LastCallFailCauseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getLastCallFailCauseResponse(&_arg_info, &_arg_failCauseinfo);
      Ok(())
    }
    transactions::r#getMuteResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_enable: bool = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getMuteResponse(&_arg_info, _arg_enable);
      Ok(())
    }
    transactions::r#getPreferredVoicePrivacyResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_enable: bool = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getPreferredVoicePrivacyResponse(&_arg_info, _arg_enable);
      Ok(())
    }
    transactions::r#getTtyModeResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_mode: crate::mangled::_7_android_8_hardware_5_radio_5_voice_7_TtyMode = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getTtyModeResponse(&_arg_info, _arg_mode);
      Ok(())
    }
    transactions::r#handleStkCallSetupRequestFromSimResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#handleStkCallSetupRequestFromSimResponse(&_arg_info);
      Ok(())
    }
    transactions::r#hangupConnectionResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#hangupConnectionResponse(&_arg_info);
      Ok(())
    }
    transactions::r#hangupForegroundResumeBackgroundResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#hangupForegroundResumeBackgroundResponse(&_arg_info);
      Ok(())
    }
    transactions::r#hangupWaitingOrBackgroundResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#hangupWaitingOrBackgroundResponse(&_arg_info);
      Ok(())
    }
    transactions::r#isVoNrEnabledResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_enable: bool = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#isVoNrEnabledResponse(&_arg_info, _arg_enable);
      Ok(())
    }
    transactions::r#rejectCallResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#rejectCallResponse(&_arg_info);
      Ok(())
    }
    transactions::r#sendBurstDtmfResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#sendBurstDtmfResponse(&_arg_info);
      Ok(())
    }
    transactions::r#sendCdmaFeatureCodeResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#sendCdmaFeatureCodeResponse(&_arg_info);
      Ok(())
    }
    transactions::r#sendDtmfResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#sendDtmfResponse(&_arg_info);
      Ok(())
    }
    transactions::r#sendUssdResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#sendUssdResponse(&_arg_info);
      Ok(())
    }
    transactions::r#separateConnectionResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#separateConnectionResponse(&_arg_info);
      Ok(())
    }
    transactions::r#setCallForwardResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setCallForwardResponse(&_arg_info);
      Ok(())
    }
    transactions::r#setCallWaitingResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setCallWaitingResponse(&_arg_info);
      Ok(())
    }
    transactions::r#setClirResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setClirResponse(&_arg_info);
      Ok(())
    }
    transactions::r#setMuteResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setMuteResponse(&_arg_info);
      Ok(())
    }
    transactions::r#setPreferredVoicePrivacyResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setPreferredVoicePrivacyResponse(&_arg_info);
      Ok(())
    }
    transactions::r#setTtyModeResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setTtyModeResponse(&_arg_info);
      Ok(())
    }
    transactions::r#setVoNrEnabledResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setVoNrEnabledResponse(&_arg_info);
      Ok(())
    }
    transactions::r#startDtmfResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#startDtmfResponse(&_arg_info);
      Ok(())
    }
    transactions::r#stopDtmfResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#stopDtmfResponse(&_arg_info);
      Ok(())
    }
    transactions::r#switchWaitingOrHoldingAndActiveResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#switchWaitingOrHoldingAndActiveResponse(&_arg_info);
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
 pub use super::r#IRadioVoiceResponse as _7_android_8_hardware_5_radio_5_voice_19_IRadioVoiceResponse;
}
