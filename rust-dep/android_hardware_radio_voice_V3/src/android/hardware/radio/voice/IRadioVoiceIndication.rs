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
  IRadioVoiceIndication["android.hardware.radio.voice.IRadioVoiceIndication"] {
    native: BnRadioVoiceIndication(on_transact),
    proxy: BpRadioVoiceIndication {
      cached_version: core::sync::atomic::AtomicI32 = core::sync::atomic::AtomicI32::new(-1)
    },
    async: IRadioVoiceIndicationAsync(try_into_local_async),
    stability: binder::binder_impl::Stability::Vintf,
  }
}
pub trait IRadioVoiceIndication: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.voice.IRadioVoiceIndication" }
  fn r#callRing<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_isGsm: bool, _arg_record: &'l1 crate::mangled::_7_android_8_hardware_5_radio_5_voice_20_CdmaSignalInfoRecord) -> binder::Result<()>;
  fn r#callStateChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()>;
  fn r#cdmaCallWaiting<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_callWaitingRecord: &'l1 crate::mangled::_7_android_8_hardware_5_radio_5_voice_15_CdmaCallWaiting) -> binder::Result<()>;
  fn r#cdmaInfoRec<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_records: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_5_voice_21_CdmaInformationRecord]) -> binder::Result<()>;
  fn r#cdmaOtaProvisionStatus<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_status: crate::mangled::_7_android_8_hardware_5_radio_5_voice_22_CdmaOtaProvisionStatus) -> binder::Result<()>;
  fn r#currentEmergencyNumberList<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_emergencyNumberList: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_5_voice_15_EmergencyNumber]) -> binder::Result<()>;
  fn r#enterEmergencyCallbackMode<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()>;
  fn r#exitEmergencyCallbackMode<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()>;
  fn r#indicateRingbackTone<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_start: bool) -> binder::Result<()>;
  fn r#onSupplementaryServiceIndication<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_ss: &'l1 crate::mangled::_7_android_8_hardware_5_radio_5_voice_18_StkCcUnsolSsResult) -> binder::Result<()>;
  fn r#onUssd<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_modeType: crate::mangled::_7_android_8_hardware_5_radio_5_voice_12_UssdModeType, _arg_msg: &'l1 str) -> binder::Result<()>;
  fn r#resendIncallMute<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()>;
  fn r#srvccStateNotify<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_state: crate::mangled::_7_android_8_hardware_5_radio_5_voice_10_SrvccState) -> binder::Result<()>;
  fn r#stkCallControlAlphaNotify<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_alpha: &'l1 str) -> binder::Result<()>;
  fn r#stkCallSetup<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_timeout: i64) -> binder::Result<()>;
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> {
    Ok(VERSION)
  }
  fn try_as_async_server<'a>(&'a self) -> Option<&'a (dyn IRadioVoiceIndicationAsyncServer + Send + Sync)> {
    None
  }
}
pub trait IRadioVoiceIndicationAsync<P>: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.voice.IRadioVoiceIndication" }
  fn r#callRing<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_isGsm: bool, _arg_record: &'a crate::mangled::_7_android_8_hardware_5_radio_5_voice_20_CdmaSignalInfoRecord) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#callStateChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#cdmaCallWaiting<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_callWaitingRecord: &'a crate::mangled::_7_android_8_hardware_5_radio_5_voice_15_CdmaCallWaiting) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#cdmaInfoRec<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_records: &'a [crate::mangled::_7_android_8_hardware_5_radio_5_voice_21_CdmaInformationRecord]) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#cdmaOtaProvisionStatus<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_status: crate::mangled::_7_android_8_hardware_5_radio_5_voice_22_CdmaOtaProvisionStatus) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#currentEmergencyNumberList<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_emergencyNumberList: &'a [crate::mangled::_7_android_8_hardware_5_radio_5_voice_15_EmergencyNumber]) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#enterEmergencyCallbackMode<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#exitEmergencyCallbackMode<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#indicateRingbackTone<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_start: bool) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#onSupplementaryServiceIndication<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_ss: &'a crate::mangled::_7_android_8_hardware_5_radio_5_voice_18_StkCcUnsolSsResult) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#onUssd<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_modeType: crate::mangled::_7_android_8_hardware_5_radio_5_voice_12_UssdModeType, _arg_msg: &'a str) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#resendIncallMute<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#srvccStateNotify<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_state: crate::mangled::_7_android_8_hardware_5_radio_5_voice_10_SrvccState) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#stkCallControlAlphaNotify<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_alpha: &'a str) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#stkCallSetup<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_timeout: i64) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::BoxFuture<'a, binder::Result<i32>> {
    Box::pin(async move { Ok(VERSION) })
  }
}
#[::async_trait::async_trait]
pub trait IRadioVoiceIndicationAsyncServer: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.voice.IRadioVoiceIndication" }
  async fn r#callRing<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_isGsm: bool, _arg_record: &'l1 crate::mangled::_7_android_8_hardware_5_radio_5_voice_20_CdmaSignalInfoRecord) -> binder::Result<()>;
  async fn r#callStateChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()>;
  async fn r#cdmaCallWaiting<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_callWaitingRecord: &'l1 crate::mangled::_7_android_8_hardware_5_radio_5_voice_15_CdmaCallWaiting) -> binder::Result<()>;
  async fn r#cdmaInfoRec<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_records: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_5_voice_21_CdmaInformationRecord]) -> binder::Result<()>;
  async fn r#cdmaOtaProvisionStatus<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_status: crate::mangled::_7_android_8_hardware_5_radio_5_voice_22_CdmaOtaProvisionStatus) -> binder::Result<()>;
  async fn r#currentEmergencyNumberList<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_emergencyNumberList: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_5_voice_15_EmergencyNumber]) -> binder::Result<()>;
  async fn r#enterEmergencyCallbackMode<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()>;
  async fn r#exitEmergencyCallbackMode<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()>;
  async fn r#indicateRingbackTone<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_start: bool) -> binder::Result<()>;
  async fn r#onSupplementaryServiceIndication<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_ss: &'l1 crate::mangled::_7_android_8_hardware_5_radio_5_voice_18_StkCcUnsolSsResult) -> binder::Result<()>;
  async fn r#onUssd<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_modeType: crate::mangled::_7_android_8_hardware_5_radio_5_voice_12_UssdModeType, _arg_msg: &'l1 str) -> binder::Result<()>;
  async fn r#resendIncallMute<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()>;
  async fn r#srvccStateNotify<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_state: crate::mangled::_7_android_8_hardware_5_radio_5_voice_10_SrvccState) -> binder::Result<()>;
  async fn r#stkCallControlAlphaNotify<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_alpha: &'l1 str) -> binder::Result<()>;
  async fn r#stkCallSetup<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_timeout: i64) -> binder::Result<()>;
}
impl BnRadioVoiceIndication {
  /// Create a new async binder service.
  pub fn new_async_binder<T, R>(inner: T, rt: R, features: binder::BinderFeatures) -> binder::Strong<dyn IRadioVoiceIndication>
  where
    T: IRadioVoiceIndicationAsyncServer + binder::Interface + Send + Sync + 'static,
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
    impl<T, R> IRadioVoiceIndication for Wrapper<T, R>
    where
      T: IRadioVoiceIndicationAsyncServer + Send + Sync + 'static,
      R: binder::binder_impl::BinderAsyncRuntime + Send + Sync + 'static,
    {
      fn r#callRing<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_isGsm: bool, _arg_record: &'l1 crate::mangled::_7_android_8_hardware_5_radio_5_voice_20_CdmaSignalInfoRecord) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#callRing(_arg_type, _arg_isGsm, _arg_record))
      }
      fn r#callStateChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#callStateChanged(_arg_type))
      }
      fn r#cdmaCallWaiting<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_callWaitingRecord: &'l1 crate::mangled::_7_android_8_hardware_5_radio_5_voice_15_CdmaCallWaiting) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#cdmaCallWaiting(_arg_type, _arg_callWaitingRecord))
      }
      fn r#cdmaInfoRec<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_records: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_5_voice_21_CdmaInformationRecord]) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#cdmaInfoRec(_arg_type, _arg_records))
      }
      fn r#cdmaOtaProvisionStatus<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_status: crate::mangled::_7_android_8_hardware_5_radio_5_voice_22_CdmaOtaProvisionStatus) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#cdmaOtaProvisionStatus(_arg_type, _arg_status))
      }
      fn r#currentEmergencyNumberList<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_emergencyNumberList: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_5_voice_15_EmergencyNumber]) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#currentEmergencyNumberList(_arg_type, _arg_emergencyNumberList))
      }
      fn r#enterEmergencyCallbackMode<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#enterEmergencyCallbackMode(_arg_type))
      }
      fn r#exitEmergencyCallbackMode<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#exitEmergencyCallbackMode(_arg_type))
      }
      fn r#indicateRingbackTone<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_start: bool) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#indicateRingbackTone(_arg_type, _arg_start))
      }
      fn r#onSupplementaryServiceIndication<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_ss: &'l1 crate::mangled::_7_android_8_hardware_5_radio_5_voice_18_StkCcUnsolSsResult) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#onSupplementaryServiceIndication(_arg_type, _arg_ss))
      }
      fn r#onUssd<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_modeType: crate::mangled::_7_android_8_hardware_5_radio_5_voice_12_UssdModeType, _arg_msg: &'l1 str) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#onUssd(_arg_type, _arg_modeType, _arg_msg))
      }
      fn r#resendIncallMute<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#resendIncallMute(_arg_type))
      }
      fn r#srvccStateNotify<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_state: crate::mangled::_7_android_8_hardware_5_radio_5_voice_10_SrvccState) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#srvccStateNotify(_arg_type, _arg_state))
      }
      fn r#stkCallControlAlphaNotify<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_alpha: &'l1 str) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#stkCallControlAlphaNotify(_arg_type, _arg_alpha))
      }
      fn r#stkCallSetup<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_timeout: i64) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#stkCallSetup(_arg_type, _arg_timeout))
      }
      fn try_as_async_server(&self) -> Option<&(dyn IRadioVoiceIndicationAsyncServer + Send + Sync)> {
        Some(&self._inner)
      }
    }
    let wrapped = Wrapper { _inner: inner, _rt: rt };
    Self::new_binder(wrapped, features)
  }
  pub fn try_into_local_async<P: binder::BinderAsyncPool + 'static>(_native: binder::binder_impl::Binder<Self>) -> Option<binder::Strong<dyn IRadioVoiceIndicationAsync<P>>> {
    struct Wrapper {
      _native: binder::binder_impl::Binder<BnRadioVoiceIndication>
    }
    impl binder::Interface for Wrapper {}
    impl<P: binder::BinderAsyncPool> IRadioVoiceIndicationAsync<P> for Wrapper {
      fn r#callRing<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_isGsm: bool, _arg_record: &'a crate::mangled::_7_android_8_hardware_5_radio_5_voice_20_CdmaSignalInfoRecord) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#callRing(_arg_type, _arg_isGsm, _arg_record))
      }
      fn r#callStateChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#callStateChanged(_arg_type))
      }
      fn r#cdmaCallWaiting<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_callWaitingRecord: &'a crate::mangled::_7_android_8_hardware_5_radio_5_voice_15_CdmaCallWaiting) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#cdmaCallWaiting(_arg_type, _arg_callWaitingRecord))
      }
      fn r#cdmaInfoRec<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_records: &'a [crate::mangled::_7_android_8_hardware_5_radio_5_voice_21_CdmaInformationRecord]) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#cdmaInfoRec(_arg_type, _arg_records))
      }
      fn r#cdmaOtaProvisionStatus<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_status: crate::mangled::_7_android_8_hardware_5_radio_5_voice_22_CdmaOtaProvisionStatus) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#cdmaOtaProvisionStatus(_arg_type, _arg_status))
      }
      fn r#currentEmergencyNumberList<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_emergencyNumberList: &'a [crate::mangled::_7_android_8_hardware_5_radio_5_voice_15_EmergencyNumber]) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#currentEmergencyNumberList(_arg_type, _arg_emergencyNumberList))
      }
      fn r#enterEmergencyCallbackMode<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#enterEmergencyCallbackMode(_arg_type))
      }
      fn r#exitEmergencyCallbackMode<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#exitEmergencyCallbackMode(_arg_type))
      }
      fn r#indicateRingbackTone<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_start: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#indicateRingbackTone(_arg_type, _arg_start))
      }
      fn r#onSupplementaryServiceIndication<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_ss: &'a crate::mangled::_7_android_8_hardware_5_radio_5_voice_18_StkCcUnsolSsResult) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#onSupplementaryServiceIndication(_arg_type, _arg_ss))
      }
      fn r#onUssd<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_modeType: crate::mangled::_7_android_8_hardware_5_radio_5_voice_12_UssdModeType, _arg_msg: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#onUssd(_arg_type, _arg_modeType, _arg_msg))
      }
      fn r#resendIncallMute<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#resendIncallMute(_arg_type))
      }
      fn r#srvccStateNotify<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_state: crate::mangled::_7_android_8_hardware_5_radio_5_voice_10_SrvccState) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#srvccStateNotify(_arg_type, _arg_state))
      }
      fn r#stkCallControlAlphaNotify<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_alpha: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#stkCallControlAlphaNotify(_arg_type, _arg_alpha))
      }
      fn r#stkCallSetup<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_timeout: i64) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#stkCallSetup(_arg_type, _arg_timeout))
      }
    }
    if _native.try_as_async_server().is_some() {
      Some(binder::Strong::new(Box::new(Wrapper { _native }) as Box<dyn IRadioVoiceIndicationAsync<P>>))
    } else {
      None
    }
  }
}
pub mod transactions {
  pub const r#callRing: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 0;
  pub const r#callStateChanged: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 1;
  pub const r#cdmaCallWaiting: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 2;
  pub const r#cdmaInfoRec: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 3;
  pub const r#cdmaOtaProvisionStatus: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 4;
  pub const r#currentEmergencyNumberList: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 5;
  pub const r#enterEmergencyCallbackMode: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 6;
  pub const r#exitEmergencyCallbackMode: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 7;
  pub const r#indicateRingbackTone: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 8;
  pub const r#onSupplementaryServiceIndication: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 9;
  pub const r#onUssd: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 10;
  pub const r#resendIncallMute: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 11;
  pub const r#srvccStateNotify: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 12;
  pub const r#stkCallControlAlphaNotify: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 13;
  pub const r#stkCallSetup: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 14;
  pub const r#getInterfaceVersion: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 16777214;
}
pub const VERSION: i32 = 3;
impl BpRadioVoiceIndication {
  fn build_parcel_callRing(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_isGsm: bool, _arg_record: &crate::mangled::_7_android_8_hardware_5_radio_5_voice_20_CdmaSignalInfoRecord) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_type)?;
    aidl_data.write(&_arg_isGsm)?;
    aidl_data.write(_arg_record)?;
    Ok(aidl_data)
  }
  fn read_response_callRing(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_isGsm: bool, _arg_record: &crate::mangled::_7_android_8_hardware_5_radio_5_voice_20_CdmaSignalInfoRecord, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_callStateChanged(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_type)?;
    Ok(aidl_data)
  }
  fn read_response_callStateChanged(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_cdmaCallWaiting(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_callWaitingRecord: &crate::mangled::_7_android_8_hardware_5_radio_5_voice_15_CdmaCallWaiting) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_type)?;
    aidl_data.write(_arg_callWaitingRecord)?;
    Ok(aidl_data)
  }
  fn read_response_cdmaCallWaiting(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_callWaitingRecord: &crate::mangled::_7_android_8_hardware_5_radio_5_voice_15_CdmaCallWaiting, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_cdmaInfoRec(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_records: &[crate::mangled::_7_android_8_hardware_5_radio_5_voice_21_CdmaInformationRecord]) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_type)?;
    aidl_data.write(_arg_records)?;
    Ok(aidl_data)
  }
  fn read_response_cdmaInfoRec(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_records: &[crate::mangled::_7_android_8_hardware_5_radio_5_voice_21_CdmaInformationRecord], _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_cdmaOtaProvisionStatus(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_status: crate::mangled::_7_android_8_hardware_5_radio_5_voice_22_CdmaOtaProvisionStatus) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_type)?;
    aidl_data.write(&_arg_status)?;
    Ok(aidl_data)
  }
  fn read_response_cdmaOtaProvisionStatus(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_status: crate::mangled::_7_android_8_hardware_5_radio_5_voice_22_CdmaOtaProvisionStatus, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_currentEmergencyNumberList(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_emergencyNumberList: &[crate::mangled::_7_android_8_hardware_5_radio_5_voice_15_EmergencyNumber]) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_type)?;
    aidl_data.write(_arg_emergencyNumberList)?;
    Ok(aidl_data)
  }
  fn read_response_currentEmergencyNumberList(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_emergencyNumberList: &[crate::mangled::_7_android_8_hardware_5_radio_5_voice_15_EmergencyNumber], _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_enterEmergencyCallbackMode(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_type)?;
    Ok(aidl_data)
  }
  fn read_response_enterEmergencyCallbackMode(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_exitEmergencyCallbackMode(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_type)?;
    Ok(aidl_data)
  }
  fn read_response_exitEmergencyCallbackMode(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_indicateRingbackTone(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_start: bool) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_type)?;
    aidl_data.write(&_arg_start)?;
    Ok(aidl_data)
  }
  fn read_response_indicateRingbackTone(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_start: bool, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_onSupplementaryServiceIndication(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_ss: &crate::mangled::_7_android_8_hardware_5_radio_5_voice_18_StkCcUnsolSsResult) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_type)?;
    aidl_data.write(_arg_ss)?;
    Ok(aidl_data)
  }
  fn read_response_onSupplementaryServiceIndication(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_ss: &crate::mangled::_7_android_8_hardware_5_radio_5_voice_18_StkCcUnsolSsResult, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_onUssd(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_modeType: crate::mangled::_7_android_8_hardware_5_radio_5_voice_12_UssdModeType, _arg_msg: &str) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_type)?;
    aidl_data.write(&_arg_modeType)?;
    aidl_data.write(_arg_msg)?;
    Ok(aidl_data)
  }
  fn read_response_onUssd(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_modeType: crate::mangled::_7_android_8_hardware_5_radio_5_voice_12_UssdModeType, _arg_msg: &str, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_resendIncallMute(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_type)?;
    Ok(aidl_data)
  }
  fn read_response_resendIncallMute(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_srvccStateNotify(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_state: crate::mangled::_7_android_8_hardware_5_radio_5_voice_10_SrvccState) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_type)?;
    aidl_data.write(&_arg_state)?;
    Ok(aidl_data)
  }
  fn read_response_srvccStateNotify(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_state: crate::mangled::_7_android_8_hardware_5_radio_5_voice_10_SrvccState, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_stkCallControlAlphaNotify(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_alpha: &str) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_type)?;
    aidl_data.write(_arg_alpha)?;
    Ok(aidl_data)
  }
  fn read_response_stkCallControlAlphaNotify(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_alpha: &str, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_stkCallSetup(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_timeout: i64) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_type)?;
    aidl_data.write(&_arg_timeout)?;
    Ok(aidl_data)
  }
  fn read_response_stkCallSetup(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_timeout: i64, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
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
impl IRadioVoiceIndication for BpRadioVoiceIndication {
  fn r#callRing<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_isGsm: bool, _arg_record: &'l1 crate::mangled::_7_android_8_hardware_5_radio_5_voice_20_CdmaSignalInfoRecord) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_callRing(_arg_type, _arg_isGsm, _arg_record)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#callRing, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_callRing(_arg_type, _arg_isGsm, _arg_record, _aidl_reply)
  }
  fn r#callStateChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_callStateChanged(_arg_type)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#callStateChanged, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_callStateChanged(_arg_type, _aidl_reply)
  }
  fn r#cdmaCallWaiting<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_callWaitingRecord: &'l1 crate::mangled::_7_android_8_hardware_5_radio_5_voice_15_CdmaCallWaiting) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_cdmaCallWaiting(_arg_type, _arg_callWaitingRecord)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#cdmaCallWaiting, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_cdmaCallWaiting(_arg_type, _arg_callWaitingRecord, _aidl_reply)
  }
  fn r#cdmaInfoRec<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_records: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_5_voice_21_CdmaInformationRecord]) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_cdmaInfoRec(_arg_type, _arg_records)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#cdmaInfoRec, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_cdmaInfoRec(_arg_type, _arg_records, _aidl_reply)
  }
  fn r#cdmaOtaProvisionStatus<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_status: crate::mangled::_7_android_8_hardware_5_radio_5_voice_22_CdmaOtaProvisionStatus) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_cdmaOtaProvisionStatus(_arg_type, _arg_status)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#cdmaOtaProvisionStatus, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_cdmaOtaProvisionStatus(_arg_type, _arg_status, _aidl_reply)
  }
  fn r#currentEmergencyNumberList<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_emergencyNumberList: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_5_voice_15_EmergencyNumber]) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_currentEmergencyNumberList(_arg_type, _arg_emergencyNumberList)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#currentEmergencyNumberList, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_currentEmergencyNumberList(_arg_type, _arg_emergencyNumberList, _aidl_reply)
  }
  fn r#enterEmergencyCallbackMode<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_enterEmergencyCallbackMode(_arg_type)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#enterEmergencyCallbackMode, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_enterEmergencyCallbackMode(_arg_type, _aidl_reply)
  }
  fn r#exitEmergencyCallbackMode<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_exitEmergencyCallbackMode(_arg_type)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#exitEmergencyCallbackMode, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_exitEmergencyCallbackMode(_arg_type, _aidl_reply)
  }
  fn r#indicateRingbackTone<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_start: bool) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_indicateRingbackTone(_arg_type, _arg_start)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#indicateRingbackTone, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_indicateRingbackTone(_arg_type, _arg_start, _aidl_reply)
  }
  fn r#onSupplementaryServiceIndication<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_ss: &'l1 crate::mangled::_7_android_8_hardware_5_radio_5_voice_18_StkCcUnsolSsResult) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_onSupplementaryServiceIndication(_arg_type, _arg_ss)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#onSupplementaryServiceIndication, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_onSupplementaryServiceIndication(_arg_type, _arg_ss, _aidl_reply)
  }
  fn r#onUssd<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_modeType: crate::mangled::_7_android_8_hardware_5_radio_5_voice_12_UssdModeType, _arg_msg: &'l1 str) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_onUssd(_arg_type, _arg_modeType, _arg_msg)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#onUssd, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_onUssd(_arg_type, _arg_modeType, _arg_msg, _aidl_reply)
  }
  fn r#resendIncallMute<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_resendIncallMute(_arg_type)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#resendIncallMute, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_resendIncallMute(_arg_type, _aidl_reply)
  }
  fn r#srvccStateNotify<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_state: crate::mangled::_7_android_8_hardware_5_radio_5_voice_10_SrvccState) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_srvccStateNotify(_arg_type, _arg_state)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#srvccStateNotify, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_srvccStateNotify(_arg_type, _arg_state, _aidl_reply)
  }
  fn r#stkCallControlAlphaNotify<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_alpha: &'l1 str) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_stkCallControlAlphaNotify(_arg_type, _arg_alpha)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#stkCallControlAlphaNotify, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_stkCallControlAlphaNotify(_arg_type, _arg_alpha, _aidl_reply)
  }
  fn r#stkCallSetup<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_timeout: i64) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_stkCallSetup(_arg_type, _arg_timeout)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#stkCallSetup, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_stkCallSetup(_arg_type, _arg_timeout, _aidl_reply)
  }
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> {
    let _aidl_version = self.cached_version.load(core::sync::atomic::Ordering::Relaxed);
    if _aidl_version != -1 { return Ok(_aidl_version); }
    let _aidl_data = self.build_parcel_getInterfaceVersion()?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getInterfaceVersion, _aidl_data, FLAG_PRIVATE_LOCAL);
    self.read_response_getInterfaceVersion(_aidl_reply)
  }
}
impl<P: binder::BinderAsyncPool> IRadioVoiceIndicationAsync<P> for BpRadioVoiceIndication {
  fn r#callRing<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_isGsm: bool, _arg_record: &'a crate::mangled::_7_android_8_hardware_5_radio_5_voice_20_CdmaSignalInfoRecord) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_callRing(_arg_type, _arg_isGsm, _arg_record) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#callRing, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_callRing(_arg_type, _arg_isGsm, _arg_record, _aidl_reply)
      }
    )
  }
  fn r#callStateChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_callStateChanged(_arg_type) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#callStateChanged, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_callStateChanged(_arg_type, _aidl_reply)
      }
    )
  }
  fn r#cdmaCallWaiting<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_callWaitingRecord: &'a crate::mangled::_7_android_8_hardware_5_radio_5_voice_15_CdmaCallWaiting) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_cdmaCallWaiting(_arg_type, _arg_callWaitingRecord) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#cdmaCallWaiting, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_cdmaCallWaiting(_arg_type, _arg_callWaitingRecord, _aidl_reply)
      }
    )
  }
  fn r#cdmaInfoRec<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_records: &'a [crate::mangled::_7_android_8_hardware_5_radio_5_voice_21_CdmaInformationRecord]) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_cdmaInfoRec(_arg_type, _arg_records) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#cdmaInfoRec, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_cdmaInfoRec(_arg_type, _arg_records, _aidl_reply)
      }
    )
  }
  fn r#cdmaOtaProvisionStatus<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_status: crate::mangled::_7_android_8_hardware_5_radio_5_voice_22_CdmaOtaProvisionStatus) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_cdmaOtaProvisionStatus(_arg_type, _arg_status) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#cdmaOtaProvisionStatus, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_cdmaOtaProvisionStatus(_arg_type, _arg_status, _aidl_reply)
      }
    )
  }
  fn r#currentEmergencyNumberList<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_emergencyNumberList: &'a [crate::mangled::_7_android_8_hardware_5_radio_5_voice_15_EmergencyNumber]) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_currentEmergencyNumberList(_arg_type, _arg_emergencyNumberList) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#currentEmergencyNumberList, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_currentEmergencyNumberList(_arg_type, _arg_emergencyNumberList, _aidl_reply)
      }
    )
  }
  fn r#enterEmergencyCallbackMode<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_enterEmergencyCallbackMode(_arg_type) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#enterEmergencyCallbackMode, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_enterEmergencyCallbackMode(_arg_type, _aidl_reply)
      }
    )
  }
  fn r#exitEmergencyCallbackMode<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_exitEmergencyCallbackMode(_arg_type) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#exitEmergencyCallbackMode, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_exitEmergencyCallbackMode(_arg_type, _aidl_reply)
      }
    )
  }
  fn r#indicateRingbackTone<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_start: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_indicateRingbackTone(_arg_type, _arg_start) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#indicateRingbackTone, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_indicateRingbackTone(_arg_type, _arg_start, _aidl_reply)
      }
    )
  }
  fn r#onSupplementaryServiceIndication<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_ss: &'a crate::mangled::_7_android_8_hardware_5_radio_5_voice_18_StkCcUnsolSsResult) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_onSupplementaryServiceIndication(_arg_type, _arg_ss) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#onSupplementaryServiceIndication, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_onSupplementaryServiceIndication(_arg_type, _arg_ss, _aidl_reply)
      }
    )
  }
  fn r#onUssd<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_modeType: crate::mangled::_7_android_8_hardware_5_radio_5_voice_12_UssdModeType, _arg_msg: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_onUssd(_arg_type, _arg_modeType, _arg_msg) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#onUssd, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_onUssd(_arg_type, _arg_modeType, _arg_msg, _aidl_reply)
      }
    )
  }
  fn r#resendIncallMute<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_resendIncallMute(_arg_type) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#resendIncallMute, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_resendIncallMute(_arg_type, _aidl_reply)
      }
    )
  }
  fn r#srvccStateNotify<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_state: crate::mangled::_7_android_8_hardware_5_radio_5_voice_10_SrvccState) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_srvccStateNotify(_arg_type, _arg_state) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#srvccStateNotify, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_srvccStateNotify(_arg_type, _arg_state, _aidl_reply)
      }
    )
  }
  fn r#stkCallControlAlphaNotify<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_alpha: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_stkCallControlAlphaNotify(_arg_type, _arg_alpha) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#stkCallControlAlphaNotify, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_stkCallControlAlphaNotify(_arg_type, _arg_alpha, _aidl_reply)
      }
    )
  }
  fn r#stkCallSetup<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_timeout: i64) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_stkCallSetup(_arg_type, _arg_timeout) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#stkCallSetup, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_stkCallSetup(_arg_type, _arg_timeout, _aidl_reply)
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
impl IRadioVoiceIndication for binder::binder_impl::Binder<BnRadioVoiceIndication> {
  fn r#callRing<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_isGsm: bool, _arg_record: &'l1 crate::mangled::_7_android_8_hardware_5_radio_5_voice_20_CdmaSignalInfoRecord) -> binder::Result<()> { self.0.r#callRing(_arg_type, _arg_isGsm, _arg_record) }
  fn r#callStateChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()> { self.0.r#callStateChanged(_arg_type) }
  fn r#cdmaCallWaiting<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_callWaitingRecord: &'l1 crate::mangled::_7_android_8_hardware_5_radio_5_voice_15_CdmaCallWaiting) -> binder::Result<()> { self.0.r#cdmaCallWaiting(_arg_type, _arg_callWaitingRecord) }
  fn r#cdmaInfoRec<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_records: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_5_voice_21_CdmaInformationRecord]) -> binder::Result<()> { self.0.r#cdmaInfoRec(_arg_type, _arg_records) }
  fn r#cdmaOtaProvisionStatus<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_status: crate::mangled::_7_android_8_hardware_5_radio_5_voice_22_CdmaOtaProvisionStatus) -> binder::Result<()> { self.0.r#cdmaOtaProvisionStatus(_arg_type, _arg_status) }
  fn r#currentEmergencyNumberList<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_emergencyNumberList: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_5_voice_15_EmergencyNumber]) -> binder::Result<()> { self.0.r#currentEmergencyNumberList(_arg_type, _arg_emergencyNumberList) }
  fn r#enterEmergencyCallbackMode<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()> { self.0.r#enterEmergencyCallbackMode(_arg_type) }
  fn r#exitEmergencyCallbackMode<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()> { self.0.r#exitEmergencyCallbackMode(_arg_type) }
  fn r#indicateRingbackTone<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_start: bool) -> binder::Result<()> { self.0.r#indicateRingbackTone(_arg_type, _arg_start) }
  fn r#onSupplementaryServiceIndication<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_ss: &'l1 crate::mangled::_7_android_8_hardware_5_radio_5_voice_18_StkCcUnsolSsResult) -> binder::Result<()> { self.0.r#onSupplementaryServiceIndication(_arg_type, _arg_ss) }
  fn r#onUssd<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_modeType: crate::mangled::_7_android_8_hardware_5_radio_5_voice_12_UssdModeType, _arg_msg: &'l1 str) -> binder::Result<()> { self.0.r#onUssd(_arg_type, _arg_modeType, _arg_msg) }
  fn r#resendIncallMute<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()> { self.0.r#resendIncallMute(_arg_type) }
  fn r#srvccStateNotify<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_state: crate::mangled::_7_android_8_hardware_5_radio_5_voice_10_SrvccState) -> binder::Result<()> { self.0.r#srvccStateNotify(_arg_type, _arg_state) }
  fn r#stkCallControlAlphaNotify<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_alpha: &'l1 str) -> binder::Result<()> { self.0.r#stkCallControlAlphaNotify(_arg_type, _arg_alpha) }
  fn r#stkCallSetup<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_timeout: i64) -> binder::Result<()> { self.0.r#stkCallSetup(_arg_type, _arg_timeout) }
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> { self.0.r#getInterfaceVersion() }
}
fn on_transact(_aidl_service: &dyn IRadioVoiceIndication, _aidl_code: binder::binder_impl::TransactionCode, _aidl_data: &binder::binder_impl::BorrowedParcel<'_>, _aidl_reply: &mut binder::binder_impl::BorrowedParcel<'_>) -> core::result::Result<(), binder::StatusCode> {
  match _aidl_code {
    transactions::r#callRing => {
      let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
      let _arg_isGsm: bool = _aidl_data.read()?;
      let _arg_record: crate::mangled::_7_android_8_hardware_5_radio_5_voice_20_CdmaSignalInfoRecord = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#callRing(_arg_type, _arg_isGsm, &_arg_record);
      Ok(())
    }
    transactions::r#callStateChanged => {
      let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#callStateChanged(_arg_type);
      Ok(())
    }
    transactions::r#cdmaCallWaiting => {
      let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
      let _arg_callWaitingRecord: crate::mangled::_7_android_8_hardware_5_radio_5_voice_15_CdmaCallWaiting = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#cdmaCallWaiting(_arg_type, &_arg_callWaitingRecord);
      Ok(())
    }
    transactions::r#cdmaInfoRec => {
      let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
      let _arg_records: alloc::vec::Vec<crate::mangled::_7_android_8_hardware_5_radio_5_voice_21_CdmaInformationRecord> = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#cdmaInfoRec(_arg_type, &_arg_records);
      Ok(())
    }
    transactions::r#cdmaOtaProvisionStatus => {
      let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
      let _arg_status: crate::mangled::_7_android_8_hardware_5_radio_5_voice_22_CdmaOtaProvisionStatus = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#cdmaOtaProvisionStatus(_arg_type, _arg_status);
      Ok(())
    }
    transactions::r#currentEmergencyNumberList => {
      let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
      let _arg_emergencyNumberList: alloc::vec::Vec<crate::mangled::_7_android_8_hardware_5_radio_5_voice_15_EmergencyNumber> = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#currentEmergencyNumberList(_arg_type, &_arg_emergencyNumberList);
      Ok(())
    }
    transactions::r#enterEmergencyCallbackMode => {
      let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#enterEmergencyCallbackMode(_arg_type);
      Ok(())
    }
    transactions::r#exitEmergencyCallbackMode => {
      let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#exitEmergencyCallbackMode(_arg_type);
      Ok(())
    }
    transactions::r#indicateRingbackTone => {
      let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
      let _arg_start: bool = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#indicateRingbackTone(_arg_type, _arg_start);
      Ok(())
    }
    transactions::r#onSupplementaryServiceIndication => {
      let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
      let _arg_ss: crate::mangled::_7_android_8_hardware_5_radio_5_voice_18_StkCcUnsolSsResult = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#onSupplementaryServiceIndication(_arg_type, &_arg_ss);
      Ok(())
    }
    transactions::r#onUssd => {
      let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
      let _arg_modeType: crate::mangled::_7_android_8_hardware_5_radio_5_voice_12_UssdModeType = _aidl_data.read()?;
      let _arg_msg: alloc::string::String = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#onUssd(_arg_type, _arg_modeType, &_arg_msg);
      Ok(())
    }
    transactions::r#resendIncallMute => {
      let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#resendIncallMute(_arg_type);
      Ok(())
    }
    transactions::r#srvccStateNotify => {
      let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
      let _arg_state: crate::mangled::_7_android_8_hardware_5_radio_5_voice_10_SrvccState = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#srvccStateNotify(_arg_type, _arg_state);
      Ok(())
    }
    transactions::r#stkCallControlAlphaNotify => {
      let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
      let _arg_alpha: alloc::string::String = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#stkCallControlAlphaNotify(_arg_type, &_arg_alpha);
      Ok(())
    }
    transactions::r#stkCallSetup => {
      let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
      let _arg_timeout: i64 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#stkCallSetup(_arg_type, _arg_timeout);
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
 pub use super::r#IRadioVoiceIndication as _7_android_8_hardware_5_radio_5_voice_21_IRadioVoiceIndication;
}
