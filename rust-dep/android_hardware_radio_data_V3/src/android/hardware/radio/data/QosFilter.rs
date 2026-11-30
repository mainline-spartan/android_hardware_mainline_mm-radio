/*
 * This file is auto-generated.  DO NOT MODIFY.
 * Using: /home/vlw/project/mainline/out/host/linux-x86/bin/aidl --lang=rust --structured --stability=vintf --version=3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.data/3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio/3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.config/3 -o /tmp/aidl_v3_android_hardware_radio_data /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.data/3/android/hardware/radio/data/ApnAuthType.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.data/3/android/hardware/radio/data/ApnTypes.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.data/3/android/hardware/radio/data/DataCallFailCause.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.data/3/android/hardware/radio/data/DataProfileInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.data/3/android/hardware/radio/data/DataRequestReason.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.data/3/android/hardware/radio/data/DataThrottlingAction.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.data/3/android/hardware/radio/data/EpsQos.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.data/3/android/hardware/radio/data/IRadioData.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.data/3/android/hardware/radio/data/IRadioDataIndication.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.data/3/android/hardware/radio/data/IRadioDataResponse.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.data/3/android/hardware/radio/data/KeepaliveRequest.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.data/3/android/hardware/radio/data/KeepaliveStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.data/3/android/hardware/radio/data/LinkAddress.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.data/3/android/hardware/radio/data/NrQos.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.data/3/android/hardware/radio/data/OsAppId.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.data/3/android/hardware/radio/data/PcoDataInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.data/3/android/hardware/radio/data/PdpProtocolType.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.data/3/android/hardware/radio/data/PortRange.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.data/3/android/hardware/radio/data/Qos.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.data/3/android/hardware/radio/data/QosBandwidth.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.data/3/android/hardware/radio/data/QosFilter.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.data/3/android/hardware/radio/data/QosFilterIpsecSpi.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.data/3/android/hardware/radio/data/QosFilterIpv6FlowLabel.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.data/3/android/hardware/radio/data/QosFilterTypeOfService.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.data/3/android/hardware/radio/data/QosSession.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.data/3/android/hardware/radio/data/RouteSelectionDescriptor.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.data/3/android/hardware/radio/data/SetupDataCallResult.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.data/3/android/hardware/radio/data/SliceInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.data/3/android/hardware/radio/data/SlicingConfig.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.data/3/android/hardware/radio/data/TrafficDescriptor.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.data/3/android/hardware/radio/data/UrspRule.aidl
 *
 * DO NOT CHECK THIS FILE INTO A CODE TREE (e.g. git, etc..).
 * ALWAYS GENERATE THIS FILE FROM UPDATED AIDL COMPILER
 * AS A BUILD INTERMEDIATE ONLY. THIS IS NOT SOURCE CODE.
 */
#![forbid(unsafe_code)]
#![cfg_attr(rustfmt, rustfmt_skip)]
use alloc::boxed::Box;
#[derive(Debug)]
pub struct r#QosFilter {
  pub r#localAddresses: alloc::vec::Vec<alloc::string::String>,
  pub r#remoteAddresses: alloc::vec::Vec<alloc::string::String>,
  pub r#localPort: Option<crate::mangled::_7_android_8_hardware_5_radio_4_data_9_PortRange>,
  pub r#remotePort: Option<crate::mangled::_7_android_8_hardware_5_radio_4_data_9_PortRange>,
  pub r#protocol: i8,
  pub r#tos: crate::mangled::_7_android_8_hardware_5_radio_4_data_22_QosFilterTypeOfService,
  pub r#flowLabel: crate::mangled::_7_android_8_hardware_5_radio_4_data_22_QosFilterIpv6FlowLabel,
  pub r#spi: crate::mangled::_7_android_8_hardware_5_radio_4_data_17_QosFilterIpsecSpi,
  pub r#direction: i8,
  pub r#precedence: i32,
}
pub const r#DIRECTION_DOWNLINK: i8 = 0;
pub const r#DIRECTION_UPLINK: i8 = 1;
pub const r#DIRECTION_BIDIRECTIONAL: i8 = 2;
pub const r#PROTOCOL_UNSPECIFIED: i8 = -1;
pub const r#PROTOCOL_TCP: i8 = 6;
pub const r#PROTOCOL_UDP: i8 = 17;
pub const r#PROTOCOL_ESP: i8 = 50;
pub const r#PROTOCOL_AH: i8 = 51;
impl Default for r#QosFilter {
  fn default() -> Self {
    Self {
      r#localAddresses: Default::default(),
      r#remoteAddresses: Default::default(),
      r#localPort: Default::default(),
      r#remotePort: Default::default(),
      r#protocol: 0,
      r#tos: Default::default(),
      r#flowLabel: Default::default(),
      r#spi: Default::default(),
      r#direction: 0,
      r#precedence: 0,
    }
  }
}
impl binder::Parcelable for r#QosFilter {
  fn write_to_parcel(&self, parcel: &mut binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
    parcel.sized_write(|subparcel| {
      subparcel.write(&self.r#localAddresses)?;
      subparcel.write(&self.r#remoteAddresses)?;
      subparcel.write(&self.r#localPort)?;
      subparcel.write(&self.r#remotePort)?;
      subparcel.write(&self.r#protocol)?;
      subparcel.write(&self.r#tos)?;
      subparcel.write(&self.r#flowLabel)?;
      subparcel.write(&self.r#spi)?;
      subparcel.write(&self.r#direction)?;
      subparcel.write(&self.r#precedence)?;
      Ok(())
    })
  }
  fn read_from_parcel(&mut self, parcel: &binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
    parcel.sized_read(|subparcel| {
      if subparcel.has_more_data() {
        self.r#localAddresses = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#remoteAddresses = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#localPort = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#remotePort = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#protocol = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#tos = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#flowLabel = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#spi = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#direction = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#precedence = subparcel.read()?;
      }
      Ok(())
    })
  }
}
binder::impl_serialize_for_parcelable!(r#QosFilter);
binder::impl_deserialize_for_parcelable!(r#QosFilter);
impl binder::binder_impl::ParcelableMetadata for r#QosFilter {
  fn get_descriptor() -> &'static str { "android.hardware.radio.data.QosFilter" }
  fn get_stability(&self) -> binder::binder_impl::Stability { binder::binder_impl::Stability::Vintf }
}
pub(crate) mod mangled {
 pub use super::r#QosFilter as _7_android_8_hardware_5_radio_4_data_9_QosFilter;
}
