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
pub struct r#CarrierRestrictions {
  #[deprecated = "use @List<CarrierInfo> allowedCarrierInfoList"]
  pub r#allowedCarriers: alloc::vec::Vec<crate::mangled::_7_android_8_hardware_5_radio_3_sim_7_Carrier>,
  #[deprecated = "use @List<CarrierInfo> excludedCarrierInfoList"]
  pub r#excludedCarriers: alloc::vec::Vec<crate::mangled::_7_android_8_hardware_5_radio_3_sim_7_Carrier>,
  pub r#allowedCarriersPrioritized: bool,
  pub r#status: crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_CarrierRestrictions_24_CarrierRestrictionStatus,
  pub r#allowedCarrierInfoList: alloc::vec::Vec<crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_CarrierInfo>,
  pub r#excludedCarrierInfoList: alloc::vec::Vec<crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_CarrierInfo>,
}
impl Default for r#CarrierRestrictions {
  fn default() -> Self {
    Self {
      r#allowedCarriers: Default::default(),
      r#excludedCarriers: Default::default(),
      r#allowedCarriersPrioritized: false,
      r#status: Default::default(),
      r#allowedCarrierInfoList: alloc::vec![],
      r#excludedCarrierInfoList: alloc::vec![],
    }
  }
}
impl binder::Parcelable for r#CarrierRestrictions {
  fn write_to_parcel(&self, parcel: &mut binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
    parcel.sized_write(|subparcel| {
      subparcel.write(&self.r#allowedCarriers)?;
      subparcel.write(&self.r#excludedCarriers)?;
      subparcel.write(&self.r#allowedCarriersPrioritized)?;
      subparcel.write(&self.r#status)?;
      subparcel.write(&self.r#allowedCarrierInfoList)?;
      subparcel.write(&self.r#excludedCarrierInfoList)?;
      Ok(())
    })
  }
  fn read_from_parcel(&mut self, parcel: &binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
    parcel.sized_read(|subparcel| {
      if subparcel.has_more_data() {
        self.r#allowedCarriers = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#excludedCarriers = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#allowedCarriersPrioritized = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#status = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#allowedCarrierInfoList = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#excludedCarrierInfoList = subparcel.read()?;
      }
      Ok(())
    })
  }
}
binder::impl_serialize_for_parcelable!(r#CarrierRestrictions);
binder::impl_deserialize_for_parcelable!(r#CarrierRestrictions);
impl binder::binder_impl::ParcelableMetadata for r#CarrierRestrictions {
  fn get_descriptor() -> &'static str { "android.hardware.radio.sim.CarrierRestrictions" }
  fn get_stability(&self) -> binder::binder_impl::Stability { binder::binder_impl::Stability::Vintf }
}
pub mod r#CarrierRestrictionStatus {
  #![allow(non_upper_case_globals)]
  use binder::declare_binder_enum;
  declare_binder_enum! {
    #[repr(align(4))]
    r#CarrierRestrictionStatus : [i32; 3] {
      r#UNKNOWN = 0,
      r#NOT_RESTRICTED = 1,
      r#RESTRICTED = 2,
    }
  }
}
pub(crate) mod mangled {
 pub use super::r#CarrierRestrictions as _7_android_8_hardware_5_radio_3_sim_19_CarrierRestrictions;
 pub use super::r#CarrierRestrictionStatus::r#CarrierRestrictionStatus as _7_android_8_hardware_5_radio_3_sim_19_CarrierRestrictions_24_CarrierRestrictionStatus;
}
