/*
 * This file is auto-generated.  DO NOT MODIFY.
 * Using: /home/vlw/project/mainline/out/host/linux-x86/bin/aidl --lang=rust --structured --stability=vintf --version=3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.modem/3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio/3 -o /tmp/aidl_v3_android_hardware_radio_modem /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.modem/3/android/hardware/radio/modem/ActivityStatsInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.modem/3/android/hardware/radio/modem/ActivityStatsTechSpecificInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.modem/3/android/hardware/radio/modem/DeviceStateType.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.modem/3/android/hardware/radio/modem/HardwareConfig.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.modem/3/android/hardware/radio/modem/HardwareConfigModem.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.modem/3/android/hardware/radio/modem/HardwareConfigSim.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.modem/3/android/hardware/radio/modem/ImeiInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.modem/3/android/hardware/radio/modem/IRadioModem.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.modem/3/android/hardware/radio/modem/IRadioModemIndication.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.modem/3/android/hardware/radio/modem/IRadioModemResponse.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.modem/3/android/hardware/radio/modem/NvItem.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.modem/3/android/hardware/radio/modem/NvWriteItem.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.modem/3/android/hardware/radio/modem/RadioCapability.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.modem/3/android/hardware/radio/modem/RadioState.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.modem/3/android/hardware/radio/modem/ResetNvType.aidl
 *
 * DO NOT CHECK THIS FILE INTO A CODE TREE (e.g. git, etc..).
 * ALWAYS GENERATE THIS FILE FROM UPDATED AIDL COMPILER
 * AS A BUILD INTERMEDIATE ONLY. THIS IS NOT SOURCE CODE.
 */
#![forbid(unsafe_code)]
#![cfg_attr(rustfmt, rustfmt_skip)]
use alloc::boxed::Box;
#[derive(Debug)]
pub struct r#ActivityStatsTechSpecificInfo {
  pub r#rat: crate::mangled::_7_android_8_hardware_5_radio_13_AccessNetwork,
  pub r#frequencyRange: i32,
  pub r#txmModetimeMs: alloc::vec::Vec<i32>,
  pub r#rxModeTimeMs: i32,
}
pub const r#FREQUENCY_RANGE_UNKNOWN: i32 = 0;
pub const r#FREQUENCY_RANGE_LOW: i32 = 1;
pub const r#FREQUENCY_RANGE_MID: i32 = 2;
pub const r#FREQUENCY_RANGE_HIGH: i32 = 3;
pub const r#FREQUENCY_RANGE_MMWAVE: i32 = 4;
impl Default for r#ActivityStatsTechSpecificInfo {
  fn default() -> Self {
    Self {
      r#rat: Default::default(),
      r#frequencyRange: 0,
      r#txmModetimeMs: Default::default(),
      r#rxModeTimeMs: 0,
    }
  }
}
impl binder::Parcelable for r#ActivityStatsTechSpecificInfo {
  fn write_to_parcel(&self, parcel: &mut binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
    parcel.sized_write(|subparcel| {
      subparcel.write(&self.r#rat)?;
      subparcel.write(&self.r#frequencyRange)?;
      subparcel.write(&self.r#txmModetimeMs)?;
      subparcel.write(&self.r#rxModeTimeMs)?;
      Ok(())
    })
  }
  fn read_from_parcel(&mut self, parcel: &binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
    parcel.sized_read(|subparcel| {
      if subparcel.has_more_data() {
        self.r#rat = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#frequencyRange = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#txmModetimeMs = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#rxModeTimeMs = subparcel.read()?;
      }
      Ok(())
    })
  }
}
binder::impl_serialize_for_parcelable!(r#ActivityStatsTechSpecificInfo);
binder::impl_deserialize_for_parcelable!(r#ActivityStatsTechSpecificInfo);
impl binder::binder_impl::ParcelableMetadata for r#ActivityStatsTechSpecificInfo {
  fn get_descriptor() -> &'static str { "android.hardware.radio.modem.ActivityStatsTechSpecificInfo" }
  fn get_stability(&self) -> binder::binder_impl::Stability { binder::binder_impl::Stability::Vintf }
}
pub(crate) mod mangled {
 pub use super::r#ActivityStatsTechSpecificInfo as _7_android_8_hardware_5_radio_5_modem_29_ActivityStatsTechSpecificInfo;
}
