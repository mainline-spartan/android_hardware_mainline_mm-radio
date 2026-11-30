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
  IRadioVoice["android.hardware.radio.voice.IRadioVoice"] {
    native: BnRadioVoice(on_transact),
    proxy: BpRadioVoice {
      cached_version: core::sync::atomic::AtomicI32 = core::sync::atomic::AtomicI32::new(-1)
    },
    async: IRadioVoiceAsync(try_into_local_async),
    stability: binder::binder_impl::Stability::Vintf,
  }
}
pub trait IRadioVoice: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.voice.IRadioVoice" }
  fn r#acceptCall<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#cancelPendingUssd<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#conference<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#dial<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_dialInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_5_voice_4_Dial) -> binder::Result<()>;
  fn r#emergencyDial<'a, 'l1, 'l2, >(&'a self, _arg_serial: i32, _arg_dialInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_5_voice_4_Dial, _arg_categories: i32, _arg_urns: &'l2 [alloc::string::String], _arg_routing: crate::mangled::_7_android_8_hardware_5_radio_5_voice_20_EmergencyCallRouting, _arg_hasKnownUserIntentEmergency: bool, _arg_isTesting: bool) -> binder::Result<()>;
  fn r#exitEmergencyCallbackMode<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#explicitCallTransfer<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#getCallForwardStatus<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_callInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_5_voice_15_CallForwardInfo) -> binder::Result<()>;
  fn r#getCallWaiting<'a, >(&'a self, _arg_serial: i32, _arg_serviceClass: i32) -> binder::Result<()>;
  fn r#getClip<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#getClir<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#getCurrentCalls<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#getLastCallFailCause<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#getMute<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#getPreferredVoicePrivacy<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#getTtyMode<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#handleStkCallSetupRequestFromSim<'a, >(&'a self, _arg_serial: i32, _arg_accept: bool) -> binder::Result<()>;
  fn r#hangup<'a, >(&'a self, _arg_serial: i32, _arg_gsmIndex: i32) -> binder::Result<()>;
  fn r#hangupForegroundResumeBackground<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#hangupWaitingOrBackground<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#isVoNrEnabled<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#rejectCall<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#responseAcknowledgement<'a, >(&'a self) -> binder::Result<()>;
  fn r#sendBurstDtmf<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_dtmf: &'l1 str, _arg_on: i32, _arg_off: i32) -> binder::Result<()>;
  fn r#sendCdmaFeatureCode<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_featureCode: &'l1 str) -> binder::Result<()>;
  fn r#sendDtmf<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_s: &'l1 str) -> binder::Result<()>;
  fn r#sendUssd<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_ussd: &'l1 str) -> binder::Result<()>;
  fn r#separateConnection<'a, >(&'a self, _arg_serial: i32, _arg_gsmIndex: i32) -> binder::Result<()>;
  fn r#setCallForward<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_callInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_5_voice_15_CallForwardInfo) -> binder::Result<()>;
  fn r#setCallWaiting<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool, _arg_serviceClass: i32) -> binder::Result<()>;
  fn r#setClir<'a, >(&'a self, _arg_serial: i32, _arg_status: i32) -> binder::Result<()>;
  fn r#setMute<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::Result<()>;
  fn r#setPreferredVoicePrivacy<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::Result<()>;
  fn r#setResponseFunctions<'a, 'l1, 'l2, >(&'a self, _arg_radioVoiceResponse: &'l1 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_5_voice_19_IRadioVoiceResponse>, _arg_radioVoiceIndication: &'l2 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_5_voice_21_IRadioVoiceIndication>) -> binder::Result<()>;
  fn r#setTtyMode<'a, >(&'a self, _arg_serial: i32, _arg_mode: crate::mangled::_7_android_8_hardware_5_radio_5_voice_7_TtyMode) -> binder::Result<()>;
  fn r#setVoNrEnabled<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::Result<()>;
  fn r#startDtmf<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_s: &'l1 str) -> binder::Result<()>;
  fn r#stopDtmf<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#switchWaitingOrHoldingAndActive<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> {
    Ok(VERSION)
  }
  fn try_as_async_server<'a>(&'a self) -> Option<&'a (dyn IRadioVoiceAsyncServer + Send + Sync)> {
    None
  }
}
pub trait IRadioVoiceAsync<P>: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.voice.IRadioVoice" }
  fn r#acceptCall<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#cancelPendingUssd<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#conference<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#dial<'a, >(&'a self, _arg_serial: i32, _arg_dialInfo: &'a crate::mangled::_7_android_8_hardware_5_radio_5_voice_4_Dial) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#emergencyDial<'a, >(&'a self, _arg_serial: i32, _arg_dialInfo: &'a crate::mangled::_7_android_8_hardware_5_radio_5_voice_4_Dial, _arg_categories: i32, _arg_urns: &'a [alloc::string::String], _arg_routing: crate::mangled::_7_android_8_hardware_5_radio_5_voice_20_EmergencyCallRouting, _arg_hasKnownUserIntentEmergency: bool, _arg_isTesting: bool) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#exitEmergencyCallbackMode<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#explicitCallTransfer<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getCallForwardStatus<'a, >(&'a self, _arg_serial: i32, _arg_callInfo: &'a crate::mangled::_7_android_8_hardware_5_radio_5_voice_15_CallForwardInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getCallWaiting<'a, >(&'a self, _arg_serial: i32, _arg_serviceClass: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getClip<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getClir<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getCurrentCalls<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getLastCallFailCause<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getMute<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getPreferredVoicePrivacy<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getTtyMode<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#handleStkCallSetupRequestFromSim<'a, >(&'a self, _arg_serial: i32, _arg_accept: bool) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#hangup<'a, >(&'a self, _arg_serial: i32, _arg_gsmIndex: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#hangupForegroundResumeBackground<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#hangupWaitingOrBackground<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#isVoNrEnabled<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#rejectCall<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#responseAcknowledgement<'a, >(&'a self) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#sendBurstDtmf<'a, >(&'a self, _arg_serial: i32, _arg_dtmf: &'a str, _arg_on: i32, _arg_off: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#sendCdmaFeatureCode<'a, >(&'a self, _arg_serial: i32, _arg_featureCode: &'a str) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#sendDtmf<'a, >(&'a self, _arg_serial: i32, _arg_s: &'a str) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#sendUssd<'a, >(&'a self, _arg_serial: i32, _arg_ussd: &'a str) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#separateConnection<'a, >(&'a self, _arg_serial: i32, _arg_gsmIndex: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setCallForward<'a, >(&'a self, _arg_serial: i32, _arg_callInfo: &'a crate::mangled::_7_android_8_hardware_5_radio_5_voice_15_CallForwardInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setCallWaiting<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool, _arg_serviceClass: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setClir<'a, >(&'a self, _arg_serial: i32, _arg_status: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setMute<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setPreferredVoicePrivacy<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setResponseFunctions<'a, >(&'a self, _arg_radioVoiceResponse: &'a binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_5_voice_19_IRadioVoiceResponse>, _arg_radioVoiceIndication: &'a binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_5_voice_21_IRadioVoiceIndication>) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setTtyMode<'a, >(&'a self, _arg_serial: i32, _arg_mode: crate::mangled::_7_android_8_hardware_5_radio_5_voice_7_TtyMode) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setVoNrEnabled<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#startDtmf<'a, >(&'a self, _arg_serial: i32, _arg_s: &'a str) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#stopDtmf<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#switchWaitingOrHoldingAndActive<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::BoxFuture<'a, binder::Result<i32>> {
    Box::pin(async move { Ok(VERSION) })
  }
}
#[::async_trait::async_trait]
pub trait IRadioVoiceAsyncServer: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.voice.IRadioVoice" }
  async fn r#acceptCall<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#cancelPendingUssd<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#conference<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#dial<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_dialInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_5_voice_4_Dial) -> binder::Result<()>;
  async fn r#emergencyDial<'a, 'l1, 'l2, >(&'a self, _arg_serial: i32, _arg_dialInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_5_voice_4_Dial, _arg_categories: i32, _arg_urns: &'l2 [alloc::string::String], _arg_routing: crate::mangled::_7_android_8_hardware_5_radio_5_voice_20_EmergencyCallRouting, _arg_hasKnownUserIntentEmergency: bool, _arg_isTesting: bool) -> binder::Result<()>;
  async fn r#exitEmergencyCallbackMode<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#explicitCallTransfer<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#getCallForwardStatus<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_callInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_5_voice_15_CallForwardInfo) -> binder::Result<()>;
  async fn r#getCallWaiting<'a, >(&'a self, _arg_serial: i32, _arg_serviceClass: i32) -> binder::Result<()>;
  async fn r#getClip<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#getClir<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#getCurrentCalls<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#getLastCallFailCause<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#getMute<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#getPreferredVoicePrivacy<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#getTtyMode<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#handleStkCallSetupRequestFromSim<'a, >(&'a self, _arg_serial: i32, _arg_accept: bool) -> binder::Result<()>;
  async fn r#hangup<'a, >(&'a self, _arg_serial: i32, _arg_gsmIndex: i32) -> binder::Result<()>;
  async fn r#hangupForegroundResumeBackground<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#hangupWaitingOrBackground<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#isVoNrEnabled<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#rejectCall<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#responseAcknowledgement<'a, >(&'a self) -> binder::Result<()>;
  async fn r#sendBurstDtmf<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_dtmf: &'l1 str, _arg_on: i32, _arg_off: i32) -> binder::Result<()>;
  async fn r#sendCdmaFeatureCode<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_featureCode: &'l1 str) -> binder::Result<()>;
  async fn r#sendDtmf<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_s: &'l1 str) -> binder::Result<()>;
  async fn r#sendUssd<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_ussd: &'l1 str) -> binder::Result<()>;
  async fn r#separateConnection<'a, >(&'a self, _arg_serial: i32, _arg_gsmIndex: i32) -> binder::Result<()>;
  async fn r#setCallForward<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_callInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_5_voice_15_CallForwardInfo) -> binder::Result<()>;
  async fn r#setCallWaiting<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool, _arg_serviceClass: i32) -> binder::Result<()>;
  async fn r#setClir<'a, >(&'a self, _arg_serial: i32, _arg_status: i32) -> binder::Result<()>;
  async fn r#setMute<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::Result<()>;
  async fn r#setPreferredVoicePrivacy<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::Result<()>;
  async fn r#setResponseFunctions<'a, 'l1, 'l2, >(&'a self, _arg_radioVoiceResponse: &'l1 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_5_voice_19_IRadioVoiceResponse>, _arg_radioVoiceIndication: &'l2 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_5_voice_21_IRadioVoiceIndication>) -> binder::Result<()>;
  async fn r#setTtyMode<'a, >(&'a self, _arg_serial: i32, _arg_mode: crate::mangled::_7_android_8_hardware_5_radio_5_voice_7_TtyMode) -> binder::Result<()>;
  async fn r#setVoNrEnabled<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::Result<()>;
  async fn r#startDtmf<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_s: &'l1 str) -> binder::Result<()>;
  async fn r#stopDtmf<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#switchWaitingOrHoldingAndActive<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
}
impl BnRadioVoice {
  /// Create a new async binder service.
  pub fn new_async_binder<T, R>(inner: T, rt: R, features: binder::BinderFeatures) -> binder::Strong<dyn IRadioVoice>
  where
    T: IRadioVoiceAsyncServer + binder::Interface + Send + Sync + 'static,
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
    impl<T, R> IRadioVoice for Wrapper<T, R>
    where
      T: IRadioVoiceAsyncServer + Send + Sync + 'static,
      R: binder::binder_impl::BinderAsyncRuntime + Send + Sync + 'static,
    {
      fn r#acceptCall<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#acceptCall(_arg_serial))
      }
      fn r#cancelPendingUssd<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#cancelPendingUssd(_arg_serial))
      }
      fn r#conference<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#conference(_arg_serial))
      }
      fn r#dial<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_dialInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_5_voice_4_Dial) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#dial(_arg_serial, _arg_dialInfo))
      }
      fn r#emergencyDial<'a, 'l1, 'l2, >(&'a self, _arg_serial: i32, _arg_dialInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_5_voice_4_Dial, _arg_categories: i32, _arg_urns: &'l2 [alloc::string::String], _arg_routing: crate::mangled::_7_android_8_hardware_5_radio_5_voice_20_EmergencyCallRouting, _arg_hasKnownUserIntentEmergency: bool, _arg_isTesting: bool) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#emergencyDial(_arg_serial, _arg_dialInfo, _arg_categories, _arg_urns, _arg_routing, _arg_hasKnownUserIntentEmergency, _arg_isTesting))
      }
      fn r#exitEmergencyCallbackMode<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#exitEmergencyCallbackMode(_arg_serial))
      }
      fn r#explicitCallTransfer<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#explicitCallTransfer(_arg_serial))
      }
      fn r#getCallForwardStatus<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_callInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_5_voice_15_CallForwardInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getCallForwardStatus(_arg_serial, _arg_callInfo))
      }
      fn r#getCallWaiting<'a, >(&'a self, _arg_serial: i32, _arg_serviceClass: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getCallWaiting(_arg_serial, _arg_serviceClass))
      }
      fn r#getClip<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getClip(_arg_serial))
      }
      fn r#getClir<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getClir(_arg_serial))
      }
      fn r#getCurrentCalls<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getCurrentCalls(_arg_serial))
      }
      fn r#getLastCallFailCause<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getLastCallFailCause(_arg_serial))
      }
      fn r#getMute<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getMute(_arg_serial))
      }
      fn r#getPreferredVoicePrivacy<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getPreferredVoicePrivacy(_arg_serial))
      }
      fn r#getTtyMode<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getTtyMode(_arg_serial))
      }
      fn r#handleStkCallSetupRequestFromSim<'a, >(&'a self, _arg_serial: i32, _arg_accept: bool) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#handleStkCallSetupRequestFromSim(_arg_serial, _arg_accept))
      }
      fn r#hangup<'a, >(&'a self, _arg_serial: i32, _arg_gsmIndex: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#hangup(_arg_serial, _arg_gsmIndex))
      }
      fn r#hangupForegroundResumeBackground<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#hangupForegroundResumeBackground(_arg_serial))
      }
      fn r#hangupWaitingOrBackground<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#hangupWaitingOrBackground(_arg_serial))
      }
      fn r#isVoNrEnabled<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#isVoNrEnabled(_arg_serial))
      }
      fn r#rejectCall<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#rejectCall(_arg_serial))
      }
      fn r#responseAcknowledgement<'a, >(&'a self) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#responseAcknowledgement())
      }
      fn r#sendBurstDtmf<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_dtmf: &'l1 str, _arg_on: i32, _arg_off: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#sendBurstDtmf(_arg_serial, _arg_dtmf, _arg_on, _arg_off))
      }
      fn r#sendCdmaFeatureCode<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_featureCode: &'l1 str) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#sendCdmaFeatureCode(_arg_serial, _arg_featureCode))
      }
      fn r#sendDtmf<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_s: &'l1 str) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#sendDtmf(_arg_serial, _arg_s))
      }
      fn r#sendUssd<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_ussd: &'l1 str) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#sendUssd(_arg_serial, _arg_ussd))
      }
      fn r#separateConnection<'a, >(&'a self, _arg_serial: i32, _arg_gsmIndex: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#separateConnection(_arg_serial, _arg_gsmIndex))
      }
      fn r#setCallForward<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_callInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_5_voice_15_CallForwardInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setCallForward(_arg_serial, _arg_callInfo))
      }
      fn r#setCallWaiting<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool, _arg_serviceClass: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setCallWaiting(_arg_serial, _arg_enable, _arg_serviceClass))
      }
      fn r#setClir<'a, >(&'a self, _arg_serial: i32, _arg_status: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setClir(_arg_serial, _arg_status))
      }
      fn r#setMute<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setMute(_arg_serial, _arg_enable))
      }
      fn r#setPreferredVoicePrivacy<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setPreferredVoicePrivacy(_arg_serial, _arg_enable))
      }
      fn r#setResponseFunctions<'a, 'l1, 'l2, >(&'a self, _arg_radioVoiceResponse: &'l1 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_5_voice_19_IRadioVoiceResponse>, _arg_radioVoiceIndication: &'l2 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_5_voice_21_IRadioVoiceIndication>) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setResponseFunctions(_arg_radioVoiceResponse, _arg_radioVoiceIndication))
      }
      fn r#setTtyMode<'a, >(&'a self, _arg_serial: i32, _arg_mode: crate::mangled::_7_android_8_hardware_5_radio_5_voice_7_TtyMode) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setTtyMode(_arg_serial, _arg_mode))
      }
      fn r#setVoNrEnabled<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setVoNrEnabled(_arg_serial, _arg_enable))
      }
      fn r#startDtmf<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_s: &'l1 str) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#startDtmf(_arg_serial, _arg_s))
      }
      fn r#stopDtmf<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#stopDtmf(_arg_serial))
      }
      fn r#switchWaitingOrHoldingAndActive<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#switchWaitingOrHoldingAndActive(_arg_serial))
      }
      fn try_as_async_server(&self) -> Option<&(dyn IRadioVoiceAsyncServer + Send + Sync)> {
        Some(&self._inner)
      }
    }
    let wrapped = Wrapper { _inner: inner, _rt: rt };
    Self::new_binder(wrapped, features)
  }
  pub fn try_into_local_async<P: binder::BinderAsyncPool + 'static>(_native: binder::binder_impl::Binder<Self>) -> Option<binder::Strong<dyn IRadioVoiceAsync<P>>> {
    struct Wrapper {
      _native: binder::binder_impl::Binder<BnRadioVoice>
    }
    impl binder::Interface for Wrapper {}
    impl<P: binder::BinderAsyncPool> IRadioVoiceAsync<P> for Wrapper {
      fn r#acceptCall<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#acceptCall(_arg_serial))
      }
      fn r#cancelPendingUssd<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#cancelPendingUssd(_arg_serial))
      }
      fn r#conference<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#conference(_arg_serial))
      }
      fn r#dial<'a, >(&'a self, _arg_serial: i32, _arg_dialInfo: &'a crate::mangled::_7_android_8_hardware_5_radio_5_voice_4_Dial) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#dial(_arg_serial, _arg_dialInfo))
      }
      fn r#emergencyDial<'a, >(&'a self, _arg_serial: i32, _arg_dialInfo: &'a crate::mangled::_7_android_8_hardware_5_radio_5_voice_4_Dial, _arg_categories: i32, _arg_urns: &'a [alloc::string::String], _arg_routing: crate::mangled::_7_android_8_hardware_5_radio_5_voice_20_EmergencyCallRouting, _arg_hasKnownUserIntentEmergency: bool, _arg_isTesting: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#emergencyDial(_arg_serial, _arg_dialInfo, _arg_categories, _arg_urns, _arg_routing, _arg_hasKnownUserIntentEmergency, _arg_isTesting))
      }
      fn r#exitEmergencyCallbackMode<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#exitEmergencyCallbackMode(_arg_serial))
      }
      fn r#explicitCallTransfer<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#explicitCallTransfer(_arg_serial))
      }
      fn r#getCallForwardStatus<'a, >(&'a self, _arg_serial: i32, _arg_callInfo: &'a crate::mangled::_7_android_8_hardware_5_radio_5_voice_15_CallForwardInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getCallForwardStatus(_arg_serial, _arg_callInfo))
      }
      fn r#getCallWaiting<'a, >(&'a self, _arg_serial: i32, _arg_serviceClass: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getCallWaiting(_arg_serial, _arg_serviceClass))
      }
      fn r#getClip<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getClip(_arg_serial))
      }
      fn r#getClir<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getClir(_arg_serial))
      }
      fn r#getCurrentCalls<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getCurrentCalls(_arg_serial))
      }
      fn r#getLastCallFailCause<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getLastCallFailCause(_arg_serial))
      }
      fn r#getMute<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getMute(_arg_serial))
      }
      fn r#getPreferredVoicePrivacy<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getPreferredVoicePrivacy(_arg_serial))
      }
      fn r#getTtyMode<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getTtyMode(_arg_serial))
      }
      fn r#handleStkCallSetupRequestFromSim<'a, >(&'a self, _arg_serial: i32, _arg_accept: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#handleStkCallSetupRequestFromSim(_arg_serial, _arg_accept))
      }
      fn r#hangup<'a, >(&'a self, _arg_serial: i32, _arg_gsmIndex: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#hangup(_arg_serial, _arg_gsmIndex))
      }
      fn r#hangupForegroundResumeBackground<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#hangupForegroundResumeBackground(_arg_serial))
      }
      fn r#hangupWaitingOrBackground<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#hangupWaitingOrBackground(_arg_serial))
      }
      fn r#isVoNrEnabled<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#isVoNrEnabled(_arg_serial))
      }
      fn r#rejectCall<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#rejectCall(_arg_serial))
      }
      fn r#responseAcknowledgement<'a, >(&'a self) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#responseAcknowledgement())
      }
      fn r#sendBurstDtmf<'a, >(&'a self, _arg_serial: i32, _arg_dtmf: &'a str, _arg_on: i32, _arg_off: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#sendBurstDtmf(_arg_serial, _arg_dtmf, _arg_on, _arg_off))
      }
      fn r#sendCdmaFeatureCode<'a, >(&'a self, _arg_serial: i32, _arg_featureCode: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#sendCdmaFeatureCode(_arg_serial, _arg_featureCode))
      }
      fn r#sendDtmf<'a, >(&'a self, _arg_serial: i32, _arg_s: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#sendDtmf(_arg_serial, _arg_s))
      }
      fn r#sendUssd<'a, >(&'a self, _arg_serial: i32, _arg_ussd: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#sendUssd(_arg_serial, _arg_ussd))
      }
      fn r#separateConnection<'a, >(&'a self, _arg_serial: i32, _arg_gsmIndex: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#separateConnection(_arg_serial, _arg_gsmIndex))
      }
      fn r#setCallForward<'a, >(&'a self, _arg_serial: i32, _arg_callInfo: &'a crate::mangled::_7_android_8_hardware_5_radio_5_voice_15_CallForwardInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setCallForward(_arg_serial, _arg_callInfo))
      }
      fn r#setCallWaiting<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool, _arg_serviceClass: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setCallWaiting(_arg_serial, _arg_enable, _arg_serviceClass))
      }
      fn r#setClir<'a, >(&'a self, _arg_serial: i32, _arg_status: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setClir(_arg_serial, _arg_status))
      }
      fn r#setMute<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setMute(_arg_serial, _arg_enable))
      }
      fn r#setPreferredVoicePrivacy<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setPreferredVoicePrivacy(_arg_serial, _arg_enable))
      }
      fn r#setResponseFunctions<'a, >(&'a self, _arg_radioVoiceResponse: &'a binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_5_voice_19_IRadioVoiceResponse>, _arg_radioVoiceIndication: &'a binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_5_voice_21_IRadioVoiceIndication>) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setResponseFunctions(_arg_radioVoiceResponse, _arg_radioVoiceIndication))
      }
      fn r#setTtyMode<'a, >(&'a self, _arg_serial: i32, _arg_mode: crate::mangled::_7_android_8_hardware_5_radio_5_voice_7_TtyMode) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setTtyMode(_arg_serial, _arg_mode))
      }
      fn r#setVoNrEnabled<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setVoNrEnabled(_arg_serial, _arg_enable))
      }
      fn r#startDtmf<'a, >(&'a self, _arg_serial: i32, _arg_s: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#startDtmf(_arg_serial, _arg_s))
      }
      fn r#stopDtmf<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#stopDtmf(_arg_serial))
      }
      fn r#switchWaitingOrHoldingAndActive<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#switchWaitingOrHoldingAndActive(_arg_serial))
      }
    }
    if _native.try_as_async_server().is_some() {
      Some(binder::Strong::new(Box::new(Wrapper { _native }) as Box<dyn IRadioVoiceAsync<P>>))
    } else {
      None
    }
  }
}
pub mod transactions {
  pub const r#acceptCall: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 0;
  pub const r#cancelPendingUssd: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 1;
  pub const r#conference: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 2;
  pub const r#dial: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 3;
  pub const r#emergencyDial: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 4;
  pub const r#exitEmergencyCallbackMode: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 5;
  pub const r#explicitCallTransfer: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 6;
  pub const r#getCallForwardStatus: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 7;
  pub const r#getCallWaiting: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 8;
  pub const r#getClip: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 9;
  pub const r#getClir: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 10;
  pub const r#getCurrentCalls: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 11;
  pub const r#getLastCallFailCause: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 12;
  pub const r#getMute: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 13;
  pub const r#getPreferredVoicePrivacy: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 14;
  pub const r#getTtyMode: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 15;
  pub const r#handleStkCallSetupRequestFromSim: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 16;
  pub const r#hangup: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 17;
  pub const r#hangupForegroundResumeBackground: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 18;
  pub const r#hangupWaitingOrBackground: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 19;
  pub const r#isVoNrEnabled: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 20;
  pub const r#rejectCall: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 21;
  pub const r#responseAcknowledgement: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 22;
  pub const r#sendBurstDtmf: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 23;
  pub const r#sendCdmaFeatureCode: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 24;
  pub const r#sendDtmf: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 25;
  pub const r#sendUssd: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 26;
  pub const r#separateConnection: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 27;
  pub const r#setCallForward: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 28;
  pub const r#setCallWaiting: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 29;
  pub const r#setClir: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 30;
  pub const r#setMute: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 31;
  pub const r#setPreferredVoicePrivacy: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 32;
  pub const r#setResponseFunctions: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 33;
  pub const r#setTtyMode: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 34;
  pub const r#setVoNrEnabled: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 35;
  pub const r#startDtmf: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 36;
  pub const r#stopDtmf: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 37;
  pub const r#switchWaitingOrHoldingAndActive: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 38;
  pub const r#getInterfaceVersion: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 16777214;
}
pub const VERSION: i32 = 3;
impl BpRadioVoice {
  fn build_parcel_acceptCall(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_acceptCall(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_cancelPendingUssd(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_cancelPendingUssd(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_conference(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_conference(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_dial(&self, _arg_serial: i32, _arg_dialInfo: &crate::mangled::_7_android_8_hardware_5_radio_5_voice_4_Dial) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(_arg_dialInfo)?;
    Ok(aidl_data)
  }
  fn read_response_dial(&self, _arg_serial: i32, _arg_dialInfo: &crate::mangled::_7_android_8_hardware_5_radio_5_voice_4_Dial, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_emergencyDial(&self, _arg_serial: i32, _arg_dialInfo: &crate::mangled::_7_android_8_hardware_5_radio_5_voice_4_Dial, _arg_categories: i32, _arg_urns: &[alloc::string::String], _arg_routing: crate::mangled::_7_android_8_hardware_5_radio_5_voice_20_EmergencyCallRouting, _arg_hasKnownUserIntentEmergency: bool, _arg_isTesting: bool) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(_arg_dialInfo)?;
    aidl_data.write(&_arg_categories)?;
    aidl_data.write(_arg_urns)?;
    aidl_data.write(&_arg_routing)?;
    aidl_data.write(&_arg_hasKnownUserIntentEmergency)?;
    aidl_data.write(&_arg_isTesting)?;
    Ok(aidl_data)
  }
  fn read_response_emergencyDial(&self, _arg_serial: i32, _arg_dialInfo: &crate::mangled::_7_android_8_hardware_5_radio_5_voice_4_Dial, _arg_categories: i32, _arg_urns: &[alloc::string::String], _arg_routing: crate::mangled::_7_android_8_hardware_5_radio_5_voice_20_EmergencyCallRouting, _arg_hasKnownUserIntentEmergency: bool, _arg_isTesting: bool, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_exitEmergencyCallbackMode(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_exitEmergencyCallbackMode(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_explicitCallTransfer(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_explicitCallTransfer(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getCallForwardStatus(&self, _arg_serial: i32, _arg_callInfo: &crate::mangled::_7_android_8_hardware_5_radio_5_voice_15_CallForwardInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(_arg_callInfo)?;
    Ok(aidl_data)
  }
  fn read_response_getCallForwardStatus(&self, _arg_serial: i32, _arg_callInfo: &crate::mangled::_7_android_8_hardware_5_radio_5_voice_15_CallForwardInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getCallWaiting(&self, _arg_serial: i32, _arg_serviceClass: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(&_arg_serviceClass)?;
    Ok(aidl_data)
  }
  fn read_response_getCallWaiting(&self, _arg_serial: i32, _arg_serviceClass: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getClip(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_getClip(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getClir(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_getClir(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getCurrentCalls(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_getCurrentCalls(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getLastCallFailCause(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_getLastCallFailCause(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getMute(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_getMute(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getPreferredVoicePrivacy(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_getPreferredVoicePrivacy(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getTtyMode(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_getTtyMode(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_handleStkCallSetupRequestFromSim(&self, _arg_serial: i32, _arg_accept: bool) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(&_arg_accept)?;
    Ok(aidl_data)
  }
  fn read_response_handleStkCallSetupRequestFromSim(&self, _arg_serial: i32, _arg_accept: bool, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_hangup(&self, _arg_serial: i32, _arg_gsmIndex: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(&_arg_gsmIndex)?;
    Ok(aidl_data)
  }
  fn read_response_hangup(&self, _arg_serial: i32, _arg_gsmIndex: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_hangupForegroundResumeBackground(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_hangupForegroundResumeBackground(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_hangupWaitingOrBackground(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_hangupWaitingOrBackground(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_isVoNrEnabled(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_isVoNrEnabled(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_rejectCall(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_rejectCall(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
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
  fn build_parcel_sendBurstDtmf(&self, _arg_serial: i32, _arg_dtmf: &str, _arg_on: i32, _arg_off: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(_arg_dtmf)?;
    aidl_data.write(&_arg_on)?;
    aidl_data.write(&_arg_off)?;
    Ok(aidl_data)
  }
  fn read_response_sendBurstDtmf(&self, _arg_serial: i32, _arg_dtmf: &str, _arg_on: i32, _arg_off: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_sendCdmaFeatureCode(&self, _arg_serial: i32, _arg_featureCode: &str) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(_arg_featureCode)?;
    Ok(aidl_data)
  }
  fn read_response_sendCdmaFeatureCode(&self, _arg_serial: i32, _arg_featureCode: &str, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_sendDtmf(&self, _arg_serial: i32, _arg_s: &str) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(_arg_s)?;
    Ok(aidl_data)
  }
  fn read_response_sendDtmf(&self, _arg_serial: i32, _arg_s: &str, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_sendUssd(&self, _arg_serial: i32, _arg_ussd: &str) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(_arg_ussd)?;
    Ok(aidl_data)
  }
  fn read_response_sendUssd(&self, _arg_serial: i32, _arg_ussd: &str, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_separateConnection(&self, _arg_serial: i32, _arg_gsmIndex: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(&_arg_gsmIndex)?;
    Ok(aidl_data)
  }
  fn read_response_separateConnection(&self, _arg_serial: i32, _arg_gsmIndex: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setCallForward(&self, _arg_serial: i32, _arg_callInfo: &crate::mangled::_7_android_8_hardware_5_radio_5_voice_15_CallForwardInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(_arg_callInfo)?;
    Ok(aidl_data)
  }
  fn read_response_setCallForward(&self, _arg_serial: i32, _arg_callInfo: &crate::mangled::_7_android_8_hardware_5_radio_5_voice_15_CallForwardInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setCallWaiting(&self, _arg_serial: i32, _arg_enable: bool, _arg_serviceClass: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(&_arg_enable)?;
    aidl_data.write(&_arg_serviceClass)?;
    Ok(aidl_data)
  }
  fn read_response_setCallWaiting(&self, _arg_serial: i32, _arg_enable: bool, _arg_serviceClass: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setClir(&self, _arg_serial: i32, _arg_status: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(&_arg_status)?;
    Ok(aidl_data)
  }
  fn read_response_setClir(&self, _arg_serial: i32, _arg_status: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setMute(&self, _arg_serial: i32, _arg_enable: bool) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(&_arg_enable)?;
    Ok(aidl_data)
  }
  fn read_response_setMute(&self, _arg_serial: i32, _arg_enable: bool, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setPreferredVoicePrivacy(&self, _arg_serial: i32, _arg_enable: bool) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(&_arg_enable)?;
    Ok(aidl_data)
  }
  fn read_response_setPreferredVoicePrivacy(&self, _arg_serial: i32, _arg_enable: bool, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setResponseFunctions(&self, _arg_radioVoiceResponse: &binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_5_voice_19_IRadioVoiceResponse>, _arg_radioVoiceIndication: &binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_5_voice_21_IRadioVoiceIndication>) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_radioVoiceResponse)?;
    aidl_data.write(_arg_radioVoiceIndication)?;
    Ok(aidl_data)
  }
  fn read_response_setResponseFunctions(&self, _arg_radioVoiceResponse: &binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_5_voice_19_IRadioVoiceResponse>, _arg_radioVoiceIndication: &binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_5_voice_21_IRadioVoiceIndication>, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setTtyMode(&self, _arg_serial: i32, _arg_mode: crate::mangled::_7_android_8_hardware_5_radio_5_voice_7_TtyMode) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(&_arg_mode)?;
    Ok(aidl_data)
  }
  fn read_response_setTtyMode(&self, _arg_serial: i32, _arg_mode: crate::mangled::_7_android_8_hardware_5_radio_5_voice_7_TtyMode, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setVoNrEnabled(&self, _arg_serial: i32, _arg_enable: bool) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(&_arg_enable)?;
    Ok(aidl_data)
  }
  fn read_response_setVoNrEnabled(&self, _arg_serial: i32, _arg_enable: bool, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_startDtmf(&self, _arg_serial: i32, _arg_s: &str) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(_arg_s)?;
    Ok(aidl_data)
  }
  fn read_response_startDtmf(&self, _arg_serial: i32, _arg_s: &str, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_stopDtmf(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_stopDtmf(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_switchWaitingOrHoldingAndActive(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_switchWaitingOrHoldingAndActive(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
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
impl IRadioVoice for BpRadioVoice {
  fn r#acceptCall<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_acceptCall(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#acceptCall, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_acceptCall(_arg_serial, _aidl_reply)
  }
  fn r#cancelPendingUssd<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_cancelPendingUssd(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#cancelPendingUssd, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_cancelPendingUssd(_arg_serial, _aidl_reply)
  }
  fn r#conference<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_conference(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#conference, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_conference(_arg_serial, _aidl_reply)
  }
  fn r#dial<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_dialInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_5_voice_4_Dial) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_dial(_arg_serial, _arg_dialInfo)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#dial, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_dial(_arg_serial, _arg_dialInfo, _aidl_reply)
  }
  fn r#emergencyDial<'a, 'l1, 'l2, >(&'a self, _arg_serial: i32, _arg_dialInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_5_voice_4_Dial, _arg_categories: i32, _arg_urns: &'l2 [alloc::string::String], _arg_routing: crate::mangled::_7_android_8_hardware_5_radio_5_voice_20_EmergencyCallRouting, _arg_hasKnownUserIntentEmergency: bool, _arg_isTesting: bool) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_emergencyDial(_arg_serial, _arg_dialInfo, _arg_categories, _arg_urns, _arg_routing, _arg_hasKnownUserIntentEmergency, _arg_isTesting)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#emergencyDial, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_emergencyDial(_arg_serial, _arg_dialInfo, _arg_categories, _arg_urns, _arg_routing, _arg_hasKnownUserIntentEmergency, _arg_isTesting, _aidl_reply)
  }
  fn r#exitEmergencyCallbackMode<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_exitEmergencyCallbackMode(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#exitEmergencyCallbackMode, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_exitEmergencyCallbackMode(_arg_serial, _aidl_reply)
  }
  fn r#explicitCallTransfer<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_explicitCallTransfer(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#explicitCallTransfer, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_explicitCallTransfer(_arg_serial, _aidl_reply)
  }
  fn r#getCallForwardStatus<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_callInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_5_voice_15_CallForwardInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getCallForwardStatus(_arg_serial, _arg_callInfo)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getCallForwardStatus, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getCallForwardStatus(_arg_serial, _arg_callInfo, _aidl_reply)
  }
  fn r#getCallWaiting<'a, >(&'a self, _arg_serial: i32, _arg_serviceClass: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getCallWaiting(_arg_serial, _arg_serviceClass)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getCallWaiting, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getCallWaiting(_arg_serial, _arg_serviceClass, _aidl_reply)
  }
  fn r#getClip<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getClip(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getClip, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getClip(_arg_serial, _aidl_reply)
  }
  fn r#getClir<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getClir(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getClir, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getClir(_arg_serial, _aidl_reply)
  }
  fn r#getCurrentCalls<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getCurrentCalls(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getCurrentCalls, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getCurrentCalls(_arg_serial, _aidl_reply)
  }
  fn r#getLastCallFailCause<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getLastCallFailCause(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getLastCallFailCause, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getLastCallFailCause(_arg_serial, _aidl_reply)
  }
  fn r#getMute<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getMute(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getMute, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getMute(_arg_serial, _aidl_reply)
  }
  fn r#getPreferredVoicePrivacy<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getPreferredVoicePrivacy(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getPreferredVoicePrivacy, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getPreferredVoicePrivacy(_arg_serial, _aidl_reply)
  }
  fn r#getTtyMode<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getTtyMode(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getTtyMode, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getTtyMode(_arg_serial, _aidl_reply)
  }
  fn r#handleStkCallSetupRequestFromSim<'a, >(&'a self, _arg_serial: i32, _arg_accept: bool) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_handleStkCallSetupRequestFromSim(_arg_serial, _arg_accept)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#handleStkCallSetupRequestFromSim, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_handleStkCallSetupRequestFromSim(_arg_serial, _arg_accept, _aidl_reply)
  }
  fn r#hangup<'a, >(&'a self, _arg_serial: i32, _arg_gsmIndex: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_hangup(_arg_serial, _arg_gsmIndex)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#hangup, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_hangup(_arg_serial, _arg_gsmIndex, _aidl_reply)
  }
  fn r#hangupForegroundResumeBackground<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_hangupForegroundResumeBackground(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#hangupForegroundResumeBackground, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_hangupForegroundResumeBackground(_arg_serial, _aidl_reply)
  }
  fn r#hangupWaitingOrBackground<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_hangupWaitingOrBackground(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#hangupWaitingOrBackground, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_hangupWaitingOrBackground(_arg_serial, _aidl_reply)
  }
  fn r#isVoNrEnabled<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_isVoNrEnabled(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#isVoNrEnabled, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_isVoNrEnabled(_arg_serial, _aidl_reply)
  }
  fn r#rejectCall<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_rejectCall(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#rejectCall, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_rejectCall(_arg_serial, _aidl_reply)
  }
  fn r#responseAcknowledgement<'a, >(&'a self) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_responseAcknowledgement()?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#responseAcknowledgement, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_responseAcknowledgement(_aidl_reply)
  }
  fn r#sendBurstDtmf<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_dtmf: &'l1 str, _arg_on: i32, _arg_off: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_sendBurstDtmf(_arg_serial, _arg_dtmf, _arg_on, _arg_off)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#sendBurstDtmf, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_sendBurstDtmf(_arg_serial, _arg_dtmf, _arg_on, _arg_off, _aidl_reply)
  }
  fn r#sendCdmaFeatureCode<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_featureCode: &'l1 str) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_sendCdmaFeatureCode(_arg_serial, _arg_featureCode)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#sendCdmaFeatureCode, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_sendCdmaFeatureCode(_arg_serial, _arg_featureCode, _aidl_reply)
  }
  fn r#sendDtmf<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_s: &'l1 str) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_sendDtmf(_arg_serial, _arg_s)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#sendDtmf, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_sendDtmf(_arg_serial, _arg_s, _aidl_reply)
  }
  fn r#sendUssd<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_ussd: &'l1 str) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_sendUssd(_arg_serial, _arg_ussd)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#sendUssd, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_sendUssd(_arg_serial, _arg_ussd, _aidl_reply)
  }
  fn r#separateConnection<'a, >(&'a self, _arg_serial: i32, _arg_gsmIndex: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_separateConnection(_arg_serial, _arg_gsmIndex)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#separateConnection, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_separateConnection(_arg_serial, _arg_gsmIndex, _aidl_reply)
  }
  fn r#setCallForward<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_callInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_5_voice_15_CallForwardInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setCallForward(_arg_serial, _arg_callInfo)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setCallForward, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setCallForward(_arg_serial, _arg_callInfo, _aidl_reply)
  }
  fn r#setCallWaiting<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool, _arg_serviceClass: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setCallWaiting(_arg_serial, _arg_enable, _arg_serviceClass)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setCallWaiting, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setCallWaiting(_arg_serial, _arg_enable, _arg_serviceClass, _aidl_reply)
  }
  fn r#setClir<'a, >(&'a self, _arg_serial: i32, _arg_status: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setClir(_arg_serial, _arg_status)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setClir, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setClir(_arg_serial, _arg_status, _aidl_reply)
  }
  fn r#setMute<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setMute(_arg_serial, _arg_enable)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setMute, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setMute(_arg_serial, _arg_enable, _aidl_reply)
  }
  fn r#setPreferredVoicePrivacy<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setPreferredVoicePrivacy(_arg_serial, _arg_enable)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setPreferredVoicePrivacy, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setPreferredVoicePrivacy(_arg_serial, _arg_enable, _aidl_reply)
  }
  fn r#setResponseFunctions<'a, 'l1, 'l2, >(&'a self, _arg_radioVoiceResponse: &'l1 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_5_voice_19_IRadioVoiceResponse>, _arg_radioVoiceIndication: &'l2 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_5_voice_21_IRadioVoiceIndication>) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setResponseFunctions(_arg_radioVoiceResponse, _arg_radioVoiceIndication)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setResponseFunctions, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setResponseFunctions(_arg_radioVoiceResponse, _arg_radioVoiceIndication, _aidl_reply)
  }
  fn r#setTtyMode<'a, >(&'a self, _arg_serial: i32, _arg_mode: crate::mangled::_7_android_8_hardware_5_radio_5_voice_7_TtyMode) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setTtyMode(_arg_serial, _arg_mode)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setTtyMode, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setTtyMode(_arg_serial, _arg_mode, _aidl_reply)
  }
  fn r#setVoNrEnabled<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setVoNrEnabled(_arg_serial, _arg_enable)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setVoNrEnabled, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setVoNrEnabled(_arg_serial, _arg_enable, _aidl_reply)
  }
  fn r#startDtmf<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_s: &'l1 str) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_startDtmf(_arg_serial, _arg_s)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#startDtmf, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_startDtmf(_arg_serial, _arg_s, _aidl_reply)
  }
  fn r#stopDtmf<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_stopDtmf(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#stopDtmf, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_stopDtmf(_arg_serial, _aidl_reply)
  }
  fn r#switchWaitingOrHoldingAndActive<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_switchWaitingOrHoldingAndActive(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#switchWaitingOrHoldingAndActive, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_switchWaitingOrHoldingAndActive(_arg_serial, _aidl_reply)
  }
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> {
    let _aidl_version = self.cached_version.load(core::sync::atomic::Ordering::Relaxed);
    if _aidl_version != -1 { return Ok(_aidl_version); }
    let _aidl_data = self.build_parcel_getInterfaceVersion()?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getInterfaceVersion, _aidl_data, FLAG_PRIVATE_LOCAL);
    self.read_response_getInterfaceVersion(_aidl_reply)
  }
}
impl<P: binder::BinderAsyncPool> IRadioVoiceAsync<P> for BpRadioVoice {
  fn r#acceptCall<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_acceptCall(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#acceptCall, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_acceptCall(_arg_serial, _aidl_reply)
      }
    )
  }
  fn r#cancelPendingUssd<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_cancelPendingUssd(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#cancelPendingUssd, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_cancelPendingUssd(_arg_serial, _aidl_reply)
      }
    )
  }
  fn r#conference<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_conference(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#conference, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_conference(_arg_serial, _aidl_reply)
      }
    )
  }
  fn r#dial<'a, >(&'a self, _arg_serial: i32, _arg_dialInfo: &'a crate::mangled::_7_android_8_hardware_5_radio_5_voice_4_Dial) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_dial(_arg_serial, _arg_dialInfo) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#dial, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_dial(_arg_serial, _arg_dialInfo, _aidl_reply)
      }
    )
  }
  fn r#emergencyDial<'a, >(&'a self, _arg_serial: i32, _arg_dialInfo: &'a crate::mangled::_7_android_8_hardware_5_radio_5_voice_4_Dial, _arg_categories: i32, _arg_urns: &'a [alloc::string::String], _arg_routing: crate::mangled::_7_android_8_hardware_5_radio_5_voice_20_EmergencyCallRouting, _arg_hasKnownUserIntentEmergency: bool, _arg_isTesting: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_emergencyDial(_arg_serial, _arg_dialInfo, _arg_categories, _arg_urns, _arg_routing, _arg_hasKnownUserIntentEmergency, _arg_isTesting) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#emergencyDial, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_emergencyDial(_arg_serial, _arg_dialInfo, _arg_categories, _arg_urns, _arg_routing, _arg_hasKnownUserIntentEmergency, _arg_isTesting, _aidl_reply)
      }
    )
  }
  fn r#exitEmergencyCallbackMode<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_exitEmergencyCallbackMode(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#exitEmergencyCallbackMode, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_exitEmergencyCallbackMode(_arg_serial, _aidl_reply)
      }
    )
  }
  fn r#explicitCallTransfer<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_explicitCallTransfer(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#explicitCallTransfer, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_explicitCallTransfer(_arg_serial, _aidl_reply)
      }
    )
  }
  fn r#getCallForwardStatus<'a, >(&'a self, _arg_serial: i32, _arg_callInfo: &'a crate::mangled::_7_android_8_hardware_5_radio_5_voice_15_CallForwardInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getCallForwardStatus(_arg_serial, _arg_callInfo) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getCallForwardStatus, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getCallForwardStatus(_arg_serial, _arg_callInfo, _aidl_reply)
      }
    )
  }
  fn r#getCallWaiting<'a, >(&'a self, _arg_serial: i32, _arg_serviceClass: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getCallWaiting(_arg_serial, _arg_serviceClass) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getCallWaiting, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getCallWaiting(_arg_serial, _arg_serviceClass, _aidl_reply)
      }
    )
  }
  fn r#getClip<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getClip(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getClip, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getClip(_arg_serial, _aidl_reply)
      }
    )
  }
  fn r#getClir<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getClir(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getClir, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getClir(_arg_serial, _aidl_reply)
      }
    )
  }
  fn r#getCurrentCalls<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getCurrentCalls(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getCurrentCalls, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getCurrentCalls(_arg_serial, _aidl_reply)
      }
    )
  }
  fn r#getLastCallFailCause<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getLastCallFailCause(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getLastCallFailCause, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getLastCallFailCause(_arg_serial, _aidl_reply)
      }
    )
  }
  fn r#getMute<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getMute(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getMute, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getMute(_arg_serial, _aidl_reply)
      }
    )
  }
  fn r#getPreferredVoicePrivacy<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getPreferredVoicePrivacy(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getPreferredVoicePrivacy, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getPreferredVoicePrivacy(_arg_serial, _aidl_reply)
      }
    )
  }
  fn r#getTtyMode<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getTtyMode(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getTtyMode, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getTtyMode(_arg_serial, _aidl_reply)
      }
    )
  }
  fn r#handleStkCallSetupRequestFromSim<'a, >(&'a self, _arg_serial: i32, _arg_accept: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_handleStkCallSetupRequestFromSim(_arg_serial, _arg_accept) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#handleStkCallSetupRequestFromSim, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_handleStkCallSetupRequestFromSim(_arg_serial, _arg_accept, _aidl_reply)
      }
    )
  }
  fn r#hangup<'a, >(&'a self, _arg_serial: i32, _arg_gsmIndex: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_hangup(_arg_serial, _arg_gsmIndex) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#hangup, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_hangup(_arg_serial, _arg_gsmIndex, _aidl_reply)
      }
    )
  }
  fn r#hangupForegroundResumeBackground<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_hangupForegroundResumeBackground(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#hangupForegroundResumeBackground, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_hangupForegroundResumeBackground(_arg_serial, _aidl_reply)
      }
    )
  }
  fn r#hangupWaitingOrBackground<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_hangupWaitingOrBackground(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#hangupWaitingOrBackground, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_hangupWaitingOrBackground(_arg_serial, _aidl_reply)
      }
    )
  }
  fn r#isVoNrEnabled<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_isVoNrEnabled(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#isVoNrEnabled, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_isVoNrEnabled(_arg_serial, _aidl_reply)
      }
    )
  }
  fn r#rejectCall<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_rejectCall(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#rejectCall, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_rejectCall(_arg_serial, _aidl_reply)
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
  fn r#sendBurstDtmf<'a, >(&'a self, _arg_serial: i32, _arg_dtmf: &'a str, _arg_on: i32, _arg_off: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_sendBurstDtmf(_arg_serial, _arg_dtmf, _arg_on, _arg_off) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#sendBurstDtmf, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_sendBurstDtmf(_arg_serial, _arg_dtmf, _arg_on, _arg_off, _aidl_reply)
      }
    )
  }
  fn r#sendCdmaFeatureCode<'a, >(&'a self, _arg_serial: i32, _arg_featureCode: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_sendCdmaFeatureCode(_arg_serial, _arg_featureCode) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#sendCdmaFeatureCode, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_sendCdmaFeatureCode(_arg_serial, _arg_featureCode, _aidl_reply)
      }
    )
  }
  fn r#sendDtmf<'a, >(&'a self, _arg_serial: i32, _arg_s: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_sendDtmf(_arg_serial, _arg_s) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#sendDtmf, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_sendDtmf(_arg_serial, _arg_s, _aidl_reply)
      }
    )
  }
  fn r#sendUssd<'a, >(&'a self, _arg_serial: i32, _arg_ussd: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_sendUssd(_arg_serial, _arg_ussd) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#sendUssd, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_sendUssd(_arg_serial, _arg_ussd, _aidl_reply)
      }
    )
  }
  fn r#separateConnection<'a, >(&'a self, _arg_serial: i32, _arg_gsmIndex: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_separateConnection(_arg_serial, _arg_gsmIndex) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#separateConnection, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_separateConnection(_arg_serial, _arg_gsmIndex, _aidl_reply)
      }
    )
  }
  fn r#setCallForward<'a, >(&'a self, _arg_serial: i32, _arg_callInfo: &'a crate::mangled::_7_android_8_hardware_5_radio_5_voice_15_CallForwardInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setCallForward(_arg_serial, _arg_callInfo) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setCallForward, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setCallForward(_arg_serial, _arg_callInfo, _aidl_reply)
      }
    )
  }
  fn r#setCallWaiting<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool, _arg_serviceClass: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setCallWaiting(_arg_serial, _arg_enable, _arg_serviceClass) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setCallWaiting, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setCallWaiting(_arg_serial, _arg_enable, _arg_serviceClass, _aidl_reply)
      }
    )
  }
  fn r#setClir<'a, >(&'a self, _arg_serial: i32, _arg_status: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setClir(_arg_serial, _arg_status) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setClir, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setClir(_arg_serial, _arg_status, _aidl_reply)
      }
    )
  }
  fn r#setMute<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setMute(_arg_serial, _arg_enable) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setMute, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setMute(_arg_serial, _arg_enable, _aidl_reply)
      }
    )
  }
  fn r#setPreferredVoicePrivacy<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setPreferredVoicePrivacy(_arg_serial, _arg_enable) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setPreferredVoicePrivacy, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setPreferredVoicePrivacy(_arg_serial, _arg_enable, _aidl_reply)
      }
    )
  }
  fn r#setResponseFunctions<'a, >(&'a self, _arg_radioVoiceResponse: &'a binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_5_voice_19_IRadioVoiceResponse>, _arg_radioVoiceIndication: &'a binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_5_voice_21_IRadioVoiceIndication>) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setResponseFunctions(_arg_radioVoiceResponse, _arg_radioVoiceIndication) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setResponseFunctions, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setResponseFunctions(_arg_radioVoiceResponse, _arg_radioVoiceIndication, _aidl_reply)
      }
    )
  }
  fn r#setTtyMode<'a, >(&'a self, _arg_serial: i32, _arg_mode: crate::mangled::_7_android_8_hardware_5_radio_5_voice_7_TtyMode) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setTtyMode(_arg_serial, _arg_mode) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setTtyMode, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setTtyMode(_arg_serial, _arg_mode, _aidl_reply)
      }
    )
  }
  fn r#setVoNrEnabled<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setVoNrEnabled(_arg_serial, _arg_enable) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setVoNrEnabled, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setVoNrEnabled(_arg_serial, _arg_enable, _aidl_reply)
      }
    )
  }
  fn r#startDtmf<'a, >(&'a self, _arg_serial: i32, _arg_s: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_startDtmf(_arg_serial, _arg_s) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#startDtmf, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_startDtmf(_arg_serial, _arg_s, _aidl_reply)
      }
    )
  }
  fn r#stopDtmf<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_stopDtmf(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#stopDtmf, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_stopDtmf(_arg_serial, _aidl_reply)
      }
    )
  }
  fn r#switchWaitingOrHoldingAndActive<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_switchWaitingOrHoldingAndActive(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#switchWaitingOrHoldingAndActive, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_switchWaitingOrHoldingAndActive(_arg_serial, _aidl_reply)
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
impl IRadioVoice for binder::binder_impl::Binder<BnRadioVoice> {
  fn r#acceptCall<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#acceptCall(_arg_serial) }
  fn r#cancelPendingUssd<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#cancelPendingUssd(_arg_serial) }
  fn r#conference<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#conference(_arg_serial) }
  fn r#dial<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_dialInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_5_voice_4_Dial) -> binder::Result<()> { self.0.r#dial(_arg_serial, _arg_dialInfo) }
  fn r#emergencyDial<'a, 'l1, 'l2, >(&'a self, _arg_serial: i32, _arg_dialInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_5_voice_4_Dial, _arg_categories: i32, _arg_urns: &'l2 [alloc::string::String], _arg_routing: crate::mangled::_7_android_8_hardware_5_radio_5_voice_20_EmergencyCallRouting, _arg_hasKnownUserIntentEmergency: bool, _arg_isTesting: bool) -> binder::Result<()> { self.0.r#emergencyDial(_arg_serial, _arg_dialInfo, _arg_categories, _arg_urns, _arg_routing, _arg_hasKnownUserIntentEmergency, _arg_isTesting) }
  fn r#exitEmergencyCallbackMode<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#exitEmergencyCallbackMode(_arg_serial) }
  fn r#explicitCallTransfer<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#explicitCallTransfer(_arg_serial) }
  fn r#getCallForwardStatus<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_callInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_5_voice_15_CallForwardInfo) -> binder::Result<()> { self.0.r#getCallForwardStatus(_arg_serial, _arg_callInfo) }
  fn r#getCallWaiting<'a, >(&'a self, _arg_serial: i32, _arg_serviceClass: i32) -> binder::Result<()> { self.0.r#getCallWaiting(_arg_serial, _arg_serviceClass) }
  fn r#getClip<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#getClip(_arg_serial) }
  fn r#getClir<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#getClir(_arg_serial) }
  fn r#getCurrentCalls<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#getCurrentCalls(_arg_serial) }
  fn r#getLastCallFailCause<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#getLastCallFailCause(_arg_serial) }
  fn r#getMute<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#getMute(_arg_serial) }
  fn r#getPreferredVoicePrivacy<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#getPreferredVoicePrivacy(_arg_serial) }
  fn r#getTtyMode<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#getTtyMode(_arg_serial) }
  fn r#handleStkCallSetupRequestFromSim<'a, >(&'a self, _arg_serial: i32, _arg_accept: bool) -> binder::Result<()> { self.0.r#handleStkCallSetupRequestFromSim(_arg_serial, _arg_accept) }
  fn r#hangup<'a, >(&'a self, _arg_serial: i32, _arg_gsmIndex: i32) -> binder::Result<()> { self.0.r#hangup(_arg_serial, _arg_gsmIndex) }
  fn r#hangupForegroundResumeBackground<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#hangupForegroundResumeBackground(_arg_serial) }
  fn r#hangupWaitingOrBackground<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#hangupWaitingOrBackground(_arg_serial) }
  fn r#isVoNrEnabled<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#isVoNrEnabled(_arg_serial) }
  fn r#rejectCall<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#rejectCall(_arg_serial) }
  fn r#responseAcknowledgement<'a, >(&'a self) -> binder::Result<()> { self.0.r#responseAcknowledgement() }
  fn r#sendBurstDtmf<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_dtmf: &'l1 str, _arg_on: i32, _arg_off: i32) -> binder::Result<()> { self.0.r#sendBurstDtmf(_arg_serial, _arg_dtmf, _arg_on, _arg_off) }
  fn r#sendCdmaFeatureCode<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_featureCode: &'l1 str) -> binder::Result<()> { self.0.r#sendCdmaFeatureCode(_arg_serial, _arg_featureCode) }
  fn r#sendDtmf<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_s: &'l1 str) -> binder::Result<()> { self.0.r#sendDtmf(_arg_serial, _arg_s) }
  fn r#sendUssd<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_ussd: &'l1 str) -> binder::Result<()> { self.0.r#sendUssd(_arg_serial, _arg_ussd) }
  fn r#separateConnection<'a, >(&'a self, _arg_serial: i32, _arg_gsmIndex: i32) -> binder::Result<()> { self.0.r#separateConnection(_arg_serial, _arg_gsmIndex) }
  fn r#setCallForward<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_callInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_5_voice_15_CallForwardInfo) -> binder::Result<()> { self.0.r#setCallForward(_arg_serial, _arg_callInfo) }
  fn r#setCallWaiting<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool, _arg_serviceClass: i32) -> binder::Result<()> { self.0.r#setCallWaiting(_arg_serial, _arg_enable, _arg_serviceClass) }
  fn r#setClir<'a, >(&'a self, _arg_serial: i32, _arg_status: i32) -> binder::Result<()> { self.0.r#setClir(_arg_serial, _arg_status) }
  fn r#setMute<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::Result<()> { self.0.r#setMute(_arg_serial, _arg_enable) }
  fn r#setPreferredVoicePrivacy<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::Result<()> { self.0.r#setPreferredVoicePrivacy(_arg_serial, _arg_enable) }
  fn r#setResponseFunctions<'a, 'l1, 'l2, >(&'a self, _arg_radioVoiceResponse: &'l1 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_5_voice_19_IRadioVoiceResponse>, _arg_radioVoiceIndication: &'l2 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_5_voice_21_IRadioVoiceIndication>) -> binder::Result<()> { self.0.r#setResponseFunctions(_arg_radioVoiceResponse, _arg_radioVoiceIndication) }
  fn r#setTtyMode<'a, >(&'a self, _arg_serial: i32, _arg_mode: crate::mangled::_7_android_8_hardware_5_radio_5_voice_7_TtyMode) -> binder::Result<()> { self.0.r#setTtyMode(_arg_serial, _arg_mode) }
  fn r#setVoNrEnabled<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::Result<()> { self.0.r#setVoNrEnabled(_arg_serial, _arg_enable) }
  fn r#startDtmf<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_s: &'l1 str) -> binder::Result<()> { self.0.r#startDtmf(_arg_serial, _arg_s) }
  fn r#stopDtmf<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#stopDtmf(_arg_serial) }
  fn r#switchWaitingOrHoldingAndActive<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#switchWaitingOrHoldingAndActive(_arg_serial) }
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> { self.0.r#getInterfaceVersion() }
}
fn on_transact(_aidl_service: &dyn IRadioVoice, _aidl_code: binder::binder_impl::TransactionCode, _aidl_data: &binder::binder_impl::BorrowedParcel<'_>, _aidl_reply: &mut binder::binder_impl::BorrowedParcel<'_>) -> core::result::Result<(), binder::StatusCode> {
  match _aidl_code {
    transactions::r#acceptCall => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#acceptCall(_arg_serial);
      Ok(())
    }
    transactions::r#cancelPendingUssd => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#cancelPendingUssd(_arg_serial);
      Ok(())
    }
    transactions::r#conference => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#conference(_arg_serial);
      Ok(())
    }
    transactions::r#dial => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_dialInfo: crate::mangled::_7_android_8_hardware_5_radio_5_voice_4_Dial = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#dial(_arg_serial, &_arg_dialInfo);
      Ok(())
    }
    transactions::r#emergencyDial => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_dialInfo: crate::mangled::_7_android_8_hardware_5_radio_5_voice_4_Dial = _aidl_data.read()?;
      let _arg_categories: i32 = _aidl_data.read()?;
      let _arg_urns: alloc::vec::Vec<alloc::string::String> = _aidl_data.read()?;
      let _arg_routing: crate::mangled::_7_android_8_hardware_5_radio_5_voice_20_EmergencyCallRouting = _aidl_data.read()?;
      let _arg_hasKnownUserIntentEmergency: bool = _aidl_data.read()?;
      let _arg_isTesting: bool = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#emergencyDial(_arg_serial, &_arg_dialInfo, _arg_categories, &_arg_urns, _arg_routing, _arg_hasKnownUserIntentEmergency, _arg_isTesting);
      Ok(())
    }
    transactions::r#exitEmergencyCallbackMode => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#exitEmergencyCallbackMode(_arg_serial);
      Ok(())
    }
    transactions::r#explicitCallTransfer => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#explicitCallTransfer(_arg_serial);
      Ok(())
    }
    transactions::r#getCallForwardStatus => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_callInfo: crate::mangled::_7_android_8_hardware_5_radio_5_voice_15_CallForwardInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getCallForwardStatus(_arg_serial, &_arg_callInfo);
      Ok(())
    }
    transactions::r#getCallWaiting => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_serviceClass: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getCallWaiting(_arg_serial, _arg_serviceClass);
      Ok(())
    }
    transactions::r#getClip => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getClip(_arg_serial);
      Ok(())
    }
    transactions::r#getClir => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getClir(_arg_serial);
      Ok(())
    }
    transactions::r#getCurrentCalls => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getCurrentCalls(_arg_serial);
      Ok(())
    }
    transactions::r#getLastCallFailCause => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getLastCallFailCause(_arg_serial);
      Ok(())
    }
    transactions::r#getMute => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getMute(_arg_serial);
      Ok(())
    }
    transactions::r#getPreferredVoicePrivacy => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getPreferredVoicePrivacy(_arg_serial);
      Ok(())
    }
    transactions::r#getTtyMode => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getTtyMode(_arg_serial);
      Ok(())
    }
    transactions::r#handleStkCallSetupRequestFromSim => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_accept: bool = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#handleStkCallSetupRequestFromSim(_arg_serial, _arg_accept);
      Ok(())
    }
    transactions::r#hangup => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_gsmIndex: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#hangup(_arg_serial, _arg_gsmIndex);
      Ok(())
    }
    transactions::r#hangupForegroundResumeBackground => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#hangupForegroundResumeBackground(_arg_serial);
      Ok(())
    }
    transactions::r#hangupWaitingOrBackground => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#hangupWaitingOrBackground(_arg_serial);
      Ok(())
    }
    transactions::r#isVoNrEnabled => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#isVoNrEnabled(_arg_serial);
      Ok(())
    }
    transactions::r#rejectCall => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#rejectCall(_arg_serial);
      Ok(())
    }
    transactions::r#responseAcknowledgement => {
      let _aidl_return = _aidl_service.r#responseAcknowledgement();
      Ok(())
    }
    transactions::r#sendBurstDtmf => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_dtmf: alloc::string::String = _aidl_data.read()?;
      let _arg_on: i32 = _aidl_data.read()?;
      let _arg_off: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#sendBurstDtmf(_arg_serial, &_arg_dtmf, _arg_on, _arg_off);
      Ok(())
    }
    transactions::r#sendCdmaFeatureCode => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_featureCode: alloc::string::String = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#sendCdmaFeatureCode(_arg_serial, &_arg_featureCode);
      Ok(())
    }
    transactions::r#sendDtmf => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_s: alloc::string::String = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#sendDtmf(_arg_serial, &_arg_s);
      Ok(())
    }
    transactions::r#sendUssd => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_ussd: alloc::string::String = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#sendUssd(_arg_serial, &_arg_ussd);
      Ok(())
    }
    transactions::r#separateConnection => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_gsmIndex: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#separateConnection(_arg_serial, _arg_gsmIndex);
      Ok(())
    }
    transactions::r#setCallForward => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_callInfo: crate::mangled::_7_android_8_hardware_5_radio_5_voice_15_CallForwardInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setCallForward(_arg_serial, &_arg_callInfo);
      Ok(())
    }
    transactions::r#setCallWaiting => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_enable: bool = _aidl_data.read()?;
      let _arg_serviceClass: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setCallWaiting(_arg_serial, _arg_enable, _arg_serviceClass);
      Ok(())
    }
    transactions::r#setClir => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_status: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setClir(_arg_serial, _arg_status);
      Ok(())
    }
    transactions::r#setMute => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_enable: bool = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setMute(_arg_serial, _arg_enable);
      Ok(())
    }
    transactions::r#setPreferredVoicePrivacy => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_enable: bool = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setPreferredVoicePrivacy(_arg_serial, _arg_enable);
      Ok(())
    }
    transactions::r#setResponseFunctions => {
      let _arg_radioVoiceResponse: binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_5_voice_19_IRadioVoiceResponse> = _aidl_data.read()?;
      let _arg_radioVoiceIndication: binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_5_voice_21_IRadioVoiceIndication> = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setResponseFunctions(&_arg_radioVoiceResponse, &_arg_radioVoiceIndication);
      Ok(())
    }
    transactions::r#setTtyMode => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_mode: crate::mangled::_7_android_8_hardware_5_radio_5_voice_7_TtyMode = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setTtyMode(_arg_serial, _arg_mode);
      Ok(())
    }
    transactions::r#setVoNrEnabled => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_enable: bool = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setVoNrEnabled(_arg_serial, _arg_enable);
      Ok(())
    }
    transactions::r#startDtmf => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_s: alloc::string::String = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#startDtmf(_arg_serial, &_arg_s);
      Ok(())
    }
    transactions::r#stopDtmf => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#stopDtmf(_arg_serial);
      Ok(())
    }
    transactions::r#switchWaitingOrHoldingAndActive => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#switchWaitingOrHoldingAndActive(_arg_serial);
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
 pub use super::r#IRadioVoice as _7_android_8_hardware_5_radio_5_voice_11_IRadioVoice;
}
