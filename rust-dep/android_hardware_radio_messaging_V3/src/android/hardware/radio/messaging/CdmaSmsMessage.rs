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
pub struct r#CdmaSmsMessage {
  pub r#teleserviceId: i32,
  pub r#isServicePresent: bool,
  pub r#serviceCategory: i32,
  pub r#address: crate::mangled::_7_android_8_hardware_5_radio_9_messaging_14_CdmaSmsAddress,
  pub r#subAddress: crate::mangled::_7_android_8_hardware_5_radio_9_messaging_17_CdmaSmsSubaddress,
  pub r#bearerData: alloc::vec::Vec<u8>,
}
impl Default for r#CdmaSmsMessage {
  fn default() -> Self {
    Self {
      r#teleserviceId: 0,
      r#isServicePresent: false,
      r#serviceCategory: 0,
      r#address: Default::default(),
      r#subAddress: Default::default(),
      r#bearerData: Default::default(),
    }
  }
}
impl binder::Parcelable for r#CdmaSmsMessage {
  fn write_to_parcel(&self, parcel: &mut binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
    parcel.sized_write(|subparcel| {
      subparcel.write(&self.r#teleserviceId)?;
      subparcel.write(&self.r#isServicePresent)?;
      subparcel.write(&self.r#serviceCategory)?;
      subparcel.write(&self.r#address)?;
      subparcel.write(&self.r#subAddress)?;
      subparcel.write(&self.r#bearerData)?;
      Ok(())
    })
  }
  fn read_from_parcel(&mut self, parcel: &binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
    parcel.sized_read(|subparcel| {
      if subparcel.has_more_data() {
        self.r#teleserviceId = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#isServicePresent = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#serviceCategory = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#address = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#subAddress = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#bearerData = subparcel.read()?;
      }
      Ok(())
    })
  }
}
binder::impl_serialize_for_parcelable!(r#CdmaSmsMessage);
binder::impl_deserialize_for_parcelable!(r#CdmaSmsMessage);
impl binder::binder_impl::ParcelableMetadata for r#CdmaSmsMessage {
  fn get_descriptor() -> &'static str { "android.hardware.radio.messaging.CdmaSmsMessage" }
  fn get_stability(&self) -> binder::binder_impl::Stability { binder::binder_impl::Stability::Vintf }
}
pub(crate) mod mangled {
 pub use super::r#CdmaSmsMessage as _7_android_8_hardware_5_radio_9_messaging_14_CdmaSmsMessage;
}
