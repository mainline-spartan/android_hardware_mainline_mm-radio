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
pub struct r#ActivityStatsInfo {
  pub r#sleepModeTimeMs: i32,
  pub r#idleModeTimeMs: i32,
  pub r#techSpecificInfo: alloc::vec::Vec<crate::mangled::_7_android_8_hardware_5_radio_5_modem_29_ActivityStatsTechSpecificInfo>,
}
impl Default for r#ActivityStatsInfo {
  fn default() -> Self {
    Self {
      r#sleepModeTimeMs: 0,
      r#idleModeTimeMs: 0,
      r#techSpecificInfo: Default::default(),
    }
  }
}
impl binder::Parcelable for r#ActivityStatsInfo {
  fn write_to_parcel(&self, parcel: &mut binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
    parcel.sized_write(|subparcel| {
      subparcel.write(&self.r#sleepModeTimeMs)?;
      subparcel.write(&self.r#idleModeTimeMs)?;
      subparcel.write(&self.r#techSpecificInfo)?;
      Ok(())
    })
  }
  fn read_from_parcel(&mut self, parcel: &binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
    parcel.sized_read(|subparcel| {
      if subparcel.has_more_data() {
        self.r#sleepModeTimeMs = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#idleModeTimeMs = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#techSpecificInfo = subparcel.read()?;
      }
      Ok(())
    })
  }
}
binder::impl_serialize_for_parcelable!(r#ActivityStatsInfo);
binder::impl_deserialize_for_parcelable!(r#ActivityStatsInfo);
impl binder::binder_impl::ParcelableMetadata for r#ActivityStatsInfo {
  fn get_descriptor() -> &'static str { "android.hardware.radio.modem.ActivityStatsInfo" }
  fn get_stability(&self) -> binder::binder_impl::Stability { binder::binder_impl::Stability::Vintf }
}
pub(crate) mod mangled {
 pub use super::r#ActivityStatsInfo as _7_android_8_hardware_5_radio_5_modem_17_ActivityStatsInfo;
}
