/*
 * This file is auto-generated.  DO NOT MODIFY.
 * Using: /home/vlw/project/mainline/out/host/linux-x86/bin/aidl --lang=rust --structured --stability=vintf --version=3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.messaging/3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio/3 -o /tmp/aidl_v3_android_hardware_radio_messaging /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.messaging/3/android/hardware/radio/messaging/CdmaBroadcastSmsConfigInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.messaging/3/android/hardware/radio/messaging/CdmaSmsAck.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.messaging/3/android/hardware/radio/messaging/CdmaSmsAddress.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.messaging/3/android/hardware/radio/messaging/CdmaSmsMessage.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.messaging/3/android/hardware/radio/messaging/CdmaSmsSubaddress.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.messaging/3/android/hardware/radio/messaging/CdmaSmsWriteArgs.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.messaging/3/android/hardware/radio/messaging/GsmBroadcastSmsConfigInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.messaging/3/android/hardware/radio/messaging/GsmSmsMessage.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.messaging/3/android/hardware/radio/messaging/ImsSmsMessage.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.messaging/3/android/hardware/radio/messaging/IRadioMessaging.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.messaging/3/android/hardware/radio/messaging/IRadioMessagingIndication.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.messaging/3/android/hardware/radio/messaging/IRadioMessagingResponse.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.messaging/3/android/hardware/radio/messaging/SendSmsResult.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.messaging/3/android/hardware/radio/messaging/SmsAcknowledgeFailCause.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.messaging/3/android/hardware/radio/messaging/SmsWriteArgs.aidl
 *
 * DO NOT CHECK THIS FILE INTO A CODE TREE (e.g. git, etc..).
 * ALWAYS GENERATE THIS FILE FROM UPDATED AIDL COMPILER
 * AS A BUILD INTERMEDIATE ONLY. THIS IS NOT SOURCE CODE.
 */
#![forbid(unsafe_code)]
#![cfg_attr(rustfmt, rustfmt_skip)]
use alloc::boxed::Box;
#[derive(Debug)]
pub struct r#CdmaSmsAddress {
  pub r#digitMode: i32,
  pub r#isNumberModeDataNetwork: bool,
  pub r#numberType: i32,
  pub r#numberPlan: i32,
  pub r#digits: alloc::vec::Vec<u8>,
}
pub const r#DIGIT_MODE_FOUR_BIT: i32 = 0;
pub const r#DIGIT_MODE_EIGHT_BIT: i32 = 1;
pub const r#NUMBER_PLAN_UNKNOWN: i32 = 0;
pub const r#NUMBER_PLAN_TELEPHONY: i32 = 1;
pub const r#NUMBER_PLAN_RESERVED_2: i32 = 2;
pub const r#NUMBER_PLAN_DATA: i32 = 3;
pub const r#NUMBER_PLAN_TELEX: i32 = 4;
pub const r#NUMBER_PLAN_RESERVED_5: i32 = 5;
pub const r#NUMBER_PLAN_RESERVED_6: i32 = 6;
pub const r#NUMBER_PLAN_RESERVED_7: i32 = 7;
pub const r#NUMBER_PLAN_RESERVED_8: i32 = 8;
pub const r#NUMBER_PLAN_PRIVATE: i32 = 9;
pub const r#NUMBER_PLAN_RESERVED_10: i32 = 10;
pub const r#NUMBER_PLAN_RESERVED_11: i32 = 11;
pub const r#NUMBER_PLAN_RESERVED_12: i32 = 12;
pub const r#NUMBER_PLAN_RESERVED_13: i32 = 13;
pub const r#NUMBER_PLAN_RESERVED_14: i32 = 14;
pub const r#NUMBER_PLAN_RESERVED_15: i32 = 15;
pub const r#NUMBER_TYPE_UNKNOWN: i32 = 0;
pub const r#NUMBER_TYPE_INTERNATIONAL_OR_DATA_IP: i32 = 1;
pub const r#NUMBER_TYPE_NATIONAL_OR_INTERNET_MAIL: i32 = 2;
pub const r#NUMBER_TYPE_NETWORK: i32 = 3;
pub const r#NUMBER_TYPE_SUBSCRIBER: i32 = 4;
pub const r#NUMBER_TYPE_ALPHANUMERIC: i32 = 5;
pub const r#NUMBER_TYPE_ABBREVIATED: i32 = 6;
pub const r#NUMBER_TYPE_RESERVED_7: i32 = 7;
impl Default for r#CdmaSmsAddress {
  fn default() -> Self {
    Self {
      r#digitMode: 0,
      r#isNumberModeDataNetwork: false,
      r#numberType: 0,
      r#numberPlan: 0,
      r#digits: Default::default(),
    }
  }
}
impl binder::Parcelable for r#CdmaSmsAddress {
  fn write_to_parcel(&self, parcel: &mut binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
    parcel.sized_write(|subparcel| {
      subparcel.write(&self.r#digitMode)?;
      subparcel.write(&self.r#isNumberModeDataNetwork)?;
      subparcel.write(&self.r#numberType)?;
      subparcel.write(&self.r#numberPlan)?;
      subparcel.write(&self.r#digits)?;
      Ok(())
    })
  }
  fn read_from_parcel(&mut self, parcel: &binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
    parcel.sized_read(|subparcel| {
      if subparcel.has_more_data() {
        self.r#digitMode = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#isNumberModeDataNetwork = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#numberType = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#numberPlan = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#digits = subparcel.read()?;
      }
      Ok(())
    })
  }
}
binder::impl_serialize_for_parcelable!(r#CdmaSmsAddress);
binder::impl_deserialize_for_parcelable!(r#CdmaSmsAddress);
impl binder::binder_impl::ParcelableMetadata for r#CdmaSmsAddress {
  fn get_descriptor() -> &'static str { "android.hardware.radio.messaging.CdmaSmsAddress" }
  fn get_stability(&self) -> binder::binder_impl::Stability { binder::binder_impl::Stability::Vintf }
}
pub(crate) mod mangled {
 pub use super::r#CdmaSmsAddress as _7_android_8_hardware_5_radio_9_messaging_14_CdmaSmsAddress;
}
