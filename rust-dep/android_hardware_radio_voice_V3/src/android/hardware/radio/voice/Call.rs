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
use alloc::boxed::Box;
#[derive(Debug)]
pub struct r#Call {
  pub r#state: i32,
  pub r#index: i32,
  pub r#toa: i32,
  pub r#isMpty: bool,
  pub r#isMT: bool,
  pub r#als: i8,
  pub r#isVoice: bool,
  pub r#isVoicePrivacy: bool,
  pub r#number: alloc::string::String,
  pub r#numberPresentation: i32,
  pub r#name: alloc::string::String,
  pub r#namePresentation: i32,
  pub r#uusInfo: alloc::vec::Vec<crate::mangled::_7_android_8_hardware_5_radio_5_voice_7_UusInfo>,
  pub r#audioQuality: crate::mangled::_7_android_8_hardware_5_radio_5_voice_12_AudioQuality,
  pub r#forwardedNumber: alloc::string::String,
}
pub const r#PRESENTATION_ALLOWED: i32 = 0;
pub const r#PRESENTATION_RESTRICTED: i32 = 1;
pub const r#PRESENTATION_UNKNOWN: i32 = 2;
pub const r#PRESENTATION_PAYPHONE: i32 = 3;
pub const r#STATE_ACTIVE: i32 = 0;
pub const r#STATE_HOLDING: i32 = 1;
pub const r#STATE_DIALING: i32 = 2;
pub const r#STATE_ALERTING: i32 = 3;
pub const r#STATE_INCOMING: i32 = 4;
pub const r#STATE_WAITING: i32 = 5;
impl Default for r#Call {
  fn default() -> Self {
    Self {
      r#state: 0,
      r#index: 0,
      r#toa: 0,
      r#isMpty: false,
      r#isMT: false,
      r#als: 0,
      r#isVoice: false,
      r#isVoicePrivacy: false,
      r#number: Default::default(),
      r#numberPresentation: 0,
      r#name: Default::default(),
      r#namePresentation: 0,
      r#uusInfo: Default::default(),
      r#audioQuality: Default::default(),
      r#forwardedNumber: Default::default(),
    }
  }
}
impl binder::Parcelable for r#Call {
  fn write_to_parcel(&self, parcel: &mut binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
    parcel.sized_write(|subparcel| {
      subparcel.write(&self.r#state)?;
      subparcel.write(&self.r#index)?;
      subparcel.write(&self.r#toa)?;
      subparcel.write(&self.r#isMpty)?;
      subparcel.write(&self.r#isMT)?;
      subparcel.write(&self.r#als)?;
      subparcel.write(&self.r#isVoice)?;
      subparcel.write(&self.r#isVoicePrivacy)?;
      subparcel.write(&self.r#number)?;
      subparcel.write(&self.r#numberPresentation)?;
      subparcel.write(&self.r#name)?;
      subparcel.write(&self.r#namePresentation)?;
      subparcel.write(&self.r#uusInfo)?;
      subparcel.write(&self.r#audioQuality)?;
      subparcel.write(&self.r#forwardedNumber)?;
      Ok(())
    })
  }
  fn read_from_parcel(&mut self, parcel: &binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
    parcel.sized_read(|subparcel| {
      if subparcel.has_more_data() {
        self.r#state = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#index = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#toa = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#isMpty = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#isMT = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#als = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#isVoice = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#isVoicePrivacy = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#number = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#numberPresentation = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#name = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#namePresentation = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#uusInfo = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#audioQuality = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#forwardedNumber = subparcel.read()?;
      }
      Ok(())
    })
  }
}
binder::impl_serialize_for_parcelable!(r#Call);
binder::impl_deserialize_for_parcelable!(r#Call);
impl binder::binder_impl::ParcelableMetadata for r#Call {
  fn get_descriptor() -> &'static str { "android.hardware.radio.voice.Call" }
  fn get_stability(&self) -> binder::binder_impl::Stability { binder::binder_impl::Stability::Vintf }
}
pub(crate) mod mangled {
 pub use super::r#Call as _7_android_8_hardware_5_radio_5_voice_4_Call;
}
