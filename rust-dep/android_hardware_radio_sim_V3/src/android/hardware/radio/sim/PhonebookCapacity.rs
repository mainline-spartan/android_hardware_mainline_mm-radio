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
pub struct r#PhonebookCapacity {
  pub r#maxAdnRecords: i32,
  pub r#usedAdnRecords: i32,
  pub r#maxEmailRecords: i32,
  pub r#usedEmailRecords: i32,
  pub r#maxAdditionalNumberRecords: i32,
  pub r#usedAdditionalNumberRecords: i32,
  pub r#maxNameLen: i32,
  pub r#maxNumberLen: i32,
  pub r#maxEmailLen: i32,
  pub r#maxAdditionalNumberLen: i32,
}
impl Default for r#PhonebookCapacity {
  fn default() -> Self {
    Self {
      r#maxAdnRecords: 0,
      r#usedAdnRecords: 0,
      r#maxEmailRecords: 0,
      r#usedEmailRecords: 0,
      r#maxAdditionalNumberRecords: 0,
      r#usedAdditionalNumberRecords: 0,
      r#maxNameLen: 0,
      r#maxNumberLen: 0,
      r#maxEmailLen: 0,
      r#maxAdditionalNumberLen: 0,
    }
  }
}
impl binder::Parcelable for r#PhonebookCapacity {
  fn write_to_parcel(&self, parcel: &mut binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
    parcel.sized_write(|subparcel| {
      subparcel.write(&self.r#maxAdnRecords)?;
      subparcel.write(&self.r#usedAdnRecords)?;
      subparcel.write(&self.r#maxEmailRecords)?;
      subparcel.write(&self.r#usedEmailRecords)?;
      subparcel.write(&self.r#maxAdditionalNumberRecords)?;
      subparcel.write(&self.r#usedAdditionalNumberRecords)?;
      subparcel.write(&self.r#maxNameLen)?;
      subparcel.write(&self.r#maxNumberLen)?;
      subparcel.write(&self.r#maxEmailLen)?;
      subparcel.write(&self.r#maxAdditionalNumberLen)?;
      Ok(())
    })
  }
  fn read_from_parcel(&mut self, parcel: &binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
    parcel.sized_read(|subparcel| {
      if subparcel.has_more_data() {
        self.r#maxAdnRecords = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#usedAdnRecords = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#maxEmailRecords = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#usedEmailRecords = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#maxAdditionalNumberRecords = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#usedAdditionalNumberRecords = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#maxNameLen = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#maxNumberLen = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#maxEmailLen = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#maxAdditionalNumberLen = subparcel.read()?;
      }
      Ok(())
    })
  }
}
binder::impl_serialize_for_parcelable!(r#PhonebookCapacity);
binder::impl_deserialize_for_parcelable!(r#PhonebookCapacity);
impl binder::binder_impl::ParcelableMetadata for r#PhonebookCapacity {
  fn get_descriptor() -> &'static str { "android.hardware.radio.sim.PhonebookCapacity" }
  fn get_stability(&self) -> binder::binder_impl::Stability { binder::binder_impl::Stability::Vintf }
}
pub(crate) mod mangled {
 pub use super::r#PhonebookCapacity as _7_android_8_hardware_5_radio_3_sim_17_PhonebookCapacity;
}
