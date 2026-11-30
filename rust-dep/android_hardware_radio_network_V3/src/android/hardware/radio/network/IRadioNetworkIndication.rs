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
#![allow(non_upper_case_globals)]
#![allow(non_snake_case)]
#[allow(unused_imports)] use binder::binder_impl::IBinderInternal;
use alloc::boxed::Box;
#[cfg(any(android_vndk, not(android_ndk)))]
const FLAG_PRIVATE_LOCAL: binder::binder_impl::TransactionFlags = binder::binder_impl::FLAG_PRIVATE_LOCAL;
#[cfg(not(any(android_vndk, not(android_ndk))))]
const FLAG_PRIVATE_LOCAL: binder::binder_impl::TransactionFlags = 0;
use binder::declare_binder_interface;
declare_binder_interface! {
  IRadioNetworkIndication["android.hardware.radio.network.IRadioNetworkIndication"] {
    native: BnRadioNetworkIndication(on_transact),
    proxy: BpRadioNetworkIndication {
      cached_version: core::sync::atomic::AtomicI32 = core::sync::atomic::AtomicI32::new(-1)
    },
    async: IRadioNetworkIndicationAsync(try_into_local_async),
    stability: binder::binder_impl::Stability::Vintf,
  }
}
pub trait IRadioNetworkIndication: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.network.IRadioNetworkIndication" }
  fn r#barringInfoChanged<'a, 'l1, 'l2, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cellIdentity: &'l1 crate::mangled::_7_android_8_hardware_5_radio_7_network_12_CellIdentity, _arg_barringInfos: &'l2 [crate::mangled::_7_android_8_hardware_5_radio_7_network_11_BarringInfo]) -> binder::Result<()>;
  fn r#cdmaPrlChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_version: i32) -> binder::Result<()>;
  fn r#cellInfoList<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_records: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_7_network_8_CellInfo]) -> binder::Result<()>;
  fn r#currentLinkCapacityEstimate<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_lce: &'l1 crate::mangled::_7_android_8_hardware_5_radio_7_network_20_LinkCapacityEstimate) -> binder::Result<()>;
  fn r#currentPhysicalChannelConfigs<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_configs: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_7_network_21_PhysicalChannelConfig]) -> binder::Result<()>;
  fn r#currentSignalStrength<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_signalStrength: &'l1 crate::mangled::_7_android_8_hardware_5_radio_7_network_14_SignalStrength) -> binder::Result<()>;
  fn r#imsNetworkStateChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()>;
  fn r#networkScanResult<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_result: &'l1 crate::mangled::_7_android_8_hardware_5_radio_7_network_17_NetworkScanResult) -> binder::Result<()>;
  fn r#networkStateChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()>;
  fn r#nitzTimeReceived<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_nitzTime: &'l1 str, _arg_receivedTimeMs: i64, _arg_ageMs: i64) -> binder::Result<()>;
  fn r#registrationFailed<'a, 'l1, 'l2, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cellIdentity: &'l1 crate::mangled::_7_android_8_hardware_5_radio_7_network_12_CellIdentity, _arg_chosenPlmn: &'l2 str, _arg_domain: i32, _arg_causeCode: i32, _arg_additionalCauseCode: i32) -> binder::Result<()>;
  fn r#restrictedStateChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_state: crate::mangled::_7_android_8_hardware_5_radio_7_network_20_PhoneRestrictedState) -> binder::Result<()>;
  fn r#suppSvcNotify<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_suppSvc: &'l1 crate::mangled::_7_android_8_hardware_5_radio_7_network_19_SuppSvcNotification) -> binder::Result<()>;
  fn r#voiceRadioTechChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_rat: crate::mangled::_7_android_8_hardware_5_radio_15_RadioTechnology) -> binder::Result<()>;
  fn r#emergencyNetworkScanResult<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_result: &'l1 crate::mangled::_7_android_8_hardware_5_radio_7_network_18_EmergencyRegResult) -> binder::Result<()>;
  fn r#cellularIdentifierDisclosed<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_disclosure: &'l1 crate::mangled::_7_android_8_hardware_5_radio_7_network_28_CellularIdentifierDisclosure) -> binder::Result<()>;
  fn r#securityAlgorithmsUpdated<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_securityAlgorithmUpdate: &'l1 crate::mangled::_7_android_8_hardware_5_radio_7_network_23_SecurityAlgorithmUpdate) -> binder::Result<()>;
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> {
    Ok(VERSION)
  }
  fn try_as_async_server<'a>(&'a self) -> Option<&'a (dyn IRadioNetworkIndicationAsyncServer + Send + Sync)> {
    None
  }
}
pub trait IRadioNetworkIndicationAsync<P>: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.network.IRadioNetworkIndication" }
  fn r#barringInfoChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cellIdentity: &'a crate::mangled::_7_android_8_hardware_5_radio_7_network_12_CellIdentity, _arg_barringInfos: &'a [crate::mangled::_7_android_8_hardware_5_radio_7_network_11_BarringInfo]) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#cdmaPrlChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_version: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#cellInfoList<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_records: &'a [crate::mangled::_7_android_8_hardware_5_radio_7_network_8_CellInfo]) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#currentLinkCapacityEstimate<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_lce: &'a crate::mangled::_7_android_8_hardware_5_radio_7_network_20_LinkCapacityEstimate) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#currentPhysicalChannelConfigs<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_configs: &'a [crate::mangled::_7_android_8_hardware_5_radio_7_network_21_PhysicalChannelConfig]) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#currentSignalStrength<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_signalStrength: &'a crate::mangled::_7_android_8_hardware_5_radio_7_network_14_SignalStrength) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#imsNetworkStateChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#networkScanResult<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_result: &'a crate::mangled::_7_android_8_hardware_5_radio_7_network_17_NetworkScanResult) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#networkStateChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#nitzTimeReceived<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_nitzTime: &'a str, _arg_receivedTimeMs: i64, _arg_ageMs: i64) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#registrationFailed<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cellIdentity: &'a crate::mangled::_7_android_8_hardware_5_radio_7_network_12_CellIdentity, _arg_chosenPlmn: &'a str, _arg_domain: i32, _arg_causeCode: i32, _arg_additionalCauseCode: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#restrictedStateChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_state: crate::mangled::_7_android_8_hardware_5_radio_7_network_20_PhoneRestrictedState) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#suppSvcNotify<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_suppSvc: &'a crate::mangled::_7_android_8_hardware_5_radio_7_network_19_SuppSvcNotification) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#voiceRadioTechChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_rat: crate::mangled::_7_android_8_hardware_5_radio_15_RadioTechnology) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#emergencyNetworkScanResult<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_result: &'a crate::mangled::_7_android_8_hardware_5_radio_7_network_18_EmergencyRegResult) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#cellularIdentifierDisclosed<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_disclosure: &'a crate::mangled::_7_android_8_hardware_5_radio_7_network_28_CellularIdentifierDisclosure) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#securityAlgorithmsUpdated<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_securityAlgorithmUpdate: &'a crate::mangled::_7_android_8_hardware_5_radio_7_network_23_SecurityAlgorithmUpdate) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::BoxFuture<'a, binder::Result<i32>> {
    Box::pin(async move { Ok(VERSION) })
  }
}
#[::async_trait::async_trait]
pub trait IRadioNetworkIndicationAsyncServer: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.network.IRadioNetworkIndication" }
  async fn r#barringInfoChanged<'a, 'l1, 'l2, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cellIdentity: &'l1 crate::mangled::_7_android_8_hardware_5_radio_7_network_12_CellIdentity, _arg_barringInfos: &'l2 [crate::mangled::_7_android_8_hardware_5_radio_7_network_11_BarringInfo]) -> binder::Result<()>;
  async fn r#cdmaPrlChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_version: i32) -> binder::Result<()>;
  async fn r#cellInfoList<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_records: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_7_network_8_CellInfo]) -> binder::Result<()>;
  async fn r#currentLinkCapacityEstimate<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_lce: &'l1 crate::mangled::_7_android_8_hardware_5_radio_7_network_20_LinkCapacityEstimate) -> binder::Result<()>;
  async fn r#currentPhysicalChannelConfigs<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_configs: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_7_network_21_PhysicalChannelConfig]) -> binder::Result<()>;
  async fn r#currentSignalStrength<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_signalStrength: &'l1 crate::mangled::_7_android_8_hardware_5_radio_7_network_14_SignalStrength) -> binder::Result<()>;
  async fn r#imsNetworkStateChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()>;
  async fn r#networkScanResult<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_result: &'l1 crate::mangled::_7_android_8_hardware_5_radio_7_network_17_NetworkScanResult) -> binder::Result<()>;
  async fn r#networkStateChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()>;
  async fn r#nitzTimeReceived<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_nitzTime: &'l1 str, _arg_receivedTimeMs: i64, _arg_ageMs: i64) -> binder::Result<()>;
  async fn r#registrationFailed<'a, 'l1, 'l2, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cellIdentity: &'l1 crate::mangled::_7_android_8_hardware_5_radio_7_network_12_CellIdentity, _arg_chosenPlmn: &'l2 str, _arg_domain: i32, _arg_causeCode: i32, _arg_additionalCauseCode: i32) -> binder::Result<()>;
  async fn r#restrictedStateChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_state: crate::mangled::_7_android_8_hardware_5_radio_7_network_20_PhoneRestrictedState) -> binder::Result<()>;
  async fn r#suppSvcNotify<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_suppSvc: &'l1 crate::mangled::_7_android_8_hardware_5_radio_7_network_19_SuppSvcNotification) -> binder::Result<()>;
  async fn r#voiceRadioTechChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_rat: crate::mangled::_7_android_8_hardware_5_radio_15_RadioTechnology) -> binder::Result<()>;
  async fn r#emergencyNetworkScanResult<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_result: &'l1 crate::mangled::_7_android_8_hardware_5_radio_7_network_18_EmergencyRegResult) -> binder::Result<()>;
  async fn r#cellularIdentifierDisclosed<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_disclosure: &'l1 crate::mangled::_7_android_8_hardware_5_radio_7_network_28_CellularIdentifierDisclosure) -> binder::Result<()>;
  async fn r#securityAlgorithmsUpdated<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_securityAlgorithmUpdate: &'l1 crate::mangled::_7_android_8_hardware_5_radio_7_network_23_SecurityAlgorithmUpdate) -> binder::Result<()>;
}
impl BnRadioNetworkIndication {
  /// Create a new async binder service.
  pub fn new_async_binder<T, R>(inner: T, rt: R, features: binder::BinderFeatures) -> binder::Strong<dyn IRadioNetworkIndication>
  where
    T: IRadioNetworkIndicationAsyncServer + binder::Interface + Send + Sync + 'static,
    R: binder::binder_impl::BinderAsyncRuntime + Send + Sync + 'static,
  {
    struct Wrapper<T, R> {
      _inner: T,
      _rt: R,
    }
    impl<T, R> binder::Interface for Wrapper<T, R> where T: binder::Interface, R: Send + Sync + 'static {
      fn as_binder(&self) -> binder::SpIBinder { self._inner.as_binder() }
      #[cfg(feature = "std")]
      fn dump(&self, _writer: &mut dyn std::io::Write, _args: &[&std::ffi::CStr]) -> core::result::Result<(), binder::StatusCode> { self._inner.dump(_writer, _args) }
    }
    impl<T, R> IRadioNetworkIndication for Wrapper<T, R>
    where
      T: IRadioNetworkIndicationAsyncServer + Send + Sync + 'static,
      R: binder::binder_impl::BinderAsyncRuntime + Send + Sync + 'static,
    {
      fn r#barringInfoChanged<'a, 'l1, 'l2, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cellIdentity: &'l1 crate::mangled::_7_android_8_hardware_5_radio_7_network_12_CellIdentity, _arg_barringInfos: &'l2 [crate::mangled::_7_android_8_hardware_5_radio_7_network_11_BarringInfo]) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#barringInfoChanged(_arg_type, _arg_cellIdentity, _arg_barringInfos))
      }
      fn r#cdmaPrlChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_version: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#cdmaPrlChanged(_arg_type, _arg_version))
      }
      fn r#cellInfoList<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_records: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_7_network_8_CellInfo]) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#cellInfoList(_arg_type, _arg_records))
      }
      fn r#currentLinkCapacityEstimate<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_lce: &'l1 crate::mangled::_7_android_8_hardware_5_radio_7_network_20_LinkCapacityEstimate) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#currentLinkCapacityEstimate(_arg_type, _arg_lce))
      }
      fn r#currentPhysicalChannelConfigs<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_configs: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_7_network_21_PhysicalChannelConfig]) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#currentPhysicalChannelConfigs(_arg_type, _arg_configs))
      }
      fn r#currentSignalStrength<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_signalStrength: &'l1 crate::mangled::_7_android_8_hardware_5_radio_7_network_14_SignalStrength) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#currentSignalStrength(_arg_type, _arg_signalStrength))
      }
      fn r#imsNetworkStateChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#imsNetworkStateChanged(_arg_type))
      }
      fn r#networkScanResult<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_result: &'l1 crate::mangled::_7_android_8_hardware_5_radio_7_network_17_NetworkScanResult) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#networkScanResult(_arg_type, _arg_result))
      }
      fn r#networkStateChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#networkStateChanged(_arg_type))
      }
      fn r#nitzTimeReceived<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_nitzTime: &'l1 str, _arg_receivedTimeMs: i64, _arg_ageMs: i64) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#nitzTimeReceived(_arg_type, _arg_nitzTime, _arg_receivedTimeMs, _arg_ageMs))
      }
      fn r#registrationFailed<'a, 'l1, 'l2, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cellIdentity: &'l1 crate::mangled::_7_android_8_hardware_5_radio_7_network_12_CellIdentity, _arg_chosenPlmn: &'l2 str, _arg_domain: i32, _arg_causeCode: i32, _arg_additionalCauseCode: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#registrationFailed(_arg_type, _arg_cellIdentity, _arg_chosenPlmn, _arg_domain, _arg_causeCode, _arg_additionalCauseCode))
      }
      fn r#restrictedStateChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_state: crate::mangled::_7_android_8_hardware_5_radio_7_network_20_PhoneRestrictedState) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#restrictedStateChanged(_arg_type, _arg_state))
      }
      fn r#suppSvcNotify<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_suppSvc: &'l1 crate::mangled::_7_android_8_hardware_5_radio_7_network_19_SuppSvcNotification) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#suppSvcNotify(_arg_type, _arg_suppSvc))
      }
      fn r#voiceRadioTechChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_rat: crate::mangled::_7_android_8_hardware_5_radio_15_RadioTechnology) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#voiceRadioTechChanged(_arg_type, _arg_rat))
      }
      fn r#emergencyNetworkScanResult<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_result: &'l1 crate::mangled::_7_android_8_hardware_5_radio_7_network_18_EmergencyRegResult) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#emergencyNetworkScanResult(_arg_type, _arg_result))
      }
      fn r#cellularIdentifierDisclosed<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_disclosure: &'l1 crate::mangled::_7_android_8_hardware_5_radio_7_network_28_CellularIdentifierDisclosure) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#cellularIdentifierDisclosed(_arg_type, _arg_disclosure))
      }
      fn r#securityAlgorithmsUpdated<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_securityAlgorithmUpdate: &'l1 crate::mangled::_7_android_8_hardware_5_radio_7_network_23_SecurityAlgorithmUpdate) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#securityAlgorithmsUpdated(_arg_type, _arg_securityAlgorithmUpdate))
      }
      fn try_as_async_server(&self) -> Option<&(dyn IRadioNetworkIndicationAsyncServer + Send + Sync)> {
        Some(&self._inner)
      }
    }
    let wrapped = Wrapper { _inner: inner, _rt: rt };
    Self::new_binder(wrapped, features)
  }
  pub fn try_into_local_async<P: binder::BinderAsyncPool + 'static>(_native: binder::binder_impl::Binder<Self>) -> Option<binder::Strong<dyn IRadioNetworkIndicationAsync<P>>> {
    struct Wrapper {
      _native: binder::binder_impl::Binder<BnRadioNetworkIndication>
    }
    impl binder::Interface for Wrapper {}
    impl<P: binder::BinderAsyncPool> IRadioNetworkIndicationAsync<P> for Wrapper {
      fn r#barringInfoChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cellIdentity: &'a crate::mangled::_7_android_8_hardware_5_radio_7_network_12_CellIdentity, _arg_barringInfos: &'a [crate::mangled::_7_android_8_hardware_5_radio_7_network_11_BarringInfo]) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#barringInfoChanged(_arg_type, _arg_cellIdentity, _arg_barringInfos))
      }
      fn r#cdmaPrlChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_version: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#cdmaPrlChanged(_arg_type, _arg_version))
      }
      fn r#cellInfoList<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_records: &'a [crate::mangled::_7_android_8_hardware_5_radio_7_network_8_CellInfo]) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#cellInfoList(_arg_type, _arg_records))
      }
      fn r#currentLinkCapacityEstimate<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_lce: &'a crate::mangled::_7_android_8_hardware_5_radio_7_network_20_LinkCapacityEstimate) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#currentLinkCapacityEstimate(_arg_type, _arg_lce))
      }
      fn r#currentPhysicalChannelConfigs<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_configs: &'a [crate::mangled::_7_android_8_hardware_5_radio_7_network_21_PhysicalChannelConfig]) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#currentPhysicalChannelConfigs(_arg_type, _arg_configs))
      }
      fn r#currentSignalStrength<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_signalStrength: &'a crate::mangled::_7_android_8_hardware_5_radio_7_network_14_SignalStrength) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#currentSignalStrength(_arg_type, _arg_signalStrength))
      }
      fn r#imsNetworkStateChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#imsNetworkStateChanged(_arg_type))
      }
      fn r#networkScanResult<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_result: &'a crate::mangled::_7_android_8_hardware_5_radio_7_network_17_NetworkScanResult) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#networkScanResult(_arg_type, _arg_result))
      }
      fn r#networkStateChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#networkStateChanged(_arg_type))
      }
      fn r#nitzTimeReceived<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_nitzTime: &'a str, _arg_receivedTimeMs: i64, _arg_ageMs: i64) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#nitzTimeReceived(_arg_type, _arg_nitzTime, _arg_receivedTimeMs, _arg_ageMs))
      }
      fn r#registrationFailed<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cellIdentity: &'a crate::mangled::_7_android_8_hardware_5_radio_7_network_12_CellIdentity, _arg_chosenPlmn: &'a str, _arg_domain: i32, _arg_causeCode: i32, _arg_additionalCauseCode: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#registrationFailed(_arg_type, _arg_cellIdentity, _arg_chosenPlmn, _arg_domain, _arg_causeCode, _arg_additionalCauseCode))
      }
      fn r#restrictedStateChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_state: crate::mangled::_7_android_8_hardware_5_radio_7_network_20_PhoneRestrictedState) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#restrictedStateChanged(_arg_type, _arg_state))
      }
      fn r#suppSvcNotify<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_suppSvc: &'a crate::mangled::_7_android_8_hardware_5_radio_7_network_19_SuppSvcNotification) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#suppSvcNotify(_arg_type, _arg_suppSvc))
      }
      fn r#voiceRadioTechChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_rat: crate::mangled::_7_android_8_hardware_5_radio_15_RadioTechnology) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#voiceRadioTechChanged(_arg_type, _arg_rat))
      }
      fn r#emergencyNetworkScanResult<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_result: &'a crate::mangled::_7_android_8_hardware_5_radio_7_network_18_EmergencyRegResult) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#emergencyNetworkScanResult(_arg_type, _arg_result))
      }
      fn r#cellularIdentifierDisclosed<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_disclosure: &'a crate::mangled::_7_android_8_hardware_5_radio_7_network_28_CellularIdentifierDisclosure) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#cellularIdentifierDisclosed(_arg_type, _arg_disclosure))
      }
      fn r#securityAlgorithmsUpdated<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_securityAlgorithmUpdate: &'a crate::mangled::_7_android_8_hardware_5_radio_7_network_23_SecurityAlgorithmUpdate) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#securityAlgorithmsUpdated(_arg_type, _arg_securityAlgorithmUpdate))
      }
    }
    if _native.try_as_async_server().is_some() {
      Some(binder::Strong::new(Box::new(Wrapper { _native }) as Box<dyn IRadioNetworkIndicationAsync<P>>))
    } else {
      None
    }
  }
}
pub mod transactions {
  pub const r#barringInfoChanged: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 0;
  pub const r#cdmaPrlChanged: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 1;
  pub const r#cellInfoList: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 2;
  pub const r#currentLinkCapacityEstimate: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 3;
  pub const r#currentPhysicalChannelConfigs: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 4;
  pub const r#currentSignalStrength: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 5;
  pub const r#imsNetworkStateChanged: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 6;
  pub const r#networkScanResult: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 7;
  pub const r#networkStateChanged: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 8;
  pub const r#nitzTimeReceived: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 9;
  pub const r#registrationFailed: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 10;
  pub const r#restrictedStateChanged: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 11;
  pub const r#suppSvcNotify: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 12;
  pub const r#voiceRadioTechChanged: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 13;
  pub const r#emergencyNetworkScanResult: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 14;
  pub const r#cellularIdentifierDisclosed: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 15;
  pub const r#securityAlgorithmsUpdated: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 16;
  pub const r#getInterfaceVersion: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 16777214;
}
pub const VERSION: i32 = 3;
impl BpRadioNetworkIndication {
  fn build_parcel_barringInfoChanged(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cellIdentity: &crate::mangled::_7_android_8_hardware_5_radio_7_network_12_CellIdentity, _arg_barringInfos: &[crate::mangled::_7_android_8_hardware_5_radio_7_network_11_BarringInfo]) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_type)?;
    aidl_data.write(_arg_cellIdentity)?;
    aidl_data.write(_arg_barringInfos)?;
    Ok(aidl_data)
  }
  fn read_response_barringInfoChanged(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cellIdentity: &crate::mangled::_7_android_8_hardware_5_radio_7_network_12_CellIdentity, _arg_barringInfos: &[crate::mangled::_7_android_8_hardware_5_radio_7_network_11_BarringInfo], _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_cdmaPrlChanged(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_version: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_type)?;
    aidl_data.write(&_arg_version)?;
    Ok(aidl_data)
  }
  fn read_response_cdmaPrlChanged(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_version: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_cellInfoList(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_records: &[crate::mangled::_7_android_8_hardware_5_radio_7_network_8_CellInfo]) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_type)?;
    aidl_data.write(_arg_records)?;
    Ok(aidl_data)
  }
  fn read_response_cellInfoList(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_records: &[crate::mangled::_7_android_8_hardware_5_radio_7_network_8_CellInfo], _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_currentLinkCapacityEstimate(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_lce: &crate::mangled::_7_android_8_hardware_5_radio_7_network_20_LinkCapacityEstimate) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_type)?;
    aidl_data.write(_arg_lce)?;
    Ok(aidl_data)
  }
  fn read_response_currentLinkCapacityEstimate(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_lce: &crate::mangled::_7_android_8_hardware_5_radio_7_network_20_LinkCapacityEstimate, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_currentPhysicalChannelConfigs(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_configs: &[crate::mangled::_7_android_8_hardware_5_radio_7_network_21_PhysicalChannelConfig]) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_type)?;
    aidl_data.write(_arg_configs)?;
    Ok(aidl_data)
  }
  fn read_response_currentPhysicalChannelConfigs(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_configs: &[crate::mangled::_7_android_8_hardware_5_radio_7_network_21_PhysicalChannelConfig], _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_currentSignalStrength(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_signalStrength: &crate::mangled::_7_android_8_hardware_5_radio_7_network_14_SignalStrength) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_type)?;
    aidl_data.write(_arg_signalStrength)?;
    Ok(aidl_data)
  }
  fn read_response_currentSignalStrength(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_signalStrength: &crate::mangled::_7_android_8_hardware_5_radio_7_network_14_SignalStrength, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_imsNetworkStateChanged(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_type)?;
    Ok(aidl_data)
  }
  fn read_response_imsNetworkStateChanged(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_networkScanResult(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_result: &crate::mangled::_7_android_8_hardware_5_radio_7_network_17_NetworkScanResult) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_type)?;
    aidl_data.write(_arg_result)?;
    Ok(aidl_data)
  }
  fn read_response_networkScanResult(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_result: &crate::mangled::_7_android_8_hardware_5_radio_7_network_17_NetworkScanResult, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_networkStateChanged(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_type)?;
    Ok(aidl_data)
  }
  fn read_response_networkStateChanged(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_nitzTimeReceived(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_nitzTime: &str, _arg_receivedTimeMs: i64, _arg_ageMs: i64) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_type)?;
    aidl_data.write(_arg_nitzTime)?;
    aidl_data.write(&_arg_receivedTimeMs)?;
    aidl_data.write(&_arg_ageMs)?;
    Ok(aidl_data)
  }
  fn read_response_nitzTimeReceived(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_nitzTime: &str, _arg_receivedTimeMs: i64, _arg_ageMs: i64, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_registrationFailed(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cellIdentity: &crate::mangled::_7_android_8_hardware_5_radio_7_network_12_CellIdentity, _arg_chosenPlmn: &str, _arg_domain: i32, _arg_causeCode: i32, _arg_additionalCauseCode: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_type)?;
    aidl_data.write(_arg_cellIdentity)?;
    aidl_data.write(_arg_chosenPlmn)?;
    aidl_data.write(&_arg_domain)?;
    aidl_data.write(&_arg_causeCode)?;
    aidl_data.write(&_arg_additionalCauseCode)?;
    Ok(aidl_data)
  }
  fn read_response_registrationFailed(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cellIdentity: &crate::mangled::_7_android_8_hardware_5_radio_7_network_12_CellIdentity, _arg_chosenPlmn: &str, _arg_domain: i32, _arg_causeCode: i32, _arg_additionalCauseCode: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_restrictedStateChanged(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_state: crate::mangled::_7_android_8_hardware_5_radio_7_network_20_PhoneRestrictedState) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_type)?;
    aidl_data.write(&_arg_state)?;
    Ok(aidl_data)
  }
  fn read_response_restrictedStateChanged(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_state: crate::mangled::_7_android_8_hardware_5_radio_7_network_20_PhoneRestrictedState, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_suppSvcNotify(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_suppSvc: &crate::mangled::_7_android_8_hardware_5_radio_7_network_19_SuppSvcNotification) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_type)?;
    aidl_data.write(_arg_suppSvc)?;
    Ok(aidl_data)
  }
  fn read_response_suppSvcNotify(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_suppSvc: &crate::mangled::_7_android_8_hardware_5_radio_7_network_19_SuppSvcNotification, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_voiceRadioTechChanged(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_rat: crate::mangled::_7_android_8_hardware_5_radio_15_RadioTechnology) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_type)?;
    aidl_data.write(&_arg_rat)?;
    Ok(aidl_data)
  }
  fn read_response_voiceRadioTechChanged(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_rat: crate::mangled::_7_android_8_hardware_5_radio_15_RadioTechnology, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_emergencyNetworkScanResult(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_result: &crate::mangled::_7_android_8_hardware_5_radio_7_network_18_EmergencyRegResult) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_type)?;
    aidl_data.write(_arg_result)?;
    Ok(aidl_data)
  }
  fn read_response_emergencyNetworkScanResult(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_result: &crate::mangled::_7_android_8_hardware_5_radio_7_network_18_EmergencyRegResult, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_cellularIdentifierDisclosed(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_disclosure: &crate::mangled::_7_android_8_hardware_5_radio_7_network_28_CellularIdentifierDisclosure) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_type)?;
    aidl_data.write(_arg_disclosure)?;
    Ok(aidl_data)
  }
  fn read_response_cellularIdentifierDisclosed(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_disclosure: &crate::mangled::_7_android_8_hardware_5_radio_7_network_28_CellularIdentifierDisclosure, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_securityAlgorithmsUpdated(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_securityAlgorithmUpdate: &crate::mangled::_7_android_8_hardware_5_radio_7_network_23_SecurityAlgorithmUpdate) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_type)?;
    aidl_data.write(_arg_securityAlgorithmUpdate)?;
    Ok(aidl_data)
  }
  fn read_response_securityAlgorithmsUpdated(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_securityAlgorithmUpdate: &crate::mangled::_7_android_8_hardware_5_radio_7_network_23_SecurityAlgorithmUpdate, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getInterfaceVersion(&self) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    Ok(aidl_data)
  }
  fn read_response_getInterfaceVersion(&self, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<i32> {
    let _aidl_reply = _aidl_reply?;
    let _aidl_status: binder::Status = _aidl_reply.read()?;
    if !_aidl_status.is_ok() { return Err(_aidl_status); }
    let _aidl_return: i32 = _aidl_reply.read()?;
    self.cached_version.store(_aidl_return, core::sync::atomic::Ordering::Relaxed);
    Ok(_aidl_return)
  }
}
impl IRadioNetworkIndication for BpRadioNetworkIndication {
  fn r#barringInfoChanged<'a, 'l1, 'l2, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cellIdentity: &'l1 crate::mangled::_7_android_8_hardware_5_radio_7_network_12_CellIdentity, _arg_barringInfos: &'l2 [crate::mangled::_7_android_8_hardware_5_radio_7_network_11_BarringInfo]) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_barringInfoChanged(_arg_type, _arg_cellIdentity, _arg_barringInfos)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#barringInfoChanged, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_barringInfoChanged(_arg_type, _arg_cellIdentity, _arg_barringInfos, _aidl_reply)
  }
  fn r#cdmaPrlChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_version: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_cdmaPrlChanged(_arg_type, _arg_version)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#cdmaPrlChanged, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_cdmaPrlChanged(_arg_type, _arg_version, _aidl_reply)
  }
  fn r#cellInfoList<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_records: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_7_network_8_CellInfo]) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_cellInfoList(_arg_type, _arg_records)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#cellInfoList, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_cellInfoList(_arg_type, _arg_records, _aidl_reply)
  }
  fn r#currentLinkCapacityEstimate<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_lce: &'l1 crate::mangled::_7_android_8_hardware_5_radio_7_network_20_LinkCapacityEstimate) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_currentLinkCapacityEstimate(_arg_type, _arg_lce)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#currentLinkCapacityEstimate, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_currentLinkCapacityEstimate(_arg_type, _arg_lce, _aidl_reply)
  }
  fn r#currentPhysicalChannelConfigs<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_configs: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_7_network_21_PhysicalChannelConfig]) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_currentPhysicalChannelConfigs(_arg_type, _arg_configs)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#currentPhysicalChannelConfigs, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_currentPhysicalChannelConfigs(_arg_type, _arg_configs, _aidl_reply)
  }
  fn r#currentSignalStrength<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_signalStrength: &'l1 crate::mangled::_7_android_8_hardware_5_radio_7_network_14_SignalStrength) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_currentSignalStrength(_arg_type, _arg_signalStrength)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#currentSignalStrength, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_currentSignalStrength(_arg_type, _arg_signalStrength, _aidl_reply)
  }
  fn r#imsNetworkStateChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_imsNetworkStateChanged(_arg_type)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#imsNetworkStateChanged, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_imsNetworkStateChanged(_arg_type, _aidl_reply)
  }
  fn r#networkScanResult<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_result: &'l1 crate::mangled::_7_android_8_hardware_5_radio_7_network_17_NetworkScanResult) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_networkScanResult(_arg_type, _arg_result)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#networkScanResult, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_networkScanResult(_arg_type, _arg_result, _aidl_reply)
  }
  fn r#networkStateChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_networkStateChanged(_arg_type)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#networkStateChanged, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_networkStateChanged(_arg_type, _aidl_reply)
  }
  fn r#nitzTimeReceived<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_nitzTime: &'l1 str, _arg_receivedTimeMs: i64, _arg_ageMs: i64) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_nitzTimeReceived(_arg_type, _arg_nitzTime, _arg_receivedTimeMs, _arg_ageMs)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#nitzTimeReceived, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_nitzTimeReceived(_arg_type, _arg_nitzTime, _arg_receivedTimeMs, _arg_ageMs, _aidl_reply)
  }
  fn r#registrationFailed<'a, 'l1, 'l2, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cellIdentity: &'l1 crate::mangled::_7_android_8_hardware_5_radio_7_network_12_CellIdentity, _arg_chosenPlmn: &'l2 str, _arg_domain: i32, _arg_causeCode: i32, _arg_additionalCauseCode: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_registrationFailed(_arg_type, _arg_cellIdentity, _arg_chosenPlmn, _arg_domain, _arg_causeCode, _arg_additionalCauseCode)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#registrationFailed, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_registrationFailed(_arg_type, _arg_cellIdentity, _arg_chosenPlmn, _arg_domain, _arg_causeCode, _arg_additionalCauseCode, _aidl_reply)
  }
  fn r#restrictedStateChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_state: crate::mangled::_7_android_8_hardware_5_radio_7_network_20_PhoneRestrictedState) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_restrictedStateChanged(_arg_type, _arg_state)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#restrictedStateChanged, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_restrictedStateChanged(_arg_type, _arg_state, _aidl_reply)
  }
  fn r#suppSvcNotify<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_suppSvc: &'l1 crate::mangled::_7_android_8_hardware_5_radio_7_network_19_SuppSvcNotification) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_suppSvcNotify(_arg_type, _arg_suppSvc)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#suppSvcNotify, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_suppSvcNotify(_arg_type, _arg_suppSvc, _aidl_reply)
  }
  fn r#voiceRadioTechChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_rat: crate::mangled::_7_android_8_hardware_5_radio_15_RadioTechnology) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_voiceRadioTechChanged(_arg_type, _arg_rat)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#voiceRadioTechChanged, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_voiceRadioTechChanged(_arg_type, _arg_rat, _aidl_reply)
  }
  fn r#emergencyNetworkScanResult<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_result: &'l1 crate::mangled::_7_android_8_hardware_5_radio_7_network_18_EmergencyRegResult) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_emergencyNetworkScanResult(_arg_type, _arg_result)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#emergencyNetworkScanResult, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_emergencyNetworkScanResult(_arg_type, _arg_result, _aidl_reply)
  }
  fn r#cellularIdentifierDisclosed<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_disclosure: &'l1 crate::mangled::_7_android_8_hardware_5_radio_7_network_28_CellularIdentifierDisclosure) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_cellularIdentifierDisclosed(_arg_type, _arg_disclosure)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#cellularIdentifierDisclosed, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_cellularIdentifierDisclosed(_arg_type, _arg_disclosure, _aidl_reply)
  }
  fn r#securityAlgorithmsUpdated<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_securityAlgorithmUpdate: &'l1 crate::mangled::_7_android_8_hardware_5_radio_7_network_23_SecurityAlgorithmUpdate) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_securityAlgorithmsUpdated(_arg_type, _arg_securityAlgorithmUpdate)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#securityAlgorithmsUpdated, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_securityAlgorithmsUpdated(_arg_type, _arg_securityAlgorithmUpdate, _aidl_reply)
  }
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> {
    let _aidl_version = self.cached_version.load(core::sync::atomic::Ordering::Relaxed);
    if _aidl_version != -1 { return Ok(_aidl_version); }
    let _aidl_data = self.build_parcel_getInterfaceVersion()?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getInterfaceVersion, _aidl_data, FLAG_PRIVATE_LOCAL);
    self.read_response_getInterfaceVersion(_aidl_reply)
  }
}
impl<P: binder::BinderAsyncPool> IRadioNetworkIndicationAsync<P> for BpRadioNetworkIndication {
  fn r#barringInfoChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cellIdentity: &'a crate::mangled::_7_android_8_hardware_5_radio_7_network_12_CellIdentity, _arg_barringInfos: &'a [crate::mangled::_7_android_8_hardware_5_radio_7_network_11_BarringInfo]) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_barringInfoChanged(_arg_type, _arg_cellIdentity, _arg_barringInfos) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#barringInfoChanged, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_barringInfoChanged(_arg_type, _arg_cellIdentity, _arg_barringInfos, _aidl_reply)
      }
    )
  }
  fn r#cdmaPrlChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_version: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_cdmaPrlChanged(_arg_type, _arg_version) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#cdmaPrlChanged, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_cdmaPrlChanged(_arg_type, _arg_version, _aidl_reply)
      }
    )
  }
  fn r#cellInfoList<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_records: &'a [crate::mangled::_7_android_8_hardware_5_radio_7_network_8_CellInfo]) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_cellInfoList(_arg_type, _arg_records) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#cellInfoList, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_cellInfoList(_arg_type, _arg_records, _aidl_reply)
      }
    )
  }
  fn r#currentLinkCapacityEstimate<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_lce: &'a crate::mangled::_7_android_8_hardware_5_radio_7_network_20_LinkCapacityEstimate) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_currentLinkCapacityEstimate(_arg_type, _arg_lce) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#currentLinkCapacityEstimate, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_currentLinkCapacityEstimate(_arg_type, _arg_lce, _aidl_reply)
      }
    )
  }
  fn r#currentPhysicalChannelConfigs<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_configs: &'a [crate::mangled::_7_android_8_hardware_5_radio_7_network_21_PhysicalChannelConfig]) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_currentPhysicalChannelConfigs(_arg_type, _arg_configs) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#currentPhysicalChannelConfigs, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_currentPhysicalChannelConfigs(_arg_type, _arg_configs, _aidl_reply)
      }
    )
  }
  fn r#currentSignalStrength<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_signalStrength: &'a crate::mangled::_7_android_8_hardware_5_radio_7_network_14_SignalStrength) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_currentSignalStrength(_arg_type, _arg_signalStrength) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#currentSignalStrength, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_currentSignalStrength(_arg_type, _arg_signalStrength, _aidl_reply)
      }
    )
  }
  fn r#imsNetworkStateChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_imsNetworkStateChanged(_arg_type) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#imsNetworkStateChanged, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_imsNetworkStateChanged(_arg_type, _aidl_reply)
      }
    )
  }
  fn r#networkScanResult<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_result: &'a crate::mangled::_7_android_8_hardware_5_radio_7_network_17_NetworkScanResult) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_networkScanResult(_arg_type, _arg_result) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#networkScanResult, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_networkScanResult(_arg_type, _arg_result, _aidl_reply)
      }
    )
  }
  fn r#networkStateChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_networkStateChanged(_arg_type) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#networkStateChanged, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_networkStateChanged(_arg_type, _aidl_reply)
      }
    )
  }
  fn r#nitzTimeReceived<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_nitzTime: &'a str, _arg_receivedTimeMs: i64, _arg_ageMs: i64) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_nitzTimeReceived(_arg_type, _arg_nitzTime, _arg_receivedTimeMs, _arg_ageMs) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#nitzTimeReceived, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_nitzTimeReceived(_arg_type, _arg_nitzTime, _arg_receivedTimeMs, _arg_ageMs, _aidl_reply)
      }
    )
  }
  fn r#registrationFailed<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cellIdentity: &'a crate::mangled::_7_android_8_hardware_5_radio_7_network_12_CellIdentity, _arg_chosenPlmn: &'a str, _arg_domain: i32, _arg_causeCode: i32, _arg_additionalCauseCode: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_registrationFailed(_arg_type, _arg_cellIdentity, _arg_chosenPlmn, _arg_domain, _arg_causeCode, _arg_additionalCauseCode) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#registrationFailed, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_registrationFailed(_arg_type, _arg_cellIdentity, _arg_chosenPlmn, _arg_domain, _arg_causeCode, _arg_additionalCauseCode, _aidl_reply)
      }
    )
  }
  fn r#restrictedStateChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_state: crate::mangled::_7_android_8_hardware_5_radio_7_network_20_PhoneRestrictedState) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_restrictedStateChanged(_arg_type, _arg_state) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#restrictedStateChanged, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_restrictedStateChanged(_arg_type, _arg_state, _aidl_reply)
      }
    )
  }
  fn r#suppSvcNotify<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_suppSvc: &'a crate::mangled::_7_android_8_hardware_5_radio_7_network_19_SuppSvcNotification) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_suppSvcNotify(_arg_type, _arg_suppSvc) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#suppSvcNotify, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_suppSvcNotify(_arg_type, _arg_suppSvc, _aidl_reply)
      }
    )
  }
  fn r#voiceRadioTechChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_rat: crate::mangled::_7_android_8_hardware_5_radio_15_RadioTechnology) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_voiceRadioTechChanged(_arg_type, _arg_rat) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#voiceRadioTechChanged, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_voiceRadioTechChanged(_arg_type, _arg_rat, _aidl_reply)
      }
    )
  }
  fn r#emergencyNetworkScanResult<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_result: &'a crate::mangled::_7_android_8_hardware_5_radio_7_network_18_EmergencyRegResult) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_emergencyNetworkScanResult(_arg_type, _arg_result) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#emergencyNetworkScanResult, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_emergencyNetworkScanResult(_arg_type, _arg_result, _aidl_reply)
      }
    )
  }
  fn r#cellularIdentifierDisclosed<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_disclosure: &'a crate::mangled::_7_android_8_hardware_5_radio_7_network_28_CellularIdentifierDisclosure) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_cellularIdentifierDisclosed(_arg_type, _arg_disclosure) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#cellularIdentifierDisclosed, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_cellularIdentifierDisclosed(_arg_type, _arg_disclosure, _aidl_reply)
      }
    )
  }
  fn r#securityAlgorithmsUpdated<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_securityAlgorithmUpdate: &'a crate::mangled::_7_android_8_hardware_5_radio_7_network_23_SecurityAlgorithmUpdate) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_securityAlgorithmsUpdated(_arg_type, _arg_securityAlgorithmUpdate) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#securityAlgorithmsUpdated, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_securityAlgorithmsUpdated(_arg_type, _arg_securityAlgorithmUpdate, _aidl_reply)
      }
    )
  }
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::BoxFuture<'a, binder::Result<i32>> {
    let _aidl_version = self.cached_version.load(core::sync::atomic::Ordering::Relaxed);
    if _aidl_version != -1 { return Box::pin(core::future::ready(Ok(_aidl_version))); }
    let _aidl_data = match self.build_parcel_getInterfaceVersion() {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getInterfaceVersion, _aidl_data, FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getInterfaceVersion(_aidl_reply)
      }
    )
  }
}
impl IRadioNetworkIndication for binder::binder_impl::Binder<BnRadioNetworkIndication> {
  fn r#barringInfoChanged<'a, 'l1, 'l2, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cellIdentity: &'l1 crate::mangled::_7_android_8_hardware_5_radio_7_network_12_CellIdentity, _arg_barringInfos: &'l2 [crate::mangled::_7_android_8_hardware_5_radio_7_network_11_BarringInfo]) -> binder::Result<()> { self.0.r#barringInfoChanged(_arg_type, _arg_cellIdentity, _arg_barringInfos) }
  fn r#cdmaPrlChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_version: i32) -> binder::Result<()> { self.0.r#cdmaPrlChanged(_arg_type, _arg_version) }
  fn r#cellInfoList<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_records: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_7_network_8_CellInfo]) -> binder::Result<()> { self.0.r#cellInfoList(_arg_type, _arg_records) }
  fn r#currentLinkCapacityEstimate<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_lce: &'l1 crate::mangled::_7_android_8_hardware_5_radio_7_network_20_LinkCapacityEstimate) -> binder::Result<()> { self.0.r#currentLinkCapacityEstimate(_arg_type, _arg_lce) }
  fn r#currentPhysicalChannelConfigs<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_configs: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_7_network_21_PhysicalChannelConfig]) -> binder::Result<()> { self.0.r#currentPhysicalChannelConfigs(_arg_type, _arg_configs) }
  fn r#currentSignalStrength<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_signalStrength: &'l1 crate::mangled::_7_android_8_hardware_5_radio_7_network_14_SignalStrength) -> binder::Result<()> { self.0.r#currentSignalStrength(_arg_type, _arg_signalStrength) }
  fn r#imsNetworkStateChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()> { self.0.r#imsNetworkStateChanged(_arg_type) }
  fn r#networkScanResult<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_result: &'l1 crate::mangled::_7_android_8_hardware_5_radio_7_network_17_NetworkScanResult) -> binder::Result<()> { self.0.r#networkScanResult(_arg_type, _arg_result) }
  fn r#networkStateChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()> { self.0.r#networkStateChanged(_arg_type) }
  fn r#nitzTimeReceived<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_nitzTime: &'l1 str, _arg_receivedTimeMs: i64, _arg_ageMs: i64) -> binder::Result<()> { self.0.r#nitzTimeReceived(_arg_type, _arg_nitzTime, _arg_receivedTimeMs, _arg_ageMs) }
  fn r#registrationFailed<'a, 'l1, 'l2, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cellIdentity: &'l1 crate::mangled::_7_android_8_hardware_5_radio_7_network_12_CellIdentity, _arg_chosenPlmn: &'l2 str, _arg_domain: i32, _arg_causeCode: i32, _arg_additionalCauseCode: i32) -> binder::Result<()> { self.0.r#registrationFailed(_arg_type, _arg_cellIdentity, _arg_chosenPlmn, _arg_domain, _arg_causeCode, _arg_additionalCauseCode) }
  fn r#restrictedStateChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_state: crate::mangled::_7_android_8_hardware_5_radio_7_network_20_PhoneRestrictedState) -> binder::Result<()> { self.0.r#restrictedStateChanged(_arg_type, _arg_state) }
  fn r#suppSvcNotify<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_suppSvc: &'l1 crate::mangled::_7_android_8_hardware_5_radio_7_network_19_SuppSvcNotification) -> binder::Result<()> { self.0.r#suppSvcNotify(_arg_type, _arg_suppSvc) }
  fn r#voiceRadioTechChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_rat: crate::mangled::_7_android_8_hardware_5_radio_15_RadioTechnology) -> binder::Result<()> { self.0.r#voiceRadioTechChanged(_arg_type, _arg_rat) }
  fn r#emergencyNetworkScanResult<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_result: &'l1 crate::mangled::_7_android_8_hardware_5_radio_7_network_18_EmergencyRegResult) -> binder::Result<()> { self.0.r#emergencyNetworkScanResult(_arg_type, _arg_result) }
  fn r#cellularIdentifierDisclosed<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_disclosure: &'l1 crate::mangled::_7_android_8_hardware_5_radio_7_network_28_CellularIdentifierDisclosure) -> binder::Result<()> { self.0.r#cellularIdentifierDisclosed(_arg_type, _arg_disclosure) }
  fn r#securityAlgorithmsUpdated<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_securityAlgorithmUpdate: &'l1 crate::mangled::_7_android_8_hardware_5_radio_7_network_23_SecurityAlgorithmUpdate) -> binder::Result<()> { self.0.r#securityAlgorithmsUpdated(_arg_type, _arg_securityAlgorithmUpdate) }
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> { self.0.r#getInterfaceVersion() }
}
fn on_transact(_aidl_service: &dyn IRadioNetworkIndication, _aidl_code: binder::binder_impl::TransactionCode, _aidl_data: &binder::binder_impl::BorrowedParcel<'_>, _aidl_reply: &mut binder::binder_impl::BorrowedParcel<'_>) -> core::result::Result<(), binder::StatusCode> {
  match _aidl_code {
    transactions::r#barringInfoChanged => {
      let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
      let _arg_cellIdentity: crate::mangled::_7_android_8_hardware_5_radio_7_network_12_CellIdentity = _aidl_data.read()?;
      let _arg_barringInfos: alloc::vec::Vec<crate::mangled::_7_android_8_hardware_5_radio_7_network_11_BarringInfo> = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#barringInfoChanged(_arg_type, &_arg_cellIdentity, &_arg_barringInfos);
      Ok(())
    }
    transactions::r#cdmaPrlChanged => {
      let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
      let _arg_version: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#cdmaPrlChanged(_arg_type, _arg_version);
      Ok(())
    }
    transactions::r#cellInfoList => {
      let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
      let _arg_records: alloc::vec::Vec<crate::mangled::_7_android_8_hardware_5_radio_7_network_8_CellInfo> = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#cellInfoList(_arg_type, &_arg_records);
      Ok(())
    }
    transactions::r#currentLinkCapacityEstimate => {
      let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
      let _arg_lce: crate::mangled::_7_android_8_hardware_5_radio_7_network_20_LinkCapacityEstimate = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#currentLinkCapacityEstimate(_arg_type, &_arg_lce);
      Ok(())
    }
    transactions::r#currentPhysicalChannelConfigs => {
      let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
      let _arg_configs: alloc::vec::Vec<crate::mangled::_7_android_8_hardware_5_radio_7_network_21_PhysicalChannelConfig> = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#currentPhysicalChannelConfigs(_arg_type, &_arg_configs);
      Ok(())
    }
    transactions::r#currentSignalStrength => {
      let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
      let _arg_signalStrength: crate::mangled::_7_android_8_hardware_5_radio_7_network_14_SignalStrength = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#currentSignalStrength(_arg_type, &_arg_signalStrength);
      Ok(())
    }
    transactions::r#imsNetworkStateChanged => {
      let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#imsNetworkStateChanged(_arg_type);
      Ok(())
    }
    transactions::r#networkScanResult => {
      let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
      let _arg_result: crate::mangled::_7_android_8_hardware_5_radio_7_network_17_NetworkScanResult = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#networkScanResult(_arg_type, &_arg_result);
      Ok(())
    }
    transactions::r#networkStateChanged => {
      let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#networkStateChanged(_arg_type);
      Ok(())
    }
    transactions::r#nitzTimeReceived => {
      let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
      let _arg_nitzTime: alloc::string::String = _aidl_data.read()?;
      let _arg_receivedTimeMs: i64 = _aidl_data.read()?;
      let _arg_ageMs: i64 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#nitzTimeReceived(_arg_type, &_arg_nitzTime, _arg_receivedTimeMs, _arg_ageMs);
      Ok(())
    }
    transactions::r#registrationFailed => {
      let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
      let _arg_cellIdentity: crate::mangled::_7_android_8_hardware_5_radio_7_network_12_CellIdentity = _aidl_data.read()?;
      let _arg_chosenPlmn: alloc::string::String = _aidl_data.read()?;
      let _arg_domain: i32 = _aidl_data.read()?;
      let _arg_causeCode: i32 = _aidl_data.read()?;
      let _arg_additionalCauseCode: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#registrationFailed(_arg_type, &_arg_cellIdentity, &_arg_chosenPlmn, _arg_domain, _arg_causeCode, _arg_additionalCauseCode);
      Ok(())
    }
    transactions::r#restrictedStateChanged => {
      let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
      let _arg_state: crate::mangled::_7_android_8_hardware_5_radio_7_network_20_PhoneRestrictedState = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#restrictedStateChanged(_arg_type, _arg_state);
      Ok(())
    }
    transactions::r#suppSvcNotify => {
      let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
      let _arg_suppSvc: crate::mangled::_7_android_8_hardware_5_radio_7_network_19_SuppSvcNotification = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#suppSvcNotify(_arg_type, &_arg_suppSvc);
      Ok(())
    }
    transactions::r#voiceRadioTechChanged => {
      let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
      let _arg_rat: crate::mangled::_7_android_8_hardware_5_radio_15_RadioTechnology = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#voiceRadioTechChanged(_arg_type, _arg_rat);
      Ok(())
    }
    transactions::r#emergencyNetworkScanResult => {
      let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
      let _arg_result: crate::mangled::_7_android_8_hardware_5_radio_7_network_18_EmergencyRegResult = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#emergencyNetworkScanResult(_arg_type, &_arg_result);
      Ok(())
    }
    transactions::r#cellularIdentifierDisclosed => {
      let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
      let _arg_disclosure: crate::mangled::_7_android_8_hardware_5_radio_7_network_28_CellularIdentifierDisclosure = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#cellularIdentifierDisclosed(_arg_type, &_arg_disclosure);
      Ok(())
    }
    transactions::r#securityAlgorithmsUpdated => {
      let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
      let _arg_securityAlgorithmUpdate: crate::mangled::_7_android_8_hardware_5_radio_7_network_23_SecurityAlgorithmUpdate = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#securityAlgorithmsUpdated(_arg_type, &_arg_securityAlgorithmUpdate);
      Ok(())
    }
    transactions::r#getInterfaceVersion => {
      let _aidl_return = _aidl_service.r#getInterfaceVersion();
      match &_aidl_return {
        Ok(_aidl_return) => {
          _aidl_reply.write(&binder::Status::from(binder::StatusCode::OK))?;
          _aidl_reply.write(_aidl_return)?;
        }
        Err(_aidl_status) => _aidl_reply.write(_aidl_status)?
      }
      Ok(())
    }
    _ => Err(binder::StatusCode::UNKNOWN_TRANSACTION)
  }
}
pub(crate) mod mangled {
 pub use super::r#IRadioNetworkIndication as _7_android_8_hardware_5_radio_7_network_23_IRadioNetworkIndication;
}
