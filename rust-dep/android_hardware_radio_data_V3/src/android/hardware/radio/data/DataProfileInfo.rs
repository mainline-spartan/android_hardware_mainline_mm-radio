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
pub struct r#DataProfileInfo {
  pub r#profileId: i32,
  pub r#apn: alloc::string::String,
  pub r#protocol: crate::mangled::_7_android_8_hardware_5_radio_4_data_15_PdpProtocolType,
  pub r#roamingProtocol: crate::mangled::_7_android_8_hardware_5_radio_4_data_15_PdpProtocolType,
  pub r#authType: crate::mangled::_7_android_8_hardware_5_radio_4_data_11_ApnAuthType,
  pub r#user: alloc::string::String,
  pub r#password: alloc::string::String,
  pub r#type: i32,
  pub r#maxConnsTime: i32,
  pub r#maxConns: i32,
  pub r#waitTime: i32,
  pub r#enabled: bool,
  pub r#supportedApnTypesBitmap: i32,
  pub r#bearerBitmap: i32,
  pub r#mtuV4: i32,
  pub r#mtuV6: i32,
  pub r#preferred: bool,
  pub r#persistent: bool,
  pub r#alwaysOn: bool,
  pub r#trafficDescriptor: crate::mangled::_7_android_8_hardware_5_radio_4_data_17_TrafficDescriptor,
  pub r#infrastructureBitmap: i32,
}
pub const r#ID_DEFAULT: i32 = 0;
pub const r#ID_TETHERED: i32 = 1;
pub const r#ID_IMS: i32 = 2;
pub const r#ID_FOTA: i32 = 3;
pub const r#ID_CBS: i32 = 4;
pub const r#ID_OEM_BASE: i32 = 1000;
pub const r#ID_INVALID: i32 = -1;
pub const r#TYPE_COMMON: i32 = 0;
pub const r#TYPE_3GPP: i32 = 1;
pub const r#TYPE_3GPP2: i32 = 2;
pub const r#INFRASTRUCTURE_UNKNOWN: i32 = 0;
pub const r#INFRASTRUCTURE_CELLULAR: i32 = 1;
pub const r#INFRASTRUCTURE_SATELLITE: i32 = 2;
impl Default for r#DataProfileInfo {
  fn default() -> Self {
    Self {
      r#profileId: 0,
      r#apn: Default::default(),
      r#protocol: Default::default(),
      r#roamingProtocol: Default::default(),
      r#authType: Default::default(),
      r#user: Default::default(),
      r#password: Default::default(),
      r#type: 0,
      r#maxConnsTime: 0,
      r#maxConns: 0,
      r#waitTime: 0,
      r#enabled: false,
      r#supportedApnTypesBitmap: 0,
      r#bearerBitmap: 0,
      r#mtuV4: 0,
      r#mtuV6: 0,
      r#preferred: false,
      r#persistent: false,
      r#alwaysOn: false,
      r#trafficDescriptor: Default::default(),
      r#infrastructureBitmap: 0,
    }
  }
}
impl binder::Parcelable for r#DataProfileInfo {
  fn write_to_parcel(&self, parcel: &mut binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
    parcel.sized_write(|subparcel| {
      subparcel.write(&self.r#profileId)?;
      subparcel.write(&self.r#apn)?;
      subparcel.write(&self.r#protocol)?;
      subparcel.write(&self.r#roamingProtocol)?;
      subparcel.write(&self.r#authType)?;
      subparcel.write(&self.r#user)?;
      subparcel.write(&self.r#password)?;
      subparcel.write(&self.r#type)?;
      subparcel.write(&self.r#maxConnsTime)?;
      subparcel.write(&self.r#maxConns)?;
      subparcel.write(&self.r#waitTime)?;
      subparcel.write(&self.r#enabled)?;
      subparcel.write(&self.r#supportedApnTypesBitmap)?;
      subparcel.write(&self.r#bearerBitmap)?;
      subparcel.write(&self.r#mtuV4)?;
      subparcel.write(&self.r#mtuV6)?;
      subparcel.write(&self.r#preferred)?;
      subparcel.write(&self.r#persistent)?;
      subparcel.write(&self.r#alwaysOn)?;
      subparcel.write(&self.r#trafficDescriptor)?;
      subparcel.write(&self.r#infrastructureBitmap)?;
      Ok(())
    })
  }
  fn read_from_parcel(&mut self, parcel: &binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
    parcel.sized_read(|subparcel| {
      if subparcel.has_more_data() {
        self.r#profileId = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#apn = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#protocol = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#roamingProtocol = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#authType = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#user = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#password = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#type = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#maxConnsTime = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#maxConns = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#waitTime = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#enabled = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#supportedApnTypesBitmap = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#bearerBitmap = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#mtuV4 = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#mtuV6 = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#preferred = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#persistent = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#alwaysOn = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#trafficDescriptor = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#infrastructureBitmap = subparcel.read()?;
      }
      Ok(())
    })
  }
}
binder::impl_serialize_for_parcelable!(r#DataProfileInfo);
binder::impl_deserialize_for_parcelable!(r#DataProfileInfo);
impl binder::binder_impl::ParcelableMetadata for r#DataProfileInfo {
  fn get_descriptor() -> &'static str { "android.hardware.radio.data.DataProfileInfo" }
  fn get_stability(&self) -> binder::binder_impl::Stability { binder::binder_impl::Stability::Vintf }
}
pub(crate) mod mangled {
 pub use super::r#DataProfileInfo as _7_android_8_hardware_5_radio_4_data_15_DataProfileInfo;
}
