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
pub struct r#StkCcUnsolSsResult {
  pub r#serviceType: i32,
  pub r#requestType: i32,
  pub r#teleserviceType: i32,
  pub r#serviceClass: i32,
  pub r#result: crate::mangled::_7_android_8_hardware_5_radio_10_RadioError,
  pub r#ssInfo: alloc::vec::Vec<crate::mangled::_7_android_8_hardware_5_radio_5_voice_10_SsInfoData>,
  pub r#cfData: alloc::vec::Vec<crate::mangled::_7_android_8_hardware_5_radio_5_voice_6_CfData>,
}
pub const r#REQUEST_TYPE_ACTIVATION: i32 = 0;
pub const r#REQUEST_TYPE_DEACTIVATION: i32 = 1;
pub const r#REQUEST_TYPE_INTERROGATION: i32 = 2;
pub const r#REQUEST_TYPE_REGISTRATION: i32 = 3;
pub const r#REQUEST_TYPE_ERASURE: i32 = 4;
pub const r#SERVICE_TYPE_CFU: i32 = 0;
pub const r#SERVICE_TYPE_CF_BUSY: i32 = 1;
pub const r#SERVICE_TYPE_CF_NO_REPLY: i32 = 2;
pub const r#SERVICE_TYPE_CF_NOT_REACHABLE: i32 = 3;
pub const r#SERVICE_TYPE_CF_ALL: i32 = 4;
pub const r#SERVICE_TYPE_CF_ALL_CONDITIONAL: i32 = 5;
pub const r#SERVICE_TYPE_CLIP: i32 = 6;
pub const r#SERVICE_TYPE_CLIR: i32 = 7;
pub const r#SERVICE_TYPE_COLP: i32 = 8;
pub const r#SERVICE_TYPE_COLR: i32 = 9;
pub const r#SERVICE_TYPE_WAIT: i32 = 10;
pub const r#SERVICE_TYPE_BAOC: i32 = 11;
pub const r#SERVICE_TYPE_BAOIC: i32 = 12;
pub const r#SERVICE_TYPE_BAOIC_EXC_HOME: i32 = 13;
pub const r#SERVICE_TYPE_BAIC: i32 = 14;
pub const r#SERVICE_TYPE_BAIC_ROAMING: i32 = 15;
pub const r#SERVICE_TYPE_ALL_BARRING: i32 = 16;
pub const r#SERVICE_TYPE_OUTGOING_BARRING: i32 = 17;
pub const r#SERVICE_TYPE_INCOMING_BARRING: i32 = 18;
pub const r#TELESERVICE_TYPE_ALL_TELE_AND_BEARER_SERVICES: i32 = 0;
pub const r#TELESERVICE_TYPE_ALL_TELESEVICES: i32 = 1;
pub const r#TELESERVICE_TYPE_TELEPHONY: i32 = 2;
pub const r#TELESERVICE_TYPE_ALL_DATA_TELESERVICES: i32 = 3;
pub const r#TELESERVICE_TYPE_SMS_SERVICES: i32 = 4;
pub const r#TELESERVICE_TYPE_ALL_TELESERVICES_EXCEPT_SMS: i32 = 5;
pub const r#SUPP_SERVICE_CLASS_NONE: i32 = 0;
pub const r#SUPP_SERVICE_CLASS_VOICE: i32 = 1;
pub const r#SUPP_SERVICE_CLASS_DATA: i32 = 2;
pub const r#SUPP_SERVICE_CLASS_FAX: i32 = 4;
pub const r#SUPP_SERVICE_CLASS_SMS: i32 = 8;
pub const r#SUPP_SERVICE_CLASS_DATA_SYNC: i32 = 16;
pub const r#SUPP_SERVICE_CLASS_DATA_ASYNC: i32 = 32;
pub const r#SUPP_SERVICE_CLASS_PACKET: i32 = 64;
pub const r#SUPP_SERVICE_CLASS_PAD: i32 = 128;
pub const r#SUPP_SERVICE_CLASS_MAX: i32 = 128;
impl Default for r#StkCcUnsolSsResult {
  fn default() -> Self {
    Self {
      r#serviceType: 0,
      r#requestType: 0,
      r#teleserviceType: 0,
      r#serviceClass: 0,
      r#result: Default::default(),
      r#ssInfo: Default::default(),
      r#cfData: Default::default(),
    }
  }
}
impl binder::Parcelable for r#StkCcUnsolSsResult {
  fn write_to_parcel(&self, parcel: &mut binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
    parcel.sized_write(|subparcel| {
      subparcel.write(&self.r#serviceType)?;
      subparcel.write(&self.r#requestType)?;
      subparcel.write(&self.r#teleserviceType)?;
      subparcel.write(&self.r#serviceClass)?;
      subparcel.write(&self.r#result)?;
      subparcel.write(&self.r#ssInfo)?;
      subparcel.write(&self.r#cfData)?;
      Ok(())
    })
  }
  fn read_from_parcel(&mut self, parcel: &binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
    parcel.sized_read(|subparcel| {
      if subparcel.has_more_data() {
        self.r#serviceType = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#requestType = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#teleserviceType = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#serviceClass = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#result = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#ssInfo = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#cfData = subparcel.read()?;
      }
      Ok(())
    })
  }
}
binder::impl_serialize_for_parcelable!(r#StkCcUnsolSsResult);
binder::impl_deserialize_for_parcelable!(r#StkCcUnsolSsResult);
impl binder::binder_impl::ParcelableMetadata for r#StkCcUnsolSsResult {
  fn get_descriptor() -> &'static str { "android.hardware.radio.voice.StkCcUnsolSsResult" }
  fn get_stability(&self) -> binder::binder_impl::Stability { binder::binder_impl::Stability::Vintf }
}
pub(crate) mod mangled {
 pub use super::r#StkCcUnsolSsResult as _7_android_8_hardware_5_radio_5_voice_18_StkCcUnsolSsResult;
}
