/*
 * This file is auto-generated.  DO NOT MODIFY.
 * Using: /home/vlw/project/mainline/out/host/linux-x86/bin/aidl --lang=rust --structured --stability=vintf --version=3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio/3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.config/3 -o /tmp/aidl_v3_android_hardware_radio_network /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/AccessTechnologySpecificInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/BarringInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/BarringTypeSpecificInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/Cdma2000RegistrationInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/CdmaRoamingType.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/CdmaSignalStrength.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/CellConnectionStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/CellIdentity.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/CellIdentityCdma.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/CellIdentityGsm.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/CellIdentityLte.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/CellIdentityNr.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/CellIdentityTdscdma.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/CellIdentityWcdma.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/CellInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/CellInfoCdma.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/CellInfoGsm.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/CellInfoLte.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/CellInfoNr.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/CellInfoRatSpecificInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/CellInfoTdscdma.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/CellInfoWcdma.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/CellularIdentifier.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/CellularIdentifierDisclosure.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/ClosedSubscriberGroupInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/ConnectionEvent.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/Domain.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/EmergencyMode.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/EmergencyNetworkScanTrigger.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/EmergencyRegResult.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/EmergencyScanType.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/EutranBands.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/EutranRegistrationInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/EvdoSignalStrength.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/GeranBands.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/GsmSignalStrength.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/IndicationFilter.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/IRadioNetwork.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/IRadioNetworkIndication.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/IRadioNetworkResponse.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/LceDataInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/LinkCapacityEstimate.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/LteSignalStrength.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/LteVopsInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/NasProtocolMessage.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/NetworkScanRequest.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/NetworkScanResult.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/NgranBands.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/NrDualConnectivityState.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/NrIndicators.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/NrSignalStrength.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/NrVopsInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/OperatorInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/PhoneRestrictedState.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/PhysicalChannelConfig.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/PhysicalChannelConfigBand.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/RadioAccessSpecifier.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/RadioAccessSpecifierBands.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/RadioBandMode.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/RegistrationFailCause.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/RegState.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/RegStateResult.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/SecurityAlgorithm.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/SecurityAlgorithmUpdate.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/SignalStrength.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/SignalThresholdInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/SuppSvcNotification.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/TdscdmaSignalStrength.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/UsageSetting.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/UtranBands.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.network/3/android/hardware/radio/network/WcdmaSignalStrength.aidl
 *
 * DO NOT CHECK THIS FILE INTO A CODE TREE (e.g. git, etc..).
 * ALWAYS GENERATE THIS FILE FROM UPDATED AIDL COMPILER
 * AS A BUILD INTERMEDIATE ONLY. THIS IS NOT SOURCE CODE.
 */
#![forbid(unsafe_code)]
#![cfg_attr(rustfmt, rustfmt_skip)]
use alloc::boxed::Box;
#[derive(Debug)]
pub struct r#NetworkScanRequest {
  pub r#type: i32,
  pub r#interval: i32,
  pub r#specifiers: alloc::vec::Vec<crate::mangled::_7_android_8_hardware_5_radio_7_network_20_RadioAccessSpecifier>,
  pub r#maxSearchTime: i32,
  pub r#incrementalResults: bool,
  pub r#incrementalResultsPeriodicity: i32,
  pub r#mccMncs: alloc::vec::Vec<alloc::string::String>,
}
pub const r#RADIO_ACCESS_SPECIFIER_MAX_SIZE: i32 = 8;
pub const r#INCREMENTAL_RESULTS_PREIODICITY_RANGE_MIN: i32 = 1;
pub const r#INCREMENTAL_RESULTS_PREIODICITY_RANGE_MAX: i32 = 10;
pub const r#MAX_SEARCH_TIME_RANGE_MIN: i32 = 60;
pub const r#MAX_SEARCH_TIME_RANGE_MAX: i32 = 3600;
pub const r#SCAN_INTERVAL_RANGE_MIN: i32 = 5;
pub const r#SCAN_INTERVAL_RANGE_MAX: i32 = 300;
pub const r#SCAN_TYPE_ONE_SHOT: i32 = 0;
pub const r#SCAN_TYPE_PERIODIC: i32 = 1;
impl Default for r#NetworkScanRequest {
  fn default() -> Self {
    Self {
      r#type: 0,
      r#interval: 0,
      r#specifiers: Default::default(),
      r#maxSearchTime: 0,
      r#incrementalResults: false,
      r#incrementalResultsPeriodicity: 0,
      r#mccMncs: Default::default(),
    }
  }
}
impl binder::Parcelable for r#NetworkScanRequest {
  fn write_to_parcel(&self, parcel: &mut binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
    parcel.sized_write(|subparcel| {
      subparcel.write(&self.r#type)?;
      subparcel.write(&self.r#interval)?;
      subparcel.write(&self.r#specifiers)?;
      subparcel.write(&self.r#maxSearchTime)?;
      subparcel.write(&self.r#incrementalResults)?;
      subparcel.write(&self.r#incrementalResultsPeriodicity)?;
      subparcel.write(&self.r#mccMncs)?;
      Ok(())
    })
  }
  fn read_from_parcel(&mut self, parcel: &binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
    parcel.sized_read(|subparcel| {
      if subparcel.has_more_data() {
        self.r#type = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#interval = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#specifiers = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#maxSearchTime = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#incrementalResults = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#incrementalResultsPeriodicity = subparcel.read()?;
      }
      if subparcel.has_more_data() {
        self.r#mccMncs = subparcel.read()?;
      }
      Ok(())
    })
  }
}
binder::impl_serialize_for_parcelable!(r#NetworkScanRequest);
binder::impl_deserialize_for_parcelable!(r#NetworkScanRequest);
impl binder::binder_impl::ParcelableMetadata for r#NetworkScanRequest {
  fn get_descriptor() -> &'static str { "android.hardware.radio.network.NetworkScanRequest" }
  fn get_stability(&self) -> binder::binder_impl::Stability { binder::binder_impl::Stability::Vintf }
}
pub(crate) mod mangled {
 pub use super::r#NetworkScanRequest as _7_android_8_hardware_5_radio_7_network_18_NetworkScanRequest;
}
