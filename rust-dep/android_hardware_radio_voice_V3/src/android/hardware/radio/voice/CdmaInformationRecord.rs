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
pub struct r#CdmaInformationRecord {
  pub r#name: i32,
  pub r#display: alloc::vec::Vec<crate::mangled::_7_android_8_hardware_5_radio_5_voice_21_CdmaDisplayInfoRecord>,
  pub r#number: alloc::vec::Vec<crate::mangled::_7_android_8_hardware_5_radio_5_voice_20_CdmaNumberInfoRecord>,
  pub r#signal: alloc::vec::Vec<crate::mangled::_7_android_8_hardware_5_radio_5_voice_20_CdmaSignalInfoRecord>,
  pub r#redir: alloc::vec::Vec<crate::mangled::_7_android_8_hardware_5_radio_5_voice_31_CdmaRedirectingNumberInfoRecord>,
  pub r#lineCtrl: alloc::vec::Vec<crate::mangled::_7_android_8_hardware_5_radio_5_voice_25_CdmaLineControlInfoRecord>,
  pub r#clir: alloc::vec::Vec<crate::mangled::_7_android_8_hardware_5_radio_5_voice_21_CdmaT53ClirInfoRecord>,
  pub r#audioCtrl: alloc::vec::Vec<crate::mangled::_7_android_8_hardware_5_radio_5_voice_29_CdmaT53AudioControlInfoRecord>,
}
pub const r#CDMA_MAX_NUMBER_OF_INFO_RECS: i32 = 10;
pub const r#NAME_DISPLAY: i32 = 0;
pub const r#NAME_CALLED_PARTY_NUMBER: i32 = 1;
pub const r#NAME_CALLING_PARTY_NUMBER: i32 = 2;
pub const r#NAME_CONNECTED_NUMBER: i32 = 3;
pub const r#NAME_SIGNAL: i32 = 4;
pub const r#NAME_REDIRECTING_NUMBER: i32 = 5;
pub const r#NAME_LINE_CONTROL: i32 = 6;
pub const r#NAME_EXTENDED_DISPLAY: i32 = 7;
pub const r#NAME_T53_CLIR: i32 = 8;
pub const r#NAME_T53_RELEASE: i32 = 9;
pub const r#NAME_T53_AUDIO_CONTROL: i32 = 10;
impl Default for r#CdmaInformationRecord {
  fn default() -> Self {
    Self {
      r#name: 0,
      r#display: Default::default(),
      r#number: Default::default(),
      r#signal: Default::default(),
      r#redir: Default::default(),
      r#lineCtrl: Default::default(),
      r#clir: Default::default(),
      r#audioCtrl: Default::default(),
    }
  }
}
impl binder::Parcelable for r#CdmaInformationRecord {
  fn write_to_parcel(&self, parcel: &mut binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
    parcel.sized_write(|subparcel| {
      subparcel.write(&self.r#name)?;
      subparcel.write(&self.r#display)?;
      subparcel.write(&self.r#number)?;
      subparcel.write(&self.r#signal)?;
      subparcel.write(&self.r#redir)?;
      subparcel.write(&self.r#lineCtrl)?;
      subparcel.write(&self.r#clir)?;
      subparcel.write(&self.r#audioCtrl)?;
      Ok(())
    })
  }
  fn read_from_parcel(&mut self, parcel: &binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
    parcel.sized_read(|subparcel| {
      if subparcel.has_more_data() {
        self.r#name = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#display = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#number = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#signal = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#redir = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#lineCtrl = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#clir = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#audioCtrl = subparcel.read()?;
      }
      Ok(())
    })
  }
}
binder::impl_serialize_for_parcelable!(r#CdmaInformationRecord);
binder::impl_deserialize_for_parcelable!(r#CdmaInformationRecord);
impl binder::binder_impl::ParcelableMetadata for r#CdmaInformationRecord {
  fn get_descriptor() -> &'static str { "android.hardware.radio.voice.CdmaInformationRecord" }
  fn get_stability(&self) -> binder::binder_impl::Stability { binder::binder_impl::Stability::Vintf }
}
pub(crate) mod mangled {
 pub use super::r#CdmaInformationRecord as _7_android_8_hardware_5_radio_5_voice_21_CdmaInformationRecord;
}
