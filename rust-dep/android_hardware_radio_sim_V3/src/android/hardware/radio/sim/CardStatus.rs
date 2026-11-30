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
pub struct r#CardStatus {
  pub r#cardState: i32,
  pub r#universalPinState: crate::mangled::_7_android_8_hardware_5_radio_3_sim_8_PinState,
  pub r#gsmUmtsSubscriptionAppIndex: i32,
  pub r#cdmaSubscriptionAppIndex: i32,
  pub r#imsSubscriptionAppIndex: i32,
  pub r#applications: alloc::vec::Vec<crate::mangled::_7_android_8_hardware_5_radio_3_sim_9_AppStatus>,
  pub r#atr: alloc::string::String,
  pub r#iccid: alloc::string::String,
  pub r#eid: alloc::string::String,
  pub r#slotMap: crate::mangled::_7_android_8_hardware_5_radio_6_config_15_SlotPortMapping,
  pub r#supportedMepMode: crate::mangled::_7_android_8_hardware_5_radio_6_config_27_MultipleEnabledProfilesMode,
}
pub const r#STATE_ABSENT: i32 = 0;
pub const r#STATE_PRESENT: i32 = 1;
pub const r#STATE_ERROR: i32 = 2;
pub const r#STATE_RESTRICTED: i32 = 3;
impl Default for r#CardStatus {
  fn default() -> Self {
    Self {
      r#cardState: 0,
      r#universalPinState: Default::default(),
      r#gsmUmtsSubscriptionAppIndex: 0,
      r#cdmaSubscriptionAppIndex: 0,
      r#imsSubscriptionAppIndex: 0,
      r#applications: Default::default(),
      r#atr: Default::default(),
      r#iccid: Default::default(),
      r#eid: Default::default(),
      r#slotMap: Default::default(),
      r#supportedMepMode: crate::mangled::_7_android_8_hardware_5_radio_6_config_27_MultipleEnabledProfilesMode::NONE,
    }
  }
}
impl binder::Parcelable for r#CardStatus {
  fn write_to_parcel(&self, parcel: &mut binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
    parcel.sized_write(|subparcel| {
      subparcel.write(&self.r#cardState)?;
      subparcel.write(&self.r#universalPinState)?;
      subparcel.write(&self.r#gsmUmtsSubscriptionAppIndex)?;
      subparcel.write(&self.r#cdmaSubscriptionAppIndex)?;
      subparcel.write(&self.r#imsSubscriptionAppIndex)?;
      subparcel.write(&self.r#applications)?;
      subparcel.write(&self.r#atr)?;
      subparcel.write(&self.r#iccid)?;
      subparcel.write(&self.r#eid)?;
      subparcel.write(&self.r#slotMap)?;
      subparcel.write(&self.r#supportedMepMode)?;
      Ok(())
    })
  }
  fn read_from_parcel(&mut self, parcel: &binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
    parcel.sized_read(|subparcel| {
      if subparcel.has_more_data() {
        self.r#cardState = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#universalPinState = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#gsmUmtsSubscriptionAppIndex = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#cdmaSubscriptionAppIndex = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#imsSubscriptionAppIndex = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#applications = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#atr = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#iccid = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#eid = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#slotMap = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#supportedMepMode = subparcel.read()?;
      }
      Ok(())
    })
  }
}
binder::impl_serialize_for_parcelable!(r#CardStatus);
binder::impl_deserialize_for_parcelable!(r#CardStatus);
impl binder::binder_impl::ParcelableMetadata for r#CardStatus {
  fn get_descriptor() -> &'static str { "android.hardware.radio.sim.CardStatus" }
  fn get_stability(&self) -> binder::binder_impl::Stability { binder::binder_impl::Stability::Vintf }
}
pub(crate) mod mangled {
 pub use super::r#CardStatus as _7_android_8_hardware_5_radio_3_sim_10_CardStatus;
}
