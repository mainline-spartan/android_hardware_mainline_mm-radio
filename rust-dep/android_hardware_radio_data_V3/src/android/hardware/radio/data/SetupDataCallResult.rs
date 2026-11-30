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
pub struct r#SetupDataCallResult {
  pub r#cause: crate::mangled::_7_android_8_hardware_5_radio_4_data_17_DataCallFailCause,
  pub r#suggestedRetryTime: i64,
  pub r#cid: i32,
  pub r#active: i32,
  pub r#type: crate::mangled::_7_android_8_hardware_5_radio_4_data_15_PdpProtocolType,
  pub r#ifname: alloc::string::String,
  pub r#addresses: alloc::vec::Vec<crate::mangled::_7_android_8_hardware_5_radio_4_data_11_LinkAddress>,
  pub r#dnses: alloc::vec::Vec<alloc::string::String>,
  pub r#gateways: alloc::vec::Vec<alloc::string::String>,
  pub r#pcscf: alloc::vec::Vec<alloc::string::String>,
  pub r#mtuV4: i32,
  pub r#mtuV6: i32,
  pub r#defaultQos: crate::mangled::_7_android_8_hardware_5_radio_4_data_3_Qos,
  pub r#qosSessions: alloc::vec::Vec<crate::mangled::_7_android_8_hardware_5_radio_4_data_10_QosSession>,
  pub r#handoverFailureMode: i8,
  pub r#pduSessionId: i32,
  pub r#sliceInfo: Option<crate::mangled::_7_android_8_hardware_5_radio_4_data_9_SliceInfo>,
  pub r#trafficDescriptors: alloc::vec::Vec<crate::mangled::_7_android_8_hardware_5_radio_4_data_17_TrafficDescriptor>,
}
pub const r#DATA_CONNECTION_STATUS_INACTIVE: i32 = 0;
pub const r#DATA_CONNECTION_STATUS_DORMANT: i32 = 1;
pub const r#DATA_CONNECTION_STATUS_ACTIVE: i32 = 2;
pub const r#HANDOVER_FAILURE_MODE_LEGACY: i8 = 0;
pub const r#HANDOVER_FAILURE_MODE_DO_FALLBACK: i8 = 1;
pub const r#HANDOVER_FAILURE_MODE_NO_FALLBACK_RETRY_HANDOVER: i8 = 2;
pub const r#HANDOVER_FAILURE_MODE_NO_FALLBACK_RETRY_SETUP_NORMAL: i8 = 3;
impl Default for r#SetupDataCallResult {
  fn default() -> Self {
    Self {
      r#cause: Default::default(),
      r#suggestedRetryTime: 0,
      r#cid: 0,
      r#active: 0,
      r#type: Default::default(),
      r#ifname: Default::default(),
      r#addresses: Default::default(),
      r#dnses: Default::default(),
      r#gateways: Default::default(),
      r#pcscf: Default::default(),
      r#mtuV4: 0,
      r#mtuV6: 0,
      r#defaultQos: Default::default(),
      r#qosSessions: Default::default(),
      r#handoverFailureMode: 0,
      r#pduSessionId: 0,
      r#sliceInfo: Default::default(),
      r#trafficDescriptors: Default::default(),
    }
  }
}
impl binder::Parcelable for r#SetupDataCallResult {
  fn write_to_parcel(&self, parcel: &mut binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
    parcel.sized_write(|subparcel| {
      subparcel.write(&self.r#cause)?;
      subparcel.write(&self.r#suggestedRetryTime)?;
      subparcel.write(&self.r#cid)?;
      subparcel.write(&self.r#active)?;
      subparcel.write(&self.r#type)?;
      subparcel.write(&self.r#ifname)?;
      subparcel.write(&self.r#addresses)?;
      subparcel.write(&self.r#dnses)?;
      subparcel.write(&self.r#gateways)?;
      subparcel.write(&self.r#pcscf)?;
      subparcel.write(&self.r#mtuV4)?;
      subparcel.write(&self.r#mtuV6)?;
      subparcel.write(&self.r#defaultQos)?;
      subparcel.write(&self.r#qosSessions)?;
      subparcel.write(&self.r#handoverFailureMode)?;
      subparcel.write(&self.r#pduSessionId)?;
      subparcel.write(&self.r#sliceInfo)?;
      subparcel.write(&self.r#trafficDescriptors)?;
      Ok(())
    })
  }
  fn read_from_parcel(&mut self, parcel: &binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
    parcel.sized_read(|subparcel| {
      if subparcel.has_more_data() {
        self.r#cause = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#suggestedRetryTime = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#cid = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#active = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#type = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#ifname = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#addresses = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#dnses = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#gateways = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#pcscf = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#mtuV4 = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#mtuV6 = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#defaultQos = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#qosSessions = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#handoverFailureMode = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#pduSessionId = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#sliceInfo = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#trafficDescriptors = subparcel.read()?;
      }
      Ok(())
    })
  }
}
binder::impl_serialize_for_parcelable!(r#SetupDataCallResult);
binder::impl_deserialize_for_parcelable!(r#SetupDataCallResult);
impl binder::binder_impl::ParcelableMetadata for r#SetupDataCallResult {
  fn get_descriptor() -> &'static str { "android.hardware.radio.data.SetupDataCallResult" }
  fn get_stability(&self) -> binder::binder_impl::Stability { binder::binder_impl::Stability::Vintf }
}
pub(crate) mod mangled {
 pub use super::r#SetupDataCallResult as _7_android_8_hardware_5_radio_4_data_19_SetupDataCallResult;
}
