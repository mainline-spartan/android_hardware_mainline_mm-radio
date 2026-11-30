/*
 * This file is auto-generated.  DO NOT MODIFY.
 * Using: /home/vlw/project/mainline/out/host/linux-x86/bin/aidl --lang=rust --structured --stability=vintf --version=3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.config/3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio/3 -o /tmp/aidl_v3_android_hardware_radio_config /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.config/3/android/hardware/radio/config/IRadioConfig.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.config/3/android/hardware/radio/config/IRadioConfigIndication.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.config/3/android/hardware/radio/config/IRadioConfigResponse.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.config/3/android/hardware/radio/config/MultipleEnabledProfilesMode.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.config/3/android/hardware/radio/config/PhoneCapability.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.config/3/android/hardware/radio/config/SimPortInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.config/3/android/hardware/radio/config/SimSlotStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.config/3/android/hardware/radio/config/SlotPortMapping.aidl
 *
 * DO NOT CHECK THIS FILE INTO A CODE TREE (e.g. git, etc..).
 * ALWAYS GENERATE THIS FILE FROM UPDATED AIDL COMPILER
 * AS A BUILD INTERMEDIATE ONLY. THIS IS NOT SOURCE CODE.
 */
#![forbid(unsafe_code)]
#![cfg_attr(rustfmt, rustfmt_skip)]
use alloc::boxed::Box;
#[derive(Debug)]
pub struct r#SimSlotStatus {
  pub r#cardState: i32,
  pub r#atr: alloc::string::String,
  pub r#eid: alloc::string::String,
  pub r#portInfo: alloc::vec::Vec<crate::mangled::_7_android_8_hardware_5_radio_6_config_11_SimPortInfo>,
  pub r#supportedMepMode: crate::mangled::_7_android_8_hardware_5_radio_6_config_27_MultipleEnabledProfilesMode,
}
impl Default for r#SimSlotStatus {
  fn default() -> Self {
    Self {
      r#cardState: 0,
      r#atr: Default::default(),
      r#eid: Default::default(),
      r#portInfo: Default::default(),
      r#supportedMepMode: crate::mangled::_7_android_8_hardware_5_radio_6_config_27_MultipleEnabledProfilesMode::NONE,
    }
  }
}
impl binder::Parcelable for r#SimSlotStatus {
  fn write_to_parcel(&self, parcel: &mut binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
    parcel.sized_write(|subparcel| {
      subparcel.write(&self.r#cardState)?;
      subparcel.write(&self.r#atr)?;
      subparcel.write(&self.r#eid)?;
      subparcel.write(&self.r#portInfo)?;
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
        self.r#atr = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#eid = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#portInfo = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#supportedMepMode = subparcel.read()?;
      }
      Ok(())
    })
  }
}
binder::impl_serialize_for_parcelable!(r#SimSlotStatus);
binder::impl_deserialize_for_parcelable!(r#SimSlotStatus);
impl binder::binder_impl::ParcelableMetadata for r#SimSlotStatus {
  fn get_descriptor() -> &'static str { "android.hardware.radio.config.SimSlotStatus" }
  fn get_stability(&self) -> binder::binder_impl::Stability { binder::binder_impl::Stability::Vintf }
}
pub(crate) mod mangled {
 pub use super::r#SimSlotStatus as _7_android_8_hardware_5_radio_6_config_13_SimSlotStatus;
}
