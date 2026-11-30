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
pub struct r#PhoneCapability {
  pub r#maxActiveData: i8,
  pub r#maxActiveInternetData: i8,
  pub r#isInternetLingeringSupported: bool,
  pub r#logicalModemIds: alloc::vec::Vec<u8>,
  pub r#maxActiveVoice: i8,
}
pub const r#UNKNOWN: i8 = -1;
impl Default for r#PhoneCapability {
  fn default() -> Self {
    Self {
      r#maxActiveData: 0,
      r#maxActiveInternetData: 0,
      r#isInternetLingeringSupported: false,
      r#logicalModemIds: Default::default(),
      r#maxActiveVoice: -1,
    }
  }
}
impl binder::Parcelable for r#PhoneCapability {
  fn write_to_parcel(&self, parcel: &mut binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
    parcel.sized_write(|subparcel| {
      subparcel.write(&self.r#maxActiveData)?;
      subparcel.write(&self.r#maxActiveInternetData)?;
      subparcel.write(&self.r#isInternetLingeringSupported)?;
      subparcel.write(&self.r#logicalModemIds)?;
      subparcel.write(&self.r#maxActiveVoice)?;
      Ok(())
    })
  }
  fn read_from_parcel(&mut self, parcel: &binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
    parcel.sized_read(|subparcel| {
      if subparcel.has_more_data() {
        self.r#maxActiveData = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#maxActiveInternetData = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#isInternetLingeringSupported = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#logicalModemIds = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#maxActiveVoice = subparcel.read()?;
      }
      Ok(())
    })
  }
}
binder::impl_serialize_for_parcelable!(r#PhoneCapability);
binder::impl_deserialize_for_parcelable!(r#PhoneCapability);
impl binder::binder_impl::ParcelableMetadata for r#PhoneCapability {
  fn get_descriptor() -> &'static str { "android.hardware.radio.config.PhoneCapability" }
  fn get_stability(&self) -> binder::binder_impl::Stability { binder::binder_impl::Stability::Vintf }
}
pub(crate) mod mangled {
 pub use super::r#PhoneCapability as _7_android_8_hardware_5_radio_6_config_15_PhoneCapability;
}
