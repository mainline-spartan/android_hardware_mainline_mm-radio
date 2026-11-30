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
use alloc::boxed::Box;
#[derive(Debug)]
pub struct r#AppStatus {
  pub r#appType: i32,
  pub r#appState: i32,
  pub r#persoSubstate: crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_PersoSubstate,
  pub r#aidPtr: alloc::string::String,
  pub r#appLabelPtr: alloc::string::String,
  pub r#pin1Replaced: bool,
  pub r#pin1: crate::mangled::_7_android_8_hardware_5_radio_3_sim_8_PinState,
  pub r#pin2: crate::mangled::_7_android_8_hardware_5_radio_3_sim_8_PinState,
}
pub const r#APP_STATE_UNKNOWN: i32 = 0;
pub const r#APP_STATE_DETECTED: i32 = 1;
pub const r#APP_STATE_PIN: i32 = 2;
pub const r#APP_STATE_PUK: i32 = 3;
pub const r#APP_STATE_SUBSCRIPTION_PERSO: i32 = 4;
pub const r#APP_STATE_READY: i32 = 5;
pub const r#APP_TYPE_UNKNOWN: i32 = 0;
pub const r#APP_TYPE_SIM: i32 = 1;
pub const r#APP_TYPE_USIM: i32 = 2;
pub const r#APP_TYPE_RUIM: i32 = 3;
pub const r#APP_TYPE_CSIM: i32 = 4;
pub const r#APP_TYPE_ISIM: i32 = 5;
impl Default for r#AppStatus {
  fn default() -> Self {
    Self {
      r#appType: 0,
      r#appState: 0,
      r#persoSubstate: Default::default(),
      r#aidPtr: Default::default(),
      r#appLabelPtr: Default::default(),
      r#pin1Replaced: false,
      r#pin1: Default::default(),
      r#pin2: Default::default(),
    }
  }
}
impl binder::Parcelable for r#AppStatus {
  fn write_to_parcel(&self, parcel: &mut binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
    parcel.sized_write(|subparcel| {
      subparcel.write(&self.r#appType)?;
      subparcel.write(&self.r#appState)?;
      subparcel.write(&self.r#persoSubstate)?;
      subparcel.write(&self.r#aidPtr)?;
      subparcel.write(&self.r#appLabelPtr)?;
      subparcel.write(&self.r#pin1Replaced)?;
      subparcel.write(&self.r#pin1)?;
      subparcel.write(&self.r#pin2)?;
      Ok(())
    })
  }
  fn read_from_parcel(&mut self, parcel: &binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
    parcel.sized_read(|subparcel| {
      if subparcel.has_more_data() {
        self.r#appType = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#appState = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#persoSubstate = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#aidPtr = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#appLabelPtr = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#pin1Replaced = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#pin1 = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#pin2 = subparcel.read()?;
      }
      Ok(())
    })
  }
}
binder::impl_serialize_for_parcelable!(r#AppStatus);
binder::impl_deserialize_for_parcelable!(r#AppStatus);
impl binder::binder_impl::ParcelableMetadata for r#AppStatus {
  fn get_descriptor() -> &'static str { "android.hardware.radio.sim.AppStatus" }
  fn get_stability(&self) -> binder::binder_impl::Stability { binder::binder_impl::Stability::Vintf }
}
pub(crate) mod mangled {
 pub use super::r#AppStatus as _7_android_8_hardware_5_radio_3_sim_9_AppStatus;
}
