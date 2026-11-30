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
  IRadioNetwork["android.hardware.radio.network.IRadioNetwork"] {
    native: BnRadioNetwork(on_transact),
    proxy: BpRadioNetwork {
      cached_version: core::sync::atomic::AtomicI32 = core::sync::atomic::AtomicI32::new(-1)
    },
    async: IRadioNetworkAsync(try_into_local_async),
    stability: binder::binder_impl::Stability::Vintf,
  }
}
pub trait IRadioNetwork: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.network.IRadioNetwork" }
  fn r#getAllowedNetworkTypesBitmap<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#getAvailableBandModes<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#getAvailableNetworks<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#getBarringInfo<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#getCdmaRoamingPreference<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#getCellInfoList<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#getDataRegistrationState<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  #[deprecated = "Deprecated starting from Android U."]
  fn r#getImsRegistrationState<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#getNetworkSelectionMode<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#getOperator<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#getSignalStrength<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#getSystemSelectionChannels<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#getVoiceRadioTechnology<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#getVoiceRegistrationState<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#isNrDualConnectivityEnabled<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#responseAcknowledgement<'a, >(&'a self) -> binder::Result<()>;
  fn r#setAllowedNetworkTypesBitmap<'a, >(&'a self, _arg_serial: i32, _arg_networkTypeBitmap: i32) -> binder::Result<()>;
  fn r#setBandMode<'a, >(&'a self, _arg_serial: i32, _arg_mode: crate::mangled::_7_android_8_hardware_5_radio_7_network_13_RadioBandMode) -> binder::Result<()>;
  fn r#setBarringPassword<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_serial: i32, _arg_facility: &'l1 str, _arg_oldPassword: &'l2 str, _arg_newPassword: &'l3 str) -> binder::Result<()>;
  fn r#setCdmaRoamingPreference<'a, >(&'a self, _arg_serial: i32, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_7_network_15_CdmaRoamingType) -> binder::Result<()>;
  fn r#setCellInfoListRate<'a, >(&'a self, _arg_serial: i32, _arg_rate: i32) -> binder::Result<()>;
  fn r#setIndicationFilter<'a, >(&'a self, _arg_serial: i32, _arg_indicationFilter: i32) -> binder::Result<()>;
  fn r#setLinkCapacityReportingCriteria<'a, 'l1, 'l2, >(&'a self, _arg_serial: i32, _arg_hysteresisMs: i32, _arg_hysteresisDlKbps: i32, _arg_hysteresisUlKbps: i32, _arg_thresholdsDownlinkKbps: &'l1 [i32], _arg_thresholdsUplinkKbps: &'l2 [i32], _arg_accessNetwork: crate::mangled::_7_android_8_hardware_5_radio_13_AccessNetwork) -> binder::Result<()>;
  fn r#setLocationUpdates<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::Result<()>;
  fn r#setNetworkSelectionModeAutomatic<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#setNetworkSelectionModeManual<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_operatorNumeric: &'l1 str, _arg_ran: crate::mangled::_7_android_8_hardware_5_radio_13_AccessNetwork) -> binder::Result<()>;
  fn r#setNrDualConnectivityState<'a, >(&'a self, _arg_serial: i32, _arg_nrDualConnectivityState: crate::mangled::_7_android_8_hardware_5_radio_7_network_23_NrDualConnectivityState) -> binder::Result<()>;
  fn r#setResponseFunctions<'a, 'l1, 'l2, >(&'a self, _arg_radioNetworkResponse: &'l1 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_7_network_21_IRadioNetworkResponse>, _arg_radioNetworkIndication: &'l2 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_7_network_23_IRadioNetworkIndication>) -> binder::Result<()>;
  fn r#setSignalStrengthReportingCriteria<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_signalThresholdInfos: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_7_network_19_SignalThresholdInfo]) -> binder::Result<()>;
  fn r#setSuppServiceNotifications<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::Result<()>;
  fn r#setSystemSelectionChannels<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_specifyChannels: bool, _arg_specifiers: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_7_network_20_RadioAccessSpecifier]) -> binder::Result<()>;
  fn r#startNetworkScan<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_request: &'l1 crate::mangled::_7_android_8_hardware_5_radio_7_network_18_NetworkScanRequest) -> binder::Result<()>;
  fn r#stopNetworkScan<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#supplyNetworkDepersonalization<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_netPin: &'l1 str) -> binder::Result<()>;
  fn r#setUsageSetting<'a, >(&'a self, _arg_serial: i32, _arg_usageSetting: crate::mangled::_7_android_8_hardware_5_radio_7_network_12_UsageSetting) -> binder::Result<()>;
  fn r#getUsageSetting<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#setEmergencyMode<'a, >(&'a self, _arg_serial: i32, _arg_emcModeType: crate::mangled::_7_android_8_hardware_5_radio_7_network_13_EmergencyMode) -> binder::Result<()>;
  fn r#triggerEmergencyNetworkScan<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_request: &'l1 crate::mangled::_7_android_8_hardware_5_radio_7_network_27_EmergencyNetworkScanTrigger) -> binder::Result<()>;
  fn r#cancelEmergencyNetworkScan<'a, >(&'a self, _arg_serial: i32, _arg_resetScan: bool) -> binder::Result<()>;
  fn r#exitEmergencyMode<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#setNullCipherAndIntegrityEnabled<'a, >(&'a self, _arg_serial: i32, _arg_enabled: bool) -> binder::Result<()>;
  fn r#isNullCipherAndIntegrityEnabled<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#isN1ModeEnabled<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#setN1ModeEnabled<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::Result<()>;
  fn r#isCellularIdentifierTransparencyEnabled<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#setCellularIdentifierTransparencyEnabled<'a, >(&'a self, _arg_serial: i32, _arg_enabled: bool) -> binder::Result<()>;
  fn r#setSecurityAlgorithmsUpdatedEnabled<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::Result<()>;
  fn r#isSecurityAlgorithmsUpdatedEnabled<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> {
    Ok(VERSION)
  }
  fn try_as_async_server<'a>(&'a self) -> Option<&'a (dyn IRadioNetworkAsyncServer + Send + Sync)> {
    None
  }
}
pub trait IRadioNetworkAsync<P>: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.network.IRadioNetwork" }
  fn r#getAllowedNetworkTypesBitmap<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getAvailableBandModes<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getAvailableNetworks<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getBarringInfo<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getCdmaRoamingPreference<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getCellInfoList<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getDataRegistrationState<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  #[deprecated = "Deprecated starting from Android U."]
  fn r#getImsRegistrationState<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getNetworkSelectionMode<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getOperator<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getSignalStrength<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getSystemSelectionChannels<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getVoiceRadioTechnology<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getVoiceRegistrationState<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#isNrDualConnectivityEnabled<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#responseAcknowledgement<'a, >(&'a self) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setAllowedNetworkTypesBitmap<'a, >(&'a self, _arg_serial: i32, _arg_networkTypeBitmap: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setBandMode<'a, >(&'a self, _arg_serial: i32, _arg_mode: crate::mangled::_7_android_8_hardware_5_radio_7_network_13_RadioBandMode) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setBarringPassword<'a, >(&'a self, _arg_serial: i32, _arg_facility: &'a str, _arg_oldPassword: &'a str, _arg_newPassword: &'a str) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setCdmaRoamingPreference<'a, >(&'a self, _arg_serial: i32, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_7_network_15_CdmaRoamingType) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setCellInfoListRate<'a, >(&'a self, _arg_serial: i32, _arg_rate: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setIndicationFilter<'a, >(&'a self, _arg_serial: i32, _arg_indicationFilter: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setLinkCapacityReportingCriteria<'a, >(&'a self, _arg_serial: i32, _arg_hysteresisMs: i32, _arg_hysteresisDlKbps: i32, _arg_hysteresisUlKbps: i32, _arg_thresholdsDownlinkKbps: &'a [i32], _arg_thresholdsUplinkKbps: &'a [i32], _arg_accessNetwork: crate::mangled::_7_android_8_hardware_5_radio_13_AccessNetwork) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setLocationUpdates<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setNetworkSelectionModeAutomatic<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setNetworkSelectionModeManual<'a, >(&'a self, _arg_serial: i32, _arg_operatorNumeric: &'a str, _arg_ran: crate::mangled::_7_android_8_hardware_5_radio_13_AccessNetwork) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setNrDualConnectivityState<'a, >(&'a self, _arg_serial: i32, _arg_nrDualConnectivityState: crate::mangled::_7_android_8_hardware_5_radio_7_network_23_NrDualConnectivityState) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setResponseFunctions<'a, >(&'a self, _arg_radioNetworkResponse: &'a binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_7_network_21_IRadioNetworkResponse>, _arg_radioNetworkIndication: &'a binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_7_network_23_IRadioNetworkIndication>) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setSignalStrengthReportingCriteria<'a, >(&'a self, _arg_serial: i32, _arg_signalThresholdInfos: &'a [crate::mangled::_7_android_8_hardware_5_radio_7_network_19_SignalThresholdInfo]) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setSuppServiceNotifications<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setSystemSelectionChannels<'a, >(&'a self, _arg_serial: i32, _arg_specifyChannels: bool, _arg_specifiers: &'a [crate::mangled::_7_android_8_hardware_5_radio_7_network_20_RadioAccessSpecifier]) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#startNetworkScan<'a, >(&'a self, _arg_serial: i32, _arg_request: &'a crate::mangled::_7_android_8_hardware_5_radio_7_network_18_NetworkScanRequest) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#stopNetworkScan<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#supplyNetworkDepersonalization<'a, >(&'a self, _arg_serial: i32, _arg_netPin: &'a str) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setUsageSetting<'a, >(&'a self, _arg_serial: i32, _arg_usageSetting: crate::mangled::_7_android_8_hardware_5_radio_7_network_12_UsageSetting) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getUsageSetting<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setEmergencyMode<'a, >(&'a self, _arg_serial: i32, _arg_emcModeType: crate::mangled::_7_android_8_hardware_5_radio_7_network_13_EmergencyMode) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#triggerEmergencyNetworkScan<'a, >(&'a self, _arg_serial: i32, _arg_request: &'a crate::mangled::_7_android_8_hardware_5_radio_7_network_27_EmergencyNetworkScanTrigger) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#cancelEmergencyNetworkScan<'a, >(&'a self, _arg_serial: i32, _arg_resetScan: bool) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#exitEmergencyMode<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setNullCipherAndIntegrityEnabled<'a, >(&'a self, _arg_serial: i32, _arg_enabled: bool) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#isNullCipherAndIntegrityEnabled<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#isN1ModeEnabled<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setN1ModeEnabled<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#isCellularIdentifierTransparencyEnabled<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setCellularIdentifierTransparencyEnabled<'a, >(&'a self, _arg_serial: i32, _arg_enabled: bool) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setSecurityAlgorithmsUpdatedEnabled<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#isSecurityAlgorithmsUpdatedEnabled<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::BoxFuture<'a, binder::Result<i32>> {
    Box::pin(async move { Ok(VERSION) })
  }
}
#[::async_trait::async_trait]
pub trait IRadioNetworkAsyncServer: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.network.IRadioNetwork" }
  async fn r#getAllowedNetworkTypesBitmap<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#getAvailableBandModes<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#getAvailableNetworks<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#getBarringInfo<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#getCdmaRoamingPreference<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#getCellInfoList<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#getDataRegistrationState<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  #[deprecated = "Deprecated starting from Android U."]
  async fn r#getImsRegistrationState<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#getNetworkSelectionMode<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#getOperator<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#getSignalStrength<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#getSystemSelectionChannels<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#getVoiceRadioTechnology<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#getVoiceRegistrationState<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#isNrDualConnectivityEnabled<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#responseAcknowledgement<'a, >(&'a self) -> binder::Result<()>;
  async fn r#setAllowedNetworkTypesBitmap<'a, >(&'a self, _arg_serial: i32, _arg_networkTypeBitmap: i32) -> binder::Result<()>;
  async fn r#setBandMode<'a, >(&'a self, _arg_serial: i32, _arg_mode: crate::mangled::_7_android_8_hardware_5_radio_7_network_13_RadioBandMode) -> binder::Result<()>;
  async fn r#setBarringPassword<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_serial: i32, _arg_facility: &'l1 str, _arg_oldPassword: &'l2 str, _arg_newPassword: &'l3 str) -> binder::Result<()>;
  async fn r#setCdmaRoamingPreference<'a, >(&'a self, _arg_serial: i32, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_7_network_15_CdmaRoamingType) -> binder::Result<()>;
  async fn r#setCellInfoListRate<'a, >(&'a self, _arg_serial: i32, _arg_rate: i32) -> binder::Result<()>;
  async fn r#setIndicationFilter<'a, >(&'a self, _arg_serial: i32, _arg_indicationFilter: i32) -> binder::Result<()>;
  async fn r#setLinkCapacityReportingCriteria<'a, 'l1, 'l2, >(&'a self, _arg_serial: i32, _arg_hysteresisMs: i32, _arg_hysteresisDlKbps: i32, _arg_hysteresisUlKbps: i32, _arg_thresholdsDownlinkKbps: &'l1 [i32], _arg_thresholdsUplinkKbps: &'l2 [i32], _arg_accessNetwork: crate::mangled::_7_android_8_hardware_5_radio_13_AccessNetwork) -> binder::Result<()>;
  async fn r#setLocationUpdates<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::Result<()>;
  async fn r#setNetworkSelectionModeAutomatic<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#setNetworkSelectionModeManual<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_operatorNumeric: &'l1 str, _arg_ran: crate::mangled::_7_android_8_hardware_5_radio_13_AccessNetwork) -> binder::Result<()>;
  async fn r#setNrDualConnectivityState<'a, >(&'a self, _arg_serial: i32, _arg_nrDualConnectivityState: crate::mangled::_7_android_8_hardware_5_radio_7_network_23_NrDualConnectivityState) -> binder::Result<()>;
  async fn r#setResponseFunctions<'a, 'l1, 'l2, >(&'a self, _arg_radioNetworkResponse: &'l1 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_7_network_21_IRadioNetworkResponse>, _arg_radioNetworkIndication: &'l2 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_7_network_23_IRadioNetworkIndication>) -> binder::Result<()>;
  async fn r#setSignalStrengthReportingCriteria<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_signalThresholdInfos: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_7_network_19_SignalThresholdInfo]) -> binder::Result<()>;
  async fn r#setSuppServiceNotifications<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::Result<()>;
  async fn r#setSystemSelectionChannels<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_specifyChannels: bool, _arg_specifiers: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_7_network_20_RadioAccessSpecifier]) -> binder::Result<()>;
  async fn r#startNetworkScan<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_request: &'l1 crate::mangled::_7_android_8_hardware_5_radio_7_network_18_NetworkScanRequest) -> binder::Result<()>;
  async fn r#stopNetworkScan<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#supplyNetworkDepersonalization<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_netPin: &'l1 str) -> binder::Result<()>;
  async fn r#setUsageSetting<'a, >(&'a self, _arg_serial: i32, _arg_usageSetting: crate::mangled::_7_android_8_hardware_5_radio_7_network_12_UsageSetting) -> binder::Result<()>;
  async fn r#getUsageSetting<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#setEmergencyMode<'a, >(&'a self, _arg_serial: i32, _arg_emcModeType: crate::mangled::_7_android_8_hardware_5_radio_7_network_13_EmergencyMode) -> binder::Result<()>;
  async fn r#triggerEmergencyNetworkScan<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_request: &'l1 crate::mangled::_7_android_8_hardware_5_radio_7_network_27_EmergencyNetworkScanTrigger) -> binder::Result<()>;
  async fn r#cancelEmergencyNetworkScan<'a, >(&'a self, _arg_serial: i32, _arg_resetScan: bool) -> binder::Result<()>;
  async fn r#exitEmergencyMode<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#setNullCipherAndIntegrityEnabled<'a, >(&'a self, _arg_serial: i32, _arg_enabled: bool) -> binder::Result<()>;
  async fn r#isNullCipherAndIntegrityEnabled<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#isN1ModeEnabled<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#setN1ModeEnabled<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::Result<()>;
  async fn r#isCellularIdentifierTransparencyEnabled<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#setCellularIdentifierTransparencyEnabled<'a, >(&'a self, _arg_serial: i32, _arg_enabled: bool) -> binder::Result<()>;
  async fn r#setSecurityAlgorithmsUpdatedEnabled<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::Result<()>;
  async fn r#isSecurityAlgorithmsUpdatedEnabled<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
}
impl BnRadioNetwork {
  /// Create a new async binder service.
  pub fn new_async_binder<T, R>(inner: T, rt: R, features: binder::BinderFeatures) -> binder::Strong<dyn IRadioNetwork>
  where
    T: IRadioNetworkAsyncServer + binder::Interface + Send + Sync + 'static,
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
    impl<T, R> IRadioNetwork for Wrapper<T, R>
    where
      T: IRadioNetworkAsyncServer + Send + Sync + 'static,
      R: binder::binder_impl::BinderAsyncRuntime + Send + Sync + 'static,
    {
      fn r#getAllowedNetworkTypesBitmap<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getAllowedNetworkTypesBitmap(_arg_serial))
      }
      fn r#getAvailableBandModes<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getAvailableBandModes(_arg_serial))
      }
      fn r#getAvailableNetworks<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getAvailableNetworks(_arg_serial))
      }
      fn r#getBarringInfo<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getBarringInfo(_arg_serial))
      }
      fn r#getCdmaRoamingPreference<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getCdmaRoamingPreference(_arg_serial))
      }
      fn r#getCellInfoList<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getCellInfoList(_arg_serial))
      }
      fn r#getDataRegistrationState<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getDataRegistrationState(_arg_serial))
      }
      fn r#getImsRegistrationState<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getImsRegistrationState(_arg_serial))
      }
      fn r#getNetworkSelectionMode<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getNetworkSelectionMode(_arg_serial))
      }
      fn r#getOperator<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getOperator(_arg_serial))
      }
      fn r#getSignalStrength<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getSignalStrength(_arg_serial))
      }
      fn r#getSystemSelectionChannels<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getSystemSelectionChannels(_arg_serial))
      }
      fn r#getVoiceRadioTechnology<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getVoiceRadioTechnology(_arg_serial))
      }
      fn r#getVoiceRegistrationState<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getVoiceRegistrationState(_arg_serial))
      }
      fn r#isNrDualConnectivityEnabled<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#isNrDualConnectivityEnabled(_arg_serial))
      }
      fn r#responseAcknowledgement<'a, >(&'a self) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#responseAcknowledgement())
      }
      fn r#setAllowedNetworkTypesBitmap<'a, >(&'a self, _arg_serial: i32, _arg_networkTypeBitmap: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setAllowedNetworkTypesBitmap(_arg_serial, _arg_networkTypeBitmap))
      }
      fn r#setBandMode<'a, >(&'a self, _arg_serial: i32, _arg_mode: crate::mangled::_7_android_8_hardware_5_radio_7_network_13_RadioBandMode) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setBandMode(_arg_serial, _arg_mode))
      }
      fn r#setBarringPassword<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_serial: i32, _arg_facility: &'l1 str, _arg_oldPassword: &'l2 str, _arg_newPassword: &'l3 str) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setBarringPassword(_arg_serial, _arg_facility, _arg_oldPassword, _arg_newPassword))
      }
      fn r#setCdmaRoamingPreference<'a, >(&'a self, _arg_serial: i32, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_7_network_15_CdmaRoamingType) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setCdmaRoamingPreference(_arg_serial, _arg_type))
      }
      fn r#setCellInfoListRate<'a, >(&'a self, _arg_serial: i32, _arg_rate: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setCellInfoListRate(_arg_serial, _arg_rate))
      }
      fn r#setIndicationFilter<'a, >(&'a self, _arg_serial: i32, _arg_indicationFilter: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setIndicationFilter(_arg_serial, _arg_indicationFilter))
      }
      fn r#setLinkCapacityReportingCriteria<'a, 'l1, 'l2, >(&'a self, _arg_serial: i32, _arg_hysteresisMs: i32, _arg_hysteresisDlKbps: i32, _arg_hysteresisUlKbps: i32, _arg_thresholdsDownlinkKbps: &'l1 [i32], _arg_thresholdsUplinkKbps: &'l2 [i32], _arg_accessNetwork: crate::mangled::_7_android_8_hardware_5_radio_13_AccessNetwork) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setLinkCapacityReportingCriteria(_arg_serial, _arg_hysteresisMs, _arg_hysteresisDlKbps, _arg_hysteresisUlKbps, _arg_thresholdsDownlinkKbps, _arg_thresholdsUplinkKbps, _arg_accessNetwork))
      }
      fn r#setLocationUpdates<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setLocationUpdates(_arg_serial, _arg_enable))
      }
      fn r#setNetworkSelectionModeAutomatic<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setNetworkSelectionModeAutomatic(_arg_serial))
      }
      fn r#setNetworkSelectionModeManual<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_operatorNumeric: &'l1 str, _arg_ran: crate::mangled::_7_android_8_hardware_5_radio_13_AccessNetwork) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setNetworkSelectionModeManual(_arg_serial, _arg_operatorNumeric, _arg_ran))
      }
      fn r#setNrDualConnectivityState<'a, >(&'a self, _arg_serial: i32, _arg_nrDualConnectivityState: crate::mangled::_7_android_8_hardware_5_radio_7_network_23_NrDualConnectivityState) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setNrDualConnectivityState(_arg_serial, _arg_nrDualConnectivityState))
      }
      fn r#setResponseFunctions<'a, 'l1, 'l2, >(&'a self, _arg_radioNetworkResponse: &'l1 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_7_network_21_IRadioNetworkResponse>, _arg_radioNetworkIndication: &'l2 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_7_network_23_IRadioNetworkIndication>) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setResponseFunctions(_arg_radioNetworkResponse, _arg_radioNetworkIndication))
      }
      fn r#setSignalStrengthReportingCriteria<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_signalThresholdInfos: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_7_network_19_SignalThresholdInfo]) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setSignalStrengthReportingCriteria(_arg_serial, _arg_signalThresholdInfos))
      }
      fn r#setSuppServiceNotifications<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setSuppServiceNotifications(_arg_serial, _arg_enable))
      }
      fn r#setSystemSelectionChannels<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_specifyChannels: bool, _arg_specifiers: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_7_network_20_RadioAccessSpecifier]) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setSystemSelectionChannels(_arg_serial, _arg_specifyChannels, _arg_specifiers))
      }
      fn r#startNetworkScan<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_request: &'l1 crate::mangled::_7_android_8_hardware_5_radio_7_network_18_NetworkScanRequest) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#startNetworkScan(_arg_serial, _arg_request))
      }
      fn r#stopNetworkScan<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#stopNetworkScan(_arg_serial))
      }
      fn r#supplyNetworkDepersonalization<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_netPin: &'l1 str) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#supplyNetworkDepersonalization(_arg_serial, _arg_netPin))
      }
      fn r#setUsageSetting<'a, >(&'a self, _arg_serial: i32, _arg_usageSetting: crate::mangled::_7_android_8_hardware_5_radio_7_network_12_UsageSetting) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setUsageSetting(_arg_serial, _arg_usageSetting))
      }
      fn r#getUsageSetting<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getUsageSetting(_arg_serial))
      }
      fn r#setEmergencyMode<'a, >(&'a self, _arg_serial: i32, _arg_emcModeType: crate::mangled::_7_android_8_hardware_5_radio_7_network_13_EmergencyMode) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setEmergencyMode(_arg_serial, _arg_emcModeType))
      }
      fn r#triggerEmergencyNetworkScan<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_request: &'l1 crate::mangled::_7_android_8_hardware_5_radio_7_network_27_EmergencyNetworkScanTrigger) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#triggerEmergencyNetworkScan(_arg_serial, _arg_request))
      }
      fn r#cancelEmergencyNetworkScan<'a, >(&'a self, _arg_serial: i32, _arg_resetScan: bool) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#cancelEmergencyNetworkScan(_arg_serial, _arg_resetScan))
      }
      fn r#exitEmergencyMode<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#exitEmergencyMode(_arg_serial))
      }
      fn r#setNullCipherAndIntegrityEnabled<'a, >(&'a self, _arg_serial: i32, _arg_enabled: bool) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setNullCipherAndIntegrityEnabled(_arg_serial, _arg_enabled))
      }
      fn r#isNullCipherAndIntegrityEnabled<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#isNullCipherAndIntegrityEnabled(_arg_serial))
      }
      fn r#isN1ModeEnabled<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#isN1ModeEnabled(_arg_serial))
      }
      fn r#setN1ModeEnabled<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setN1ModeEnabled(_arg_serial, _arg_enable))
      }
      fn r#isCellularIdentifierTransparencyEnabled<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#isCellularIdentifierTransparencyEnabled(_arg_serial))
      }
      fn r#setCellularIdentifierTransparencyEnabled<'a, >(&'a self, _arg_serial: i32, _arg_enabled: bool) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setCellularIdentifierTransparencyEnabled(_arg_serial, _arg_enabled))
      }
      fn r#setSecurityAlgorithmsUpdatedEnabled<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setSecurityAlgorithmsUpdatedEnabled(_arg_serial, _arg_enable))
      }
      fn r#isSecurityAlgorithmsUpdatedEnabled<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#isSecurityAlgorithmsUpdatedEnabled(_arg_serial))
      }
      fn try_as_async_server(&self) -> Option<&(dyn IRadioNetworkAsyncServer + Send + Sync)> {
        Some(&self._inner)
      }
    }
    let wrapped = Wrapper { _inner: inner, _rt: rt };
    Self::new_binder(wrapped, features)
  }
  pub fn try_into_local_async<P: binder::BinderAsyncPool + 'static>(_native: binder::binder_impl::Binder<Self>) -> Option<binder::Strong<dyn IRadioNetworkAsync<P>>> {
    struct Wrapper {
      _native: binder::binder_impl::Binder<BnRadioNetwork>
    }
    impl binder::Interface for Wrapper {}
    impl<P: binder::BinderAsyncPool> IRadioNetworkAsync<P> for Wrapper {
      fn r#getAllowedNetworkTypesBitmap<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getAllowedNetworkTypesBitmap(_arg_serial))
      }
      fn r#getAvailableBandModes<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getAvailableBandModes(_arg_serial))
      }
      fn r#getAvailableNetworks<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getAvailableNetworks(_arg_serial))
      }
      fn r#getBarringInfo<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getBarringInfo(_arg_serial))
      }
      fn r#getCdmaRoamingPreference<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getCdmaRoamingPreference(_arg_serial))
      }
      fn r#getCellInfoList<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getCellInfoList(_arg_serial))
      }
      fn r#getDataRegistrationState<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getDataRegistrationState(_arg_serial))
      }
      fn r#getImsRegistrationState<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getImsRegistrationState(_arg_serial))
      }
      fn r#getNetworkSelectionMode<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getNetworkSelectionMode(_arg_serial))
      }
      fn r#getOperator<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getOperator(_arg_serial))
      }
      fn r#getSignalStrength<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getSignalStrength(_arg_serial))
      }
      fn r#getSystemSelectionChannels<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getSystemSelectionChannels(_arg_serial))
      }
      fn r#getVoiceRadioTechnology<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getVoiceRadioTechnology(_arg_serial))
      }
      fn r#getVoiceRegistrationState<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getVoiceRegistrationState(_arg_serial))
      }
      fn r#isNrDualConnectivityEnabled<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#isNrDualConnectivityEnabled(_arg_serial))
      }
      fn r#responseAcknowledgement<'a, >(&'a self) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#responseAcknowledgement())
      }
      fn r#setAllowedNetworkTypesBitmap<'a, >(&'a self, _arg_serial: i32, _arg_networkTypeBitmap: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setAllowedNetworkTypesBitmap(_arg_serial, _arg_networkTypeBitmap))
      }
      fn r#setBandMode<'a, >(&'a self, _arg_serial: i32, _arg_mode: crate::mangled::_7_android_8_hardware_5_radio_7_network_13_RadioBandMode) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setBandMode(_arg_serial, _arg_mode))
      }
      fn r#setBarringPassword<'a, >(&'a self, _arg_serial: i32, _arg_facility: &'a str, _arg_oldPassword: &'a str, _arg_newPassword: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setBarringPassword(_arg_serial, _arg_facility, _arg_oldPassword, _arg_newPassword))
      }
      fn r#setCdmaRoamingPreference<'a, >(&'a self, _arg_serial: i32, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_7_network_15_CdmaRoamingType) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setCdmaRoamingPreference(_arg_serial, _arg_type))
      }
      fn r#setCellInfoListRate<'a, >(&'a self, _arg_serial: i32, _arg_rate: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setCellInfoListRate(_arg_serial, _arg_rate))
      }
      fn r#setIndicationFilter<'a, >(&'a self, _arg_serial: i32, _arg_indicationFilter: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setIndicationFilter(_arg_serial, _arg_indicationFilter))
      }
      fn r#setLinkCapacityReportingCriteria<'a, >(&'a self, _arg_serial: i32, _arg_hysteresisMs: i32, _arg_hysteresisDlKbps: i32, _arg_hysteresisUlKbps: i32, _arg_thresholdsDownlinkKbps: &'a [i32], _arg_thresholdsUplinkKbps: &'a [i32], _arg_accessNetwork: crate::mangled::_7_android_8_hardware_5_radio_13_AccessNetwork) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setLinkCapacityReportingCriteria(_arg_serial, _arg_hysteresisMs, _arg_hysteresisDlKbps, _arg_hysteresisUlKbps, _arg_thresholdsDownlinkKbps, _arg_thresholdsUplinkKbps, _arg_accessNetwork))
      }
      fn r#setLocationUpdates<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setLocationUpdates(_arg_serial, _arg_enable))
      }
      fn r#setNetworkSelectionModeAutomatic<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setNetworkSelectionModeAutomatic(_arg_serial))
      }
      fn r#setNetworkSelectionModeManual<'a, >(&'a self, _arg_serial: i32, _arg_operatorNumeric: &'a str, _arg_ran: crate::mangled::_7_android_8_hardware_5_radio_13_AccessNetwork) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setNetworkSelectionModeManual(_arg_serial, _arg_operatorNumeric, _arg_ran))
      }
      fn r#setNrDualConnectivityState<'a, >(&'a self, _arg_serial: i32, _arg_nrDualConnectivityState: crate::mangled::_7_android_8_hardware_5_radio_7_network_23_NrDualConnectivityState) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setNrDualConnectivityState(_arg_serial, _arg_nrDualConnectivityState))
      }
      fn r#setResponseFunctions<'a, >(&'a self, _arg_radioNetworkResponse: &'a binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_7_network_21_IRadioNetworkResponse>, _arg_radioNetworkIndication: &'a binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_7_network_23_IRadioNetworkIndication>) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setResponseFunctions(_arg_radioNetworkResponse, _arg_radioNetworkIndication))
      }
      fn r#setSignalStrengthReportingCriteria<'a, >(&'a self, _arg_serial: i32, _arg_signalThresholdInfos: &'a [crate::mangled::_7_android_8_hardware_5_radio_7_network_19_SignalThresholdInfo]) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setSignalStrengthReportingCriteria(_arg_serial, _arg_signalThresholdInfos))
      }
      fn r#setSuppServiceNotifications<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setSuppServiceNotifications(_arg_serial, _arg_enable))
      }
      fn r#setSystemSelectionChannels<'a, >(&'a self, _arg_serial: i32, _arg_specifyChannels: bool, _arg_specifiers: &'a [crate::mangled::_7_android_8_hardware_5_radio_7_network_20_RadioAccessSpecifier]) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setSystemSelectionChannels(_arg_serial, _arg_specifyChannels, _arg_specifiers))
      }
      fn r#startNetworkScan<'a, >(&'a self, _arg_serial: i32, _arg_request: &'a crate::mangled::_7_android_8_hardware_5_radio_7_network_18_NetworkScanRequest) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#startNetworkScan(_arg_serial, _arg_request))
      }
      fn r#stopNetworkScan<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#stopNetworkScan(_arg_serial))
      }
      fn r#supplyNetworkDepersonalization<'a, >(&'a self, _arg_serial: i32, _arg_netPin: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#supplyNetworkDepersonalization(_arg_serial, _arg_netPin))
      }
      fn r#setUsageSetting<'a, >(&'a self, _arg_serial: i32, _arg_usageSetting: crate::mangled::_7_android_8_hardware_5_radio_7_network_12_UsageSetting) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setUsageSetting(_arg_serial, _arg_usageSetting))
      }
      fn r#getUsageSetting<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getUsageSetting(_arg_serial))
      }
      fn r#setEmergencyMode<'a, >(&'a self, _arg_serial: i32, _arg_emcModeType: crate::mangled::_7_android_8_hardware_5_radio_7_network_13_EmergencyMode) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setEmergencyMode(_arg_serial, _arg_emcModeType))
      }
      fn r#triggerEmergencyNetworkScan<'a, >(&'a self, _arg_serial: i32, _arg_request: &'a crate::mangled::_7_android_8_hardware_5_radio_7_network_27_EmergencyNetworkScanTrigger) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#triggerEmergencyNetworkScan(_arg_serial, _arg_request))
      }
      fn r#cancelEmergencyNetworkScan<'a, >(&'a self, _arg_serial: i32, _arg_resetScan: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#cancelEmergencyNetworkScan(_arg_serial, _arg_resetScan))
      }
      fn r#exitEmergencyMode<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#exitEmergencyMode(_arg_serial))
      }
      fn r#setNullCipherAndIntegrityEnabled<'a, >(&'a self, _arg_serial: i32, _arg_enabled: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setNullCipherAndIntegrityEnabled(_arg_serial, _arg_enabled))
      }
      fn r#isNullCipherAndIntegrityEnabled<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#isNullCipherAndIntegrityEnabled(_arg_serial))
      }
      fn r#isN1ModeEnabled<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#isN1ModeEnabled(_arg_serial))
      }
      fn r#setN1ModeEnabled<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setN1ModeEnabled(_arg_serial, _arg_enable))
      }
      fn r#isCellularIdentifierTransparencyEnabled<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#isCellularIdentifierTransparencyEnabled(_arg_serial))
      }
      fn r#setCellularIdentifierTransparencyEnabled<'a, >(&'a self, _arg_serial: i32, _arg_enabled: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setCellularIdentifierTransparencyEnabled(_arg_serial, _arg_enabled))
      }
      fn r#setSecurityAlgorithmsUpdatedEnabled<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setSecurityAlgorithmsUpdatedEnabled(_arg_serial, _arg_enable))
      }
      fn r#isSecurityAlgorithmsUpdatedEnabled<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#isSecurityAlgorithmsUpdatedEnabled(_arg_serial))
      }
    }
    if _native.try_as_async_server().is_some() {
      Some(binder::Strong::new(Box::new(Wrapper { _native }) as Box<dyn IRadioNetworkAsync<P>>))
    } else {
      None
    }
  }
}
pub mod transactions {
  pub const r#getAllowedNetworkTypesBitmap: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 0;
  pub const r#getAvailableBandModes: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 1;
  pub const r#getAvailableNetworks: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 2;
  pub const r#getBarringInfo: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 3;
  pub const r#getCdmaRoamingPreference: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 4;
  pub const r#getCellInfoList: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 5;
  pub const r#getDataRegistrationState: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 6;
  pub const r#getImsRegistrationState: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 7;
  pub const r#getNetworkSelectionMode: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 8;
  pub const r#getOperator: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 9;
  pub const r#getSignalStrength: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 10;
  pub const r#getSystemSelectionChannels: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 11;
  pub const r#getVoiceRadioTechnology: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 12;
  pub const r#getVoiceRegistrationState: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 13;
  pub const r#isNrDualConnectivityEnabled: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 14;
  pub const r#responseAcknowledgement: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 15;
  pub const r#setAllowedNetworkTypesBitmap: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 16;
  pub const r#setBandMode: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 17;
  pub const r#setBarringPassword: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 18;
  pub const r#setCdmaRoamingPreference: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 19;
  pub const r#setCellInfoListRate: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 20;
  pub const r#setIndicationFilter: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 21;
  pub const r#setLinkCapacityReportingCriteria: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 22;
  pub const r#setLocationUpdates: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 23;
  pub const r#setNetworkSelectionModeAutomatic: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 24;
  pub const r#setNetworkSelectionModeManual: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 25;
  pub const r#setNrDualConnectivityState: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 26;
  pub const r#setResponseFunctions: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 27;
  pub const r#setSignalStrengthReportingCriteria: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 28;
  pub const r#setSuppServiceNotifications: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 29;
  pub const r#setSystemSelectionChannels: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 30;
  pub const r#startNetworkScan: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 31;
  pub const r#stopNetworkScan: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 32;
  pub const r#supplyNetworkDepersonalization: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 33;
  pub const r#setUsageSetting: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 34;
  pub const r#getUsageSetting: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 35;
  pub const r#setEmergencyMode: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 36;
  pub const r#triggerEmergencyNetworkScan: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 37;
  pub const r#cancelEmergencyNetworkScan: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 38;
  pub const r#exitEmergencyMode: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 39;
  pub const r#setNullCipherAndIntegrityEnabled: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 40;
  pub const r#isNullCipherAndIntegrityEnabled: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 41;
  pub const r#isN1ModeEnabled: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 42;
  pub const r#setN1ModeEnabled: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 43;
  pub const r#isCellularIdentifierTransparencyEnabled: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 44;
  pub const r#setCellularIdentifierTransparencyEnabled: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 45;
  pub const r#setSecurityAlgorithmsUpdatedEnabled: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 46;
  pub const r#isSecurityAlgorithmsUpdatedEnabled: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 47;
  pub const r#getInterfaceVersion: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 16777214;
}
pub const VERSION: i32 = 3;
impl BpRadioNetwork {
  fn build_parcel_getAllowedNetworkTypesBitmap(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_getAllowedNetworkTypesBitmap(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getAvailableBandModes(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_getAvailableBandModes(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getAvailableNetworks(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_getAvailableNetworks(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getBarringInfo(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_getBarringInfo(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getCdmaRoamingPreference(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_getCdmaRoamingPreference(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getCellInfoList(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_getCellInfoList(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getDataRegistrationState(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_getDataRegistrationState(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getImsRegistrationState(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_getImsRegistrationState(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getNetworkSelectionMode(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_getNetworkSelectionMode(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getOperator(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_getOperator(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getSignalStrength(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_getSignalStrength(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getSystemSelectionChannels(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_getSystemSelectionChannels(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getVoiceRadioTechnology(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_getVoiceRadioTechnology(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getVoiceRegistrationState(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_getVoiceRegistrationState(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_isNrDualConnectivityEnabled(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_isNrDualConnectivityEnabled(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_responseAcknowledgement(&self) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    Ok(aidl_data)
  }
  fn read_response_responseAcknowledgement(&self, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setAllowedNetworkTypesBitmap(&self, _arg_serial: i32, _arg_networkTypeBitmap: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(&_arg_networkTypeBitmap)?;
    Ok(aidl_data)
  }
  fn read_response_setAllowedNetworkTypesBitmap(&self, _arg_serial: i32, _arg_networkTypeBitmap: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setBandMode(&self, _arg_serial: i32, _arg_mode: crate::mangled::_7_android_8_hardware_5_radio_7_network_13_RadioBandMode) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(&_arg_mode)?;
    Ok(aidl_data)
  }
  fn read_response_setBandMode(&self, _arg_serial: i32, _arg_mode: crate::mangled::_7_android_8_hardware_5_radio_7_network_13_RadioBandMode, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setBarringPassword(&self, _arg_serial: i32, _arg_facility: &str, _arg_oldPassword: &str, _arg_newPassword: &str) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(_arg_facility)?;
    aidl_data.write(_arg_oldPassword)?;
    aidl_data.write(_arg_newPassword)?;
    Ok(aidl_data)
  }
  fn read_response_setBarringPassword(&self, _arg_serial: i32, _arg_facility: &str, _arg_oldPassword: &str, _arg_newPassword: &str, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setCdmaRoamingPreference(&self, _arg_serial: i32, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_7_network_15_CdmaRoamingType) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(&_arg_type)?;
    Ok(aidl_data)
  }
  fn read_response_setCdmaRoamingPreference(&self, _arg_serial: i32, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_7_network_15_CdmaRoamingType, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setCellInfoListRate(&self, _arg_serial: i32, _arg_rate: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(&_arg_rate)?;
    Ok(aidl_data)
  }
  fn read_response_setCellInfoListRate(&self, _arg_serial: i32, _arg_rate: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setIndicationFilter(&self, _arg_serial: i32, _arg_indicationFilter: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(&_arg_indicationFilter)?;
    Ok(aidl_data)
  }
  fn read_response_setIndicationFilter(&self, _arg_serial: i32, _arg_indicationFilter: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setLinkCapacityReportingCriteria(&self, _arg_serial: i32, _arg_hysteresisMs: i32, _arg_hysteresisDlKbps: i32, _arg_hysteresisUlKbps: i32, _arg_thresholdsDownlinkKbps: &[i32], _arg_thresholdsUplinkKbps: &[i32], _arg_accessNetwork: crate::mangled::_7_android_8_hardware_5_radio_13_AccessNetwork) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(&_arg_hysteresisMs)?;
    aidl_data.write(&_arg_hysteresisDlKbps)?;
    aidl_data.write(&_arg_hysteresisUlKbps)?;
    aidl_data.write(_arg_thresholdsDownlinkKbps)?;
    aidl_data.write(_arg_thresholdsUplinkKbps)?;
    aidl_data.write(&_arg_accessNetwork)?;
    Ok(aidl_data)
  }
  fn read_response_setLinkCapacityReportingCriteria(&self, _arg_serial: i32, _arg_hysteresisMs: i32, _arg_hysteresisDlKbps: i32, _arg_hysteresisUlKbps: i32, _arg_thresholdsDownlinkKbps: &[i32], _arg_thresholdsUplinkKbps: &[i32], _arg_accessNetwork: crate::mangled::_7_android_8_hardware_5_radio_13_AccessNetwork, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setLocationUpdates(&self, _arg_serial: i32, _arg_enable: bool) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(&_arg_enable)?;
    Ok(aidl_data)
  }
  fn read_response_setLocationUpdates(&self, _arg_serial: i32, _arg_enable: bool, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setNetworkSelectionModeAutomatic(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_setNetworkSelectionModeAutomatic(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setNetworkSelectionModeManual(&self, _arg_serial: i32, _arg_operatorNumeric: &str, _arg_ran: crate::mangled::_7_android_8_hardware_5_radio_13_AccessNetwork) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(_arg_operatorNumeric)?;
    aidl_data.write(&_arg_ran)?;
    Ok(aidl_data)
  }
  fn read_response_setNetworkSelectionModeManual(&self, _arg_serial: i32, _arg_operatorNumeric: &str, _arg_ran: crate::mangled::_7_android_8_hardware_5_radio_13_AccessNetwork, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setNrDualConnectivityState(&self, _arg_serial: i32, _arg_nrDualConnectivityState: crate::mangled::_7_android_8_hardware_5_radio_7_network_23_NrDualConnectivityState) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(&_arg_nrDualConnectivityState)?;
    Ok(aidl_data)
  }
  fn read_response_setNrDualConnectivityState(&self, _arg_serial: i32, _arg_nrDualConnectivityState: crate::mangled::_7_android_8_hardware_5_radio_7_network_23_NrDualConnectivityState, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setResponseFunctions(&self, _arg_radioNetworkResponse: &binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_7_network_21_IRadioNetworkResponse>, _arg_radioNetworkIndication: &binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_7_network_23_IRadioNetworkIndication>) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_radioNetworkResponse)?;
    aidl_data.write(_arg_radioNetworkIndication)?;
    Ok(aidl_data)
  }
  fn read_response_setResponseFunctions(&self, _arg_radioNetworkResponse: &binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_7_network_21_IRadioNetworkResponse>, _arg_radioNetworkIndication: &binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_7_network_23_IRadioNetworkIndication>, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setSignalStrengthReportingCriteria(&self, _arg_serial: i32, _arg_signalThresholdInfos: &[crate::mangled::_7_android_8_hardware_5_radio_7_network_19_SignalThresholdInfo]) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(_arg_signalThresholdInfos)?;
    Ok(aidl_data)
  }
  fn read_response_setSignalStrengthReportingCriteria(&self, _arg_serial: i32, _arg_signalThresholdInfos: &[crate::mangled::_7_android_8_hardware_5_radio_7_network_19_SignalThresholdInfo], _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setSuppServiceNotifications(&self, _arg_serial: i32, _arg_enable: bool) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(&_arg_enable)?;
    Ok(aidl_data)
  }
  fn read_response_setSuppServiceNotifications(&self, _arg_serial: i32, _arg_enable: bool, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setSystemSelectionChannels(&self, _arg_serial: i32, _arg_specifyChannels: bool, _arg_specifiers: &[crate::mangled::_7_android_8_hardware_5_radio_7_network_20_RadioAccessSpecifier]) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(&_arg_specifyChannels)?;
    aidl_data.write(_arg_specifiers)?;
    Ok(aidl_data)
  }
  fn read_response_setSystemSelectionChannels(&self, _arg_serial: i32, _arg_specifyChannels: bool, _arg_specifiers: &[crate::mangled::_7_android_8_hardware_5_radio_7_network_20_RadioAccessSpecifier], _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_startNetworkScan(&self, _arg_serial: i32, _arg_request: &crate::mangled::_7_android_8_hardware_5_radio_7_network_18_NetworkScanRequest) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(_arg_request)?;
    Ok(aidl_data)
  }
  fn read_response_startNetworkScan(&self, _arg_serial: i32, _arg_request: &crate::mangled::_7_android_8_hardware_5_radio_7_network_18_NetworkScanRequest, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_stopNetworkScan(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_stopNetworkScan(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_supplyNetworkDepersonalization(&self, _arg_serial: i32, _arg_netPin: &str) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(_arg_netPin)?;
    Ok(aidl_data)
  }
  fn read_response_supplyNetworkDepersonalization(&self, _arg_serial: i32, _arg_netPin: &str, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setUsageSetting(&self, _arg_serial: i32, _arg_usageSetting: crate::mangled::_7_android_8_hardware_5_radio_7_network_12_UsageSetting) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(&_arg_usageSetting)?;
    Ok(aidl_data)
  }
  fn read_response_setUsageSetting(&self, _arg_serial: i32, _arg_usageSetting: crate::mangled::_7_android_8_hardware_5_radio_7_network_12_UsageSetting, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getUsageSetting(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_getUsageSetting(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setEmergencyMode(&self, _arg_serial: i32, _arg_emcModeType: crate::mangled::_7_android_8_hardware_5_radio_7_network_13_EmergencyMode) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(&_arg_emcModeType)?;
    Ok(aidl_data)
  }
  fn read_response_setEmergencyMode(&self, _arg_serial: i32, _arg_emcModeType: crate::mangled::_7_android_8_hardware_5_radio_7_network_13_EmergencyMode, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_triggerEmergencyNetworkScan(&self, _arg_serial: i32, _arg_request: &crate::mangled::_7_android_8_hardware_5_radio_7_network_27_EmergencyNetworkScanTrigger) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(_arg_request)?;
    Ok(aidl_data)
  }
  fn read_response_triggerEmergencyNetworkScan(&self, _arg_serial: i32, _arg_request: &crate::mangled::_7_android_8_hardware_5_radio_7_network_27_EmergencyNetworkScanTrigger, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_cancelEmergencyNetworkScan(&self, _arg_serial: i32, _arg_resetScan: bool) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(&_arg_resetScan)?;
    Ok(aidl_data)
  }
  fn read_response_cancelEmergencyNetworkScan(&self, _arg_serial: i32, _arg_resetScan: bool, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_exitEmergencyMode(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_exitEmergencyMode(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setNullCipherAndIntegrityEnabled(&self, _arg_serial: i32, _arg_enabled: bool) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(&_arg_enabled)?;
    Ok(aidl_data)
  }
  fn read_response_setNullCipherAndIntegrityEnabled(&self, _arg_serial: i32, _arg_enabled: bool, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_isNullCipherAndIntegrityEnabled(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_isNullCipherAndIntegrityEnabled(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_isN1ModeEnabled(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_isN1ModeEnabled(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setN1ModeEnabled(&self, _arg_serial: i32, _arg_enable: bool) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(&_arg_enable)?;
    Ok(aidl_data)
  }
  fn read_response_setN1ModeEnabled(&self, _arg_serial: i32, _arg_enable: bool, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_isCellularIdentifierTransparencyEnabled(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_isCellularIdentifierTransparencyEnabled(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setCellularIdentifierTransparencyEnabled(&self, _arg_serial: i32, _arg_enabled: bool) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(&_arg_enabled)?;
    Ok(aidl_data)
  }
  fn read_response_setCellularIdentifierTransparencyEnabled(&self, _arg_serial: i32, _arg_enabled: bool, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setSecurityAlgorithmsUpdatedEnabled(&self, _arg_serial: i32, _arg_enable: bool) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(&_arg_enable)?;
    Ok(aidl_data)
  }
  fn read_response_setSecurityAlgorithmsUpdatedEnabled(&self, _arg_serial: i32, _arg_enable: bool, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_isSecurityAlgorithmsUpdatedEnabled(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_isSecurityAlgorithmsUpdatedEnabled(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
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
impl IRadioNetwork for BpRadioNetwork {
  fn r#getAllowedNetworkTypesBitmap<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getAllowedNetworkTypesBitmap(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getAllowedNetworkTypesBitmap, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getAllowedNetworkTypesBitmap(_arg_serial, _aidl_reply)
  }
  fn r#getAvailableBandModes<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getAvailableBandModes(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getAvailableBandModes, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getAvailableBandModes(_arg_serial, _aidl_reply)
  }
  fn r#getAvailableNetworks<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getAvailableNetworks(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getAvailableNetworks, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getAvailableNetworks(_arg_serial, _aidl_reply)
  }
  fn r#getBarringInfo<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getBarringInfo(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getBarringInfo, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getBarringInfo(_arg_serial, _aidl_reply)
  }
  fn r#getCdmaRoamingPreference<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getCdmaRoamingPreference(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getCdmaRoamingPreference, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getCdmaRoamingPreference(_arg_serial, _aidl_reply)
  }
  fn r#getCellInfoList<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getCellInfoList(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getCellInfoList, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getCellInfoList(_arg_serial, _aidl_reply)
  }
  fn r#getDataRegistrationState<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getDataRegistrationState(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getDataRegistrationState, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getDataRegistrationState(_arg_serial, _aidl_reply)
  }
  fn r#getImsRegistrationState<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getImsRegistrationState(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getImsRegistrationState, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getImsRegistrationState(_arg_serial, _aidl_reply)
  }
  fn r#getNetworkSelectionMode<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getNetworkSelectionMode(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getNetworkSelectionMode, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getNetworkSelectionMode(_arg_serial, _aidl_reply)
  }
  fn r#getOperator<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getOperator(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getOperator, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getOperator(_arg_serial, _aidl_reply)
  }
  fn r#getSignalStrength<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getSignalStrength(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getSignalStrength, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getSignalStrength(_arg_serial, _aidl_reply)
  }
  fn r#getSystemSelectionChannels<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getSystemSelectionChannels(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getSystemSelectionChannels, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getSystemSelectionChannels(_arg_serial, _aidl_reply)
  }
  fn r#getVoiceRadioTechnology<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getVoiceRadioTechnology(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getVoiceRadioTechnology, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getVoiceRadioTechnology(_arg_serial, _aidl_reply)
  }
  fn r#getVoiceRegistrationState<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getVoiceRegistrationState(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getVoiceRegistrationState, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getVoiceRegistrationState(_arg_serial, _aidl_reply)
  }
  fn r#isNrDualConnectivityEnabled<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_isNrDualConnectivityEnabled(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#isNrDualConnectivityEnabled, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_isNrDualConnectivityEnabled(_arg_serial, _aidl_reply)
  }
  fn r#responseAcknowledgement<'a, >(&'a self) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_responseAcknowledgement()?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#responseAcknowledgement, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_responseAcknowledgement(_aidl_reply)
  }
  fn r#setAllowedNetworkTypesBitmap<'a, >(&'a self, _arg_serial: i32, _arg_networkTypeBitmap: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setAllowedNetworkTypesBitmap(_arg_serial, _arg_networkTypeBitmap)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setAllowedNetworkTypesBitmap, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setAllowedNetworkTypesBitmap(_arg_serial, _arg_networkTypeBitmap, _aidl_reply)
  }
  fn r#setBandMode<'a, >(&'a self, _arg_serial: i32, _arg_mode: crate::mangled::_7_android_8_hardware_5_radio_7_network_13_RadioBandMode) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setBandMode(_arg_serial, _arg_mode)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setBandMode, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setBandMode(_arg_serial, _arg_mode, _aidl_reply)
  }
  fn r#setBarringPassword<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_serial: i32, _arg_facility: &'l1 str, _arg_oldPassword: &'l2 str, _arg_newPassword: &'l3 str) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setBarringPassword(_arg_serial, _arg_facility, _arg_oldPassword, _arg_newPassword)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setBarringPassword, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setBarringPassword(_arg_serial, _arg_facility, _arg_oldPassword, _arg_newPassword, _aidl_reply)
  }
  fn r#setCdmaRoamingPreference<'a, >(&'a self, _arg_serial: i32, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_7_network_15_CdmaRoamingType) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setCdmaRoamingPreference(_arg_serial, _arg_type)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setCdmaRoamingPreference, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setCdmaRoamingPreference(_arg_serial, _arg_type, _aidl_reply)
  }
  fn r#setCellInfoListRate<'a, >(&'a self, _arg_serial: i32, _arg_rate: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setCellInfoListRate(_arg_serial, _arg_rate)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setCellInfoListRate, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setCellInfoListRate(_arg_serial, _arg_rate, _aidl_reply)
  }
  fn r#setIndicationFilter<'a, >(&'a self, _arg_serial: i32, _arg_indicationFilter: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setIndicationFilter(_arg_serial, _arg_indicationFilter)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setIndicationFilter, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setIndicationFilter(_arg_serial, _arg_indicationFilter, _aidl_reply)
  }
  fn r#setLinkCapacityReportingCriteria<'a, 'l1, 'l2, >(&'a self, _arg_serial: i32, _arg_hysteresisMs: i32, _arg_hysteresisDlKbps: i32, _arg_hysteresisUlKbps: i32, _arg_thresholdsDownlinkKbps: &'l1 [i32], _arg_thresholdsUplinkKbps: &'l2 [i32], _arg_accessNetwork: crate::mangled::_7_android_8_hardware_5_radio_13_AccessNetwork) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setLinkCapacityReportingCriteria(_arg_serial, _arg_hysteresisMs, _arg_hysteresisDlKbps, _arg_hysteresisUlKbps, _arg_thresholdsDownlinkKbps, _arg_thresholdsUplinkKbps, _arg_accessNetwork)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setLinkCapacityReportingCriteria, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setLinkCapacityReportingCriteria(_arg_serial, _arg_hysteresisMs, _arg_hysteresisDlKbps, _arg_hysteresisUlKbps, _arg_thresholdsDownlinkKbps, _arg_thresholdsUplinkKbps, _arg_accessNetwork, _aidl_reply)
  }
  fn r#setLocationUpdates<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setLocationUpdates(_arg_serial, _arg_enable)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setLocationUpdates, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setLocationUpdates(_arg_serial, _arg_enable, _aidl_reply)
  }
  fn r#setNetworkSelectionModeAutomatic<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setNetworkSelectionModeAutomatic(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setNetworkSelectionModeAutomatic, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setNetworkSelectionModeAutomatic(_arg_serial, _aidl_reply)
  }
  fn r#setNetworkSelectionModeManual<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_operatorNumeric: &'l1 str, _arg_ran: crate::mangled::_7_android_8_hardware_5_radio_13_AccessNetwork) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setNetworkSelectionModeManual(_arg_serial, _arg_operatorNumeric, _arg_ran)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setNetworkSelectionModeManual, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setNetworkSelectionModeManual(_arg_serial, _arg_operatorNumeric, _arg_ran, _aidl_reply)
  }
  fn r#setNrDualConnectivityState<'a, >(&'a self, _arg_serial: i32, _arg_nrDualConnectivityState: crate::mangled::_7_android_8_hardware_5_radio_7_network_23_NrDualConnectivityState) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setNrDualConnectivityState(_arg_serial, _arg_nrDualConnectivityState)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setNrDualConnectivityState, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setNrDualConnectivityState(_arg_serial, _arg_nrDualConnectivityState, _aidl_reply)
  }
  fn r#setResponseFunctions<'a, 'l1, 'l2, >(&'a self, _arg_radioNetworkResponse: &'l1 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_7_network_21_IRadioNetworkResponse>, _arg_radioNetworkIndication: &'l2 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_7_network_23_IRadioNetworkIndication>) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setResponseFunctions(_arg_radioNetworkResponse, _arg_radioNetworkIndication)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setResponseFunctions, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setResponseFunctions(_arg_radioNetworkResponse, _arg_radioNetworkIndication, _aidl_reply)
  }
  fn r#setSignalStrengthReportingCriteria<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_signalThresholdInfos: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_7_network_19_SignalThresholdInfo]) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setSignalStrengthReportingCriteria(_arg_serial, _arg_signalThresholdInfos)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setSignalStrengthReportingCriteria, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setSignalStrengthReportingCriteria(_arg_serial, _arg_signalThresholdInfos, _aidl_reply)
  }
  fn r#setSuppServiceNotifications<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setSuppServiceNotifications(_arg_serial, _arg_enable)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setSuppServiceNotifications, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setSuppServiceNotifications(_arg_serial, _arg_enable, _aidl_reply)
  }
  fn r#setSystemSelectionChannels<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_specifyChannels: bool, _arg_specifiers: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_7_network_20_RadioAccessSpecifier]) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setSystemSelectionChannels(_arg_serial, _arg_specifyChannels, _arg_specifiers)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setSystemSelectionChannels, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setSystemSelectionChannels(_arg_serial, _arg_specifyChannels, _arg_specifiers, _aidl_reply)
  }
  fn r#startNetworkScan<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_request: &'l1 crate::mangled::_7_android_8_hardware_5_radio_7_network_18_NetworkScanRequest) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_startNetworkScan(_arg_serial, _arg_request)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#startNetworkScan, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_startNetworkScan(_arg_serial, _arg_request, _aidl_reply)
  }
  fn r#stopNetworkScan<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_stopNetworkScan(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#stopNetworkScan, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_stopNetworkScan(_arg_serial, _aidl_reply)
  }
  fn r#supplyNetworkDepersonalization<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_netPin: &'l1 str) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_supplyNetworkDepersonalization(_arg_serial, _arg_netPin)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#supplyNetworkDepersonalization, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_supplyNetworkDepersonalization(_arg_serial, _arg_netPin, _aidl_reply)
  }
  fn r#setUsageSetting<'a, >(&'a self, _arg_serial: i32, _arg_usageSetting: crate::mangled::_7_android_8_hardware_5_radio_7_network_12_UsageSetting) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setUsageSetting(_arg_serial, _arg_usageSetting)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setUsageSetting, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setUsageSetting(_arg_serial, _arg_usageSetting, _aidl_reply)
  }
  fn r#getUsageSetting<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getUsageSetting(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getUsageSetting, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getUsageSetting(_arg_serial, _aidl_reply)
  }
  fn r#setEmergencyMode<'a, >(&'a self, _arg_serial: i32, _arg_emcModeType: crate::mangled::_7_android_8_hardware_5_radio_7_network_13_EmergencyMode) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setEmergencyMode(_arg_serial, _arg_emcModeType)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setEmergencyMode, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setEmergencyMode(_arg_serial, _arg_emcModeType, _aidl_reply)
  }
  fn r#triggerEmergencyNetworkScan<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_request: &'l1 crate::mangled::_7_android_8_hardware_5_radio_7_network_27_EmergencyNetworkScanTrigger) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_triggerEmergencyNetworkScan(_arg_serial, _arg_request)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#triggerEmergencyNetworkScan, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_triggerEmergencyNetworkScan(_arg_serial, _arg_request, _aidl_reply)
  }
  fn r#cancelEmergencyNetworkScan<'a, >(&'a self, _arg_serial: i32, _arg_resetScan: bool) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_cancelEmergencyNetworkScan(_arg_serial, _arg_resetScan)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#cancelEmergencyNetworkScan, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_cancelEmergencyNetworkScan(_arg_serial, _arg_resetScan, _aidl_reply)
  }
  fn r#exitEmergencyMode<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_exitEmergencyMode(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#exitEmergencyMode, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_exitEmergencyMode(_arg_serial, _aidl_reply)
  }
  fn r#setNullCipherAndIntegrityEnabled<'a, >(&'a self, _arg_serial: i32, _arg_enabled: bool) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setNullCipherAndIntegrityEnabled(_arg_serial, _arg_enabled)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setNullCipherAndIntegrityEnabled, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setNullCipherAndIntegrityEnabled(_arg_serial, _arg_enabled, _aidl_reply)
  }
  fn r#isNullCipherAndIntegrityEnabled<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_isNullCipherAndIntegrityEnabled(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#isNullCipherAndIntegrityEnabled, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_isNullCipherAndIntegrityEnabled(_arg_serial, _aidl_reply)
  }
  fn r#isN1ModeEnabled<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_isN1ModeEnabled(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#isN1ModeEnabled, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_isN1ModeEnabled(_arg_serial, _aidl_reply)
  }
  fn r#setN1ModeEnabled<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setN1ModeEnabled(_arg_serial, _arg_enable)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setN1ModeEnabled, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setN1ModeEnabled(_arg_serial, _arg_enable, _aidl_reply)
  }
  fn r#isCellularIdentifierTransparencyEnabled<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_isCellularIdentifierTransparencyEnabled(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#isCellularIdentifierTransparencyEnabled, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_isCellularIdentifierTransparencyEnabled(_arg_serial, _aidl_reply)
  }
  fn r#setCellularIdentifierTransparencyEnabled<'a, >(&'a self, _arg_serial: i32, _arg_enabled: bool) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setCellularIdentifierTransparencyEnabled(_arg_serial, _arg_enabled)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setCellularIdentifierTransparencyEnabled, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setCellularIdentifierTransparencyEnabled(_arg_serial, _arg_enabled, _aidl_reply)
  }
  fn r#setSecurityAlgorithmsUpdatedEnabled<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setSecurityAlgorithmsUpdatedEnabled(_arg_serial, _arg_enable)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setSecurityAlgorithmsUpdatedEnabled, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setSecurityAlgorithmsUpdatedEnabled(_arg_serial, _arg_enable, _aidl_reply)
  }
  fn r#isSecurityAlgorithmsUpdatedEnabled<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_isSecurityAlgorithmsUpdatedEnabled(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#isSecurityAlgorithmsUpdatedEnabled, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_isSecurityAlgorithmsUpdatedEnabled(_arg_serial, _aidl_reply)
  }
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> {
    let _aidl_version = self.cached_version.load(core::sync::atomic::Ordering::Relaxed);
    if _aidl_version != -1 { return Ok(_aidl_version); }
    let _aidl_data = self.build_parcel_getInterfaceVersion()?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getInterfaceVersion, _aidl_data, FLAG_PRIVATE_LOCAL);
    self.read_response_getInterfaceVersion(_aidl_reply)
  }
}
impl<P: binder::BinderAsyncPool> IRadioNetworkAsync<P> for BpRadioNetwork {
  fn r#getAllowedNetworkTypesBitmap<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getAllowedNetworkTypesBitmap(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getAllowedNetworkTypesBitmap, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getAllowedNetworkTypesBitmap(_arg_serial, _aidl_reply)
      }
    )
  }
  fn r#getAvailableBandModes<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getAvailableBandModes(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getAvailableBandModes, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getAvailableBandModes(_arg_serial, _aidl_reply)
      }
    )
  }
  fn r#getAvailableNetworks<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getAvailableNetworks(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getAvailableNetworks, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getAvailableNetworks(_arg_serial, _aidl_reply)
      }
    )
  }
  fn r#getBarringInfo<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getBarringInfo(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getBarringInfo, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getBarringInfo(_arg_serial, _aidl_reply)
      }
    )
  }
  fn r#getCdmaRoamingPreference<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getCdmaRoamingPreference(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getCdmaRoamingPreference, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getCdmaRoamingPreference(_arg_serial, _aidl_reply)
      }
    )
  }
  fn r#getCellInfoList<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getCellInfoList(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getCellInfoList, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getCellInfoList(_arg_serial, _aidl_reply)
      }
    )
  }
  fn r#getDataRegistrationState<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getDataRegistrationState(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getDataRegistrationState, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getDataRegistrationState(_arg_serial, _aidl_reply)
      }
    )
  }
  fn r#getImsRegistrationState<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getImsRegistrationState(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getImsRegistrationState, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getImsRegistrationState(_arg_serial, _aidl_reply)
      }
    )
  }
  fn r#getNetworkSelectionMode<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getNetworkSelectionMode(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getNetworkSelectionMode, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getNetworkSelectionMode(_arg_serial, _aidl_reply)
      }
    )
  }
  fn r#getOperator<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getOperator(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getOperator, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getOperator(_arg_serial, _aidl_reply)
      }
    )
  }
  fn r#getSignalStrength<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getSignalStrength(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getSignalStrength, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getSignalStrength(_arg_serial, _aidl_reply)
      }
    )
  }
  fn r#getSystemSelectionChannels<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getSystemSelectionChannels(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getSystemSelectionChannels, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getSystemSelectionChannels(_arg_serial, _aidl_reply)
      }
    )
  }
  fn r#getVoiceRadioTechnology<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getVoiceRadioTechnology(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getVoiceRadioTechnology, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getVoiceRadioTechnology(_arg_serial, _aidl_reply)
      }
    )
  }
  fn r#getVoiceRegistrationState<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getVoiceRegistrationState(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getVoiceRegistrationState, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getVoiceRegistrationState(_arg_serial, _aidl_reply)
      }
    )
  }
  fn r#isNrDualConnectivityEnabled<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_isNrDualConnectivityEnabled(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#isNrDualConnectivityEnabled, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_isNrDualConnectivityEnabled(_arg_serial, _aidl_reply)
      }
    )
  }
  fn r#responseAcknowledgement<'a, >(&'a self) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_responseAcknowledgement() {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#responseAcknowledgement, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_responseAcknowledgement(_aidl_reply)
      }
    )
  }
  fn r#setAllowedNetworkTypesBitmap<'a, >(&'a self, _arg_serial: i32, _arg_networkTypeBitmap: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setAllowedNetworkTypesBitmap(_arg_serial, _arg_networkTypeBitmap) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setAllowedNetworkTypesBitmap, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setAllowedNetworkTypesBitmap(_arg_serial, _arg_networkTypeBitmap, _aidl_reply)
      }
    )
  }
  fn r#setBandMode<'a, >(&'a self, _arg_serial: i32, _arg_mode: crate::mangled::_7_android_8_hardware_5_radio_7_network_13_RadioBandMode) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setBandMode(_arg_serial, _arg_mode) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setBandMode, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setBandMode(_arg_serial, _arg_mode, _aidl_reply)
      }
    )
  }
  fn r#setBarringPassword<'a, >(&'a self, _arg_serial: i32, _arg_facility: &'a str, _arg_oldPassword: &'a str, _arg_newPassword: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setBarringPassword(_arg_serial, _arg_facility, _arg_oldPassword, _arg_newPassword) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setBarringPassword, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setBarringPassword(_arg_serial, _arg_facility, _arg_oldPassword, _arg_newPassword, _aidl_reply)
      }
    )
  }
  fn r#setCdmaRoamingPreference<'a, >(&'a self, _arg_serial: i32, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_7_network_15_CdmaRoamingType) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setCdmaRoamingPreference(_arg_serial, _arg_type) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setCdmaRoamingPreference, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setCdmaRoamingPreference(_arg_serial, _arg_type, _aidl_reply)
      }
    )
  }
  fn r#setCellInfoListRate<'a, >(&'a self, _arg_serial: i32, _arg_rate: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setCellInfoListRate(_arg_serial, _arg_rate) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setCellInfoListRate, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setCellInfoListRate(_arg_serial, _arg_rate, _aidl_reply)
      }
    )
  }
  fn r#setIndicationFilter<'a, >(&'a self, _arg_serial: i32, _arg_indicationFilter: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setIndicationFilter(_arg_serial, _arg_indicationFilter) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setIndicationFilter, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setIndicationFilter(_arg_serial, _arg_indicationFilter, _aidl_reply)
      }
    )
  }
  fn r#setLinkCapacityReportingCriteria<'a, >(&'a self, _arg_serial: i32, _arg_hysteresisMs: i32, _arg_hysteresisDlKbps: i32, _arg_hysteresisUlKbps: i32, _arg_thresholdsDownlinkKbps: &'a [i32], _arg_thresholdsUplinkKbps: &'a [i32], _arg_accessNetwork: crate::mangled::_7_android_8_hardware_5_radio_13_AccessNetwork) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setLinkCapacityReportingCriteria(_arg_serial, _arg_hysteresisMs, _arg_hysteresisDlKbps, _arg_hysteresisUlKbps, _arg_thresholdsDownlinkKbps, _arg_thresholdsUplinkKbps, _arg_accessNetwork) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setLinkCapacityReportingCriteria, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setLinkCapacityReportingCriteria(_arg_serial, _arg_hysteresisMs, _arg_hysteresisDlKbps, _arg_hysteresisUlKbps, _arg_thresholdsDownlinkKbps, _arg_thresholdsUplinkKbps, _arg_accessNetwork, _aidl_reply)
      }
    )
  }
  fn r#setLocationUpdates<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setLocationUpdates(_arg_serial, _arg_enable) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setLocationUpdates, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setLocationUpdates(_arg_serial, _arg_enable, _aidl_reply)
      }
    )
  }
  fn r#setNetworkSelectionModeAutomatic<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setNetworkSelectionModeAutomatic(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setNetworkSelectionModeAutomatic, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setNetworkSelectionModeAutomatic(_arg_serial, _aidl_reply)
      }
    )
  }
  fn r#setNetworkSelectionModeManual<'a, >(&'a self, _arg_serial: i32, _arg_operatorNumeric: &'a str, _arg_ran: crate::mangled::_7_android_8_hardware_5_radio_13_AccessNetwork) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setNetworkSelectionModeManual(_arg_serial, _arg_operatorNumeric, _arg_ran) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setNetworkSelectionModeManual, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setNetworkSelectionModeManual(_arg_serial, _arg_operatorNumeric, _arg_ran, _aidl_reply)
      }
    )
  }
  fn r#setNrDualConnectivityState<'a, >(&'a self, _arg_serial: i32, _arg_nrDualConnectivityState: crate::mangled::_7_android_8_hardware_5_radio_7_network_23_NrDualConnectivityState) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setNrDualConnectivityState(_arg_serial, _arg_nrDualConnectivityState) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setNrDualConnectivityState, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setNrDualConnectivityState(_arg_serial, _arg_nrDualConnectivityState, _aidl_reply)
      }
    )
  }
  fn r#setResponseFunctions<'a, >(&'a self, _arg_radioNetworkResponse: &'a binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_7_network_21_IRadioNetworkResponse>, _arg_radioNetworkIndication: &'a binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_7_network_23_IRadioNetworkIndication>) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setResponseFunctions(_arg_radioNetworkResponse, _arg_radioNetworkIndication) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setResponseFunctions, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setResponseFunctions(_arg_radioNetworkResponse, _arg_radioNetworkIndication, _aidl_reply)
      }
    )
  }
  fn r#setSignalStrengthReportingCriteria<'a, >(&'a self, _arg_serial: i32, _arg_signalThresholdInfos: &'a [crate::mangled::_7_android_8_hardware_5_radio_7_network_19_SignalThresholdInfo]) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setSignalStrengthReportingCriteria(_arg_serial, _arg_signalThresholdInfos) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setSignalStrengthReportingCriteria, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setSignalStrengthReportingCriteria(_arg_serial, _arg_signalThresholdInfos, _aidl_reply)
      }
    )
  }
  fn r#setSuppServiceNotifications<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setSuppServiceNotifications(_arg_serial, _arg_enable) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setSuppServiceNotifications, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setSuppServiceNotifications(_arg_serial, _arg_enable, _aidl_reply)
      }
    )
  }
  fn r#setSystemSelectionChannels<'a, >(&'a self, _arg_serial: i32, _arg_specifyChannels: bool, _arg_specifiers: &'a [crate::mangled::_7_android_8_hardware_5_radio_7_network_20_RadioAccessSpecifier]) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setSystemSelectionChannels(_arg_serial, _arg_specifyChannels, _arg_specifiers) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setSystemSelectionChannels, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setSystemSelectionChannels(_arg_serial, _arg_specifyChannels, _arg_specifiers, _aidl_reply)
      }
    )
  }
  fn r#startNetworkScan<'a, >(&'a self, _arg_serial: i32, _arg_request: &'a crate::mangled::_7_android_8_hardware_5_radio_7_network_18_NetworkScanRequest) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_startNetworkScan(_arg_serial, _arg_request) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#startNetworkScan, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_startNetworkScan(_arg_serial, _arg_request, _aidl_reply)
      }
    )
  }
  fn r#stopNetworkScan<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_stopNetworkScan(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#stopNetworkScan, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_stopNetworkScan(_arg_serial, _aidl_reply)
      }
    )
  }
  fn r#supplyNetworkDepersonalization<'a, >(&'a self, _arg_serial: i32, _arg_netPin: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_supplyNetworkDepersonalization(_arg_serial, _arg_netPin) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#supplyNetworkDepersonalization, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_supplyNetworkDepersonalization(_arg_serial, _arg_netPin, _aidl_reply)
      }
    )
  }
  fn r#setUsageSetting<'a, >(&'a self, _arg_serial: i32, _arg_usageSetting: crate::mangled::_7_android_8_hardware_5_radio_7_network_12_UsageSetting) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setUsageSetting(_arg_serial, _arg_usageSetting) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setUsageSetting, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setUsageSetting(_arg_serial, _arg_usageSetting, _aidl_reply)
      }
    )
  }
  fn r#getUsageSetting<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getUsageSetting(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getUsageSetting, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getUsageSetting(_arg_serial, _aidl_reply)
      }
    )
  }
  fn r#setEmergencyMode<'a, >(&'a self, _arg_serial: i32, _arg_emcModeType: crate::mangled::_7_android_8_hardware_5_radio_7_network_13_EmergencyMode) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setEmergencyMode(_arg_serial, _arg_emcModeType) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setEmergencyMode, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setEmergencyMode(_arg_serial, _arg_emcModeType, _aidl_reply)
      }
    )
  }
  fn r#triggerEmergencyNetworkScan<'a, >(&'a self, _arg_serial: i32, _arg_request: &'a crate::mangled::_7_android_8_hardware_5_radio_7_network_27_EmergencyNetworkScanTrigger) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_triggerEmergencyNetworkScan(_arg_serial, _arg_request) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#triggerEmergencyNetworkScan, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_triggerEmergencyNetworkScan(_arg_serial, _arg_request, _aidl_reply)
      }
    )
  }
  fn r#cancelEmergencyNetworkScan<'a, >(&'a self, _arg_serial: i32, _arg_resetScan: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_cancelEmergencyNetworkScan(_arg_serial, _arg_resetScan) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#cancelEmergencyNetworkScan, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_cancelEmergencyNetworkScan(_arg_serial, _arg_resetScan, _aidl_reply)
      }
    )
  }
  fn r#exitEmergencyMode<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_exitEmergencyMode(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#exitEmergencyMode, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_exitEmergencyMode(_arg_serial, _aidl_reply)
      }
    )
  }
  fn r#setNullCipherAndIntegrityEnabled<'a, >(&'a self, _arg_serial: i32, _arg_enabled: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setNullCipherAndIntegrityEnabled(_arg_serial, _arg_enabled) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setNullCipherAndIntegrityEnabled, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setNullCipherAndIntegrityEnabled(_arg_serial, _arg_enabled, _aidl_reply)
      }
    )
  }
  fn r#isNullCipherAndIntegrityEnabled<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_isNullCipherAndIntegrityEnabled(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#isNullCipherAndIntegrityEnabled, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_isNullCipherAndIntegrityEnabled(_arg_serial, _aidl_reply)
      }
    )
  }
  fn r#isN1ModeEnabled<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_isN1ModeEnabled(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#isN1ModeEnabled, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_isN1ModeEnabled(_arg_serial, _aidl_reply)
      }
    )
  }
  fn r#setN1ModeEnabled<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setN1ModeEnabled(_arg_serial, _arg_enable) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setN1ModeEnabled, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setN1ModeEnabled(_arg_serial, _arg_enable, _aidl_reply)
      }
    )
  }
  fn r#isCellularIdentifierTransparencyEnabled<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_isCellularIdentifierTransparencyEnabled(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#isCellularIdentifierTransparencyEnabled, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_isCellularIdentifierTransparencyEnabled(_arg_serial, _aidl_reply)
      }
    )
  }
  fn r#setCellularIdentifierTransparencyEnabled<'a, >(&'a self, _arg_serial: i32, _arg_enabled: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setCellularIdentifierTransparencyEnabled(_arg_serial, _arg_enabled) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setCellularIdentifierTransparencyEnabled, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setCellularIdentifierTransparencyEnabled(_arg_serial, _arg_enabled, _aidl_reply)
      }
    )
  }
  fn r#setSecurityAlgorithmsUpdatedEnabled<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setSecurityAlgorithmsUpdatedEnabled(_arg_serial, _arg_enable) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setSecurityAlgorithmsUpdatedEnabled, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setSecurityAlgorithmsUpdatedEnabled(_arg_serial, _arg_enable, _aidl_reply)
      }
    )
  }
  fn r#isSecurityAlgorithmsUpdatedEnabled<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_isSecurityAlgorithmsUpdatedEnabled(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#isSecurityAlgorithmsUpdatedEnabled, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_isSecurityAlgorithmsUpdatedEnabled(_arg_serial, _aidl_reply)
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
impl IRadioNetwork for binder::binder_impl::Binder<BnRadioNetwork> {
  fn r#getAllowedNetworkTypesBitmap<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#getAllowedNetworkTypesBitmap(_arg_serial) }
  fn r#getAvailableBandModes<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#getAvailableBandModes(_arg_serial) }
  fn r#getAvailableNetworks<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#getAvailableNetworks(_arg_serial) }
  fn r#getBarringInfo<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#getBarringInfo(_arg_serial) }
  fn r#getCdmaRoamingPreference<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#getCdmaRoamingPreference(_arg_serial) }
  fn r#getCellInfoList<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#getCellInfoList(_arg_serial) }
  fn r#getDataRegistrationState<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#getDataRegistrationState(_arg_serial) }
  fn r#getImsRegistrationState<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#getImsRegistrationState(_arg_serial) }
  fn r#getNetworkSelectionMode<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#getNetworkSelectionMode(_arg_serial) }
  fn r#getOperator<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#getOperator(_arg_serial) }
  fn r#getSignalStrength<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#getSignalStrength(_arg_serial) }
  fn r#getSystemSelectionChannels<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#getSystemSelectionChannels(_arg_serial) }
  fn r#getVoiceRadioTechnology<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#getVoiceRadioTechnology(_arg_serial) }
  fn r#getVoiceRegistrationState<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#getVoiceRegistrationState(_arg_serial) }
  fn r#isNrDualConnectivityEnabled<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#isNrDualConnectivityEnabled(_arg_serial) }
  fn r#responseAcknowledgement<'a, >(&'a self) -> binder::Result<()> { self.0.r#responseAcknowledgement() }
  fn r#setAllowedNetworkTypesBitmap<'a, >(&'a self, _arg_serial: i32, _arg_networkTypeBitmap: i32) -> binder::Result<()> { self.0.r#setAllowedNetworkTypesBitmap(_arg_serial, _arg_networkTypeBitmap) }
  fn r#setBandMode<'a, >(&'a self, _arg_serial: i32, _arg_mode: crate::mangled::_7_android_8_hardware_5_radio_7_network_13_RadioBandMode) -> binder::Result<()> { self.0.r#setBandMode(_arg_serial, _arg_mode) }
  fn r#setBarringPassword<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_serial: i32, _arg_facility: &'l1 str, _arg_oldPassword: &'l2 str, _arg_newPassword: &'l3 str) -> binder::Result<()> { self.0.r#setBarringPassword(_arg_serial, _arg_facility, _arg_oldPassword, _arg_newPassword) }
  fn r#setCdmaRoamingPreference<'a, >(&'a self, _arg_serial: i32, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_7_network_15_CdmaRoamingType) -> binder::Result<()> { self.0.r#setCdmaRoamingPreference(_arg_serial, _arg_type) }
  fn r#setCellInfoListRate<'a, >(&'a self, _arg_serial: i32, _arg_rate: i32) -> binder::Result<()> { self.0.r#setCellInfoListRate(_arg_serial, _arg_rate) }
  fn r#setIndicationFilter<'a, >(&'a self, _arg_serial: i32, _arg_indicationFilter: i32) -> binder::Result<()> { self.0.r#setIndicationFilter(_arg_serial, _arg_indicationFilter) }
  fn r#setLinkCapacityReportingCriteria<'a, 'l1, 'l2, >(&'a self, _arg_serial: i32, _arg_hysteresisMs: i32, _arg_hysteresisDlKbps: i32, _arg_hysteresisUlKbps: i32, _arg_thresholdsDownlinkKbps: &'l1 [i32], _arg_thresholdsUplinkKbps: &'l2 [i32], _arg_accessNetwork: crate::mangled::_7_android_8_hardware_5_radio_13_AccessNetwork) -> binder::Result<()> { self.0.r#setLinkCapacityReportingCriteria(_arg_serial, _arg_hysteresisMs, _arg_hysteresisDlKbps, _arg_hysteresisUlKbps, _arg_thresholdsDownlinkKbps, _arg_thresholdsUplinkKbps, _arg_accessNetwork) }
  fn r#setLocationUpdates<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::Result<()> { self.0.r#setLocationUpdates(_arg_serial, _arg_enable) }
  fn r#setNetworkSelectionModeAutomatic<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#setNetworkSelectionModeAutomatic(_arg_serial) }
  fn r#setNetworkSelectionModeManual<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_operatorNumeric: &'l1 str, _arg_ran: crate::mangled::_7_android_8_hardware_5_radio_13_AccessNetwork) -> binder::Result<()> { self.0.r#setNetworkSelectionModeManual(_arg_serial, _arg_operatorNumeric, _arg_ran) }
  fn r#setNrDualConnectivityState<'a, >(&'a self, _arg_serial: i32, _arg_nrDualConnectivityState: crate::mangled::_7_android_8_hardware_5_radio_7_network_23_NrDualConnectivityState) -> binder::Result<()> { self.0.r#setNrDualConnectivityState(_arg_serial, _arg_nrDualConnectivityState) }
  fn r#setResponseFunctions<'a, 'l1, 'l2, >(&'a self, _arg_radioNetworkResponse: &'l1 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_7_network_21_IRadioNetworkResponse>, _arg_radioNetworkIndication: &'l2 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_7_network_23_IRadioNetworkIndication>) -> binder::Result<()> { self.0.r#setResponseFunctions(_arg_radioNetworkResponse, _arg_radioNetworkIndication) }
  fn r#setSignalStrengthReportingCriteria<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_signalThresholdInfos: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_7_network_19_SignalThresholdInfo]) -> binder::Result<()> { self.0.r#setSignalStrengthReportingCriteria(_arg_serial, _arg_signalThresholdInfos) }
  fn r#setSuppServiceNotifications<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::Result<()> { self.0.r#setSuppServiceNotifications(_arg_serial, _arg_enable) }
  fn r#setSystemSelectionChannels<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_specifyChannels: bool, _arg_specifiers: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_7_network_20_RadioAccessSpecifier]) -> binder::Result<()> { self.0.r#setSystemSelectionChannels(_arg_serial, _arg_specifyChannels, _arg_specifiers) }
  fn r#startNetworkScan<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_request: &'l1 crate::mangled::_7_android_8_hardware_5_radio_7_network_18_NetworkScanRequest) -> binder::Result<()> { self.0.r#startNetworkScan(_arg_serial, _arg_request) }
  fn r#stopNetworkScan<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#stopNetworkScan(_arg_serial) }
  fn r#supplyNetworkDepersonalization<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_netPin: &'l1 str) -> binder::Result<()> { self.0.r#supplyNetworkDepersonalization(_arg_serial, _arg_netPin) }
  fn r#setUsageSetting<'a, >(&'a self, _arg_serial: i32, _arg_usageSetting: crate::mangled::_7_android_8_hardware_5_radio_7_network_12_UsageSetting) -> binder::Result<()> { self.0.r#setUsageSetting(_arg_serial, _arg_usageSetting) }
  fn r#getUsageSetting<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#getUsageSetting(_arg_serial) }
  fn r#setEmergencyMode<'a, >(&'a self, _arg_serial: i32, _arg_emcModeType: crate::mangled::_7_android_8_hardware_5_radio_7_network_13_EmergencyMode) -> binder::Result<()> { self.0.r#setEmergencyMode(_arg_serial, _arg_emcModeType) }
  fn r#triggerEmergencyNetworkScan<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_request: &'l1 crate::mangled::_7_android_8_hardware_5_radio_7_network_27_EmergencyNetworkScanTrigger) -> binder::Result<()> { self.0.r#triggerEmergencyNetworkScan(_arg_serial, _arg_request) }
  fn r#cancelEmergencyNetworkScan<'a, >(&'a self, _arg_serial: i32, _arg_resetScan: bool) -> binder::Result<()> { self.0.r#cancelEmergencyNetworkScan(_arg_serial, _arg_resetScan) }
  fn r#exitEmergencyMode<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#exitEmergencyMode(_arg_serial) }
  fn r#setNullCipherAndIntegrityEnabled<'a, >(&'a self, _arg_serial: i32, _arg_enabled: bool) -> binder::Result<()> { self.0.r#setNullCipherAndIntegrityEnabled(_arg_serial, _arg_enabled) }
  fn r#isNullCipherAndIntegrityEnabled<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#isNullCipherAndIntegrityEnabled(_arg_serial) }
  fn r#isN1ModeEnabled<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#isN1ModeEnabled(_arg_serial) }
  fn r#setN1ModeEnabled<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::Result<()> { self.0.r#setN1ModeEnabled(_arg_serial, _arg_enable) }
  fn r#isCellularIdentifierTransparencyEnabled<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#isCellularIdentifierTransparencyEnabled(_arg_serial) }
  fn r#setCellularIdentifierTransparencyEnabled<'a, >(&'a self, _arg_serial: i32, _arg_enabled: bool) -> binder::Result<()> { self.0.r#setCellularIdentifierTransparencyEnabled(_arg_serial, _arg_enabled) }
  fn r#setSecurityAlgorithmsUpdatedEnabled<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::Result<()> { self.0.r#setSecurityAlgorithmsUpdatedEnabled(_arg_serial, _arg_enable) }
  fn r#isSecurityAlgorithmsUpdatedEnabled<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#isSecurityAlgorithmsUpdatedEnabled(_arg_serial) }
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> { self.0.r#getInterfaceVersion() }
}
fn on_transact(_aidl_service: &dyn IRadioNetwork, _aidl_code: binder::binder_impl::TransactionCode, _aidl_data: &binder::binder_impl::BorrowedParcel<'_>, _aidl_reply: &mut binder::binder_impl::BorrowedParcel<'_>) -> core::result::Result<(), binder::StatusCode> {
  match _aidl_code {
    transactions::r#getAllowedNetworkTypesBitmap => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getAllowedNetworkTypesBitmap(_arg_serial);
      Ok(())
    }
    transactions::r#getAvailableBandModes => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getAvailableBandModes(_arg_serial);
      Ok(())
    }
    transactions::r#getAvailableNetworks => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getAvailableNetworks(_arg_serial);
      Ok(())
    }
    transactions::r#getBarringInfo => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getBarringInfo(_arg_serial);
      Ok(())
    }
    transactions::r#getCdmaRoamingPreference => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getCdmaRoamingPreference(_arg_serial);
      Ok(())
    }
    transactions::r#getCellInfoList => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getCellInfoList(_arg_serial);
      Ok(())
    }
    transactions::r#getDataRegistrationState => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getDataRegistrationState(_arg_serial);
      Ok(())
    }
    transactions::r#getImsRegistrationState => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getImsRegistrationState(_arg_serial);
      Ok(())
    }
    transactions::r#getNetworkSelectionMode => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getNetworkSelectionMode(_arg_serial);
      Ok(())
    }
    transactions::r#getOperator => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getOperator(_arg_serial);
      Ok(())
    }
    transactions::r#getSignalStrength => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getSignalStrength(_arg_serial);
      Ok(())
    }
    transactions::r#getSystemSelectionChannels => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getSystemSelectionChannels(_arg_serial);
      Ok(())
    }
    transactions::r#getVoiceRadioTechnology => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getVoiceRadioTechnology(_arg_serial);
      Ok(())
    }
    transactions::r#getVoiceRegistrationState => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getVoiceRegistrationState(_arg_serial);
      Ok(())
    }
    transactions::r#isNrDualConnectivityEnabled => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#isNrDualConnectivityEnabled(_arg_serial);
      Ok(())
    }
    transactions::r#responseAcknowledgement => {
      let _aidl_return = _aidl_service.r#responseAcknowledgement();
      Ok(())
    }
    transactions::r#setAllowedNetworkTypesBitmap => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_networkTypeBitmap: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setAllowedNetworkTypesBitmap(_arg_serial, _arg_networkTypeBitmap);
      Ok(())
    }
    transactions::r#setBandMode => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_mode: crate::mangled::_7_android_8_hardware_5_radio_7_network_13_RadioBandMode = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setBandMode(_arg_serial, _arg_mode);
      Ok(())
    }
    transactions::r#setBarringPassword => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_facility: alloc::string::String = _aidl_data.read()?;
      let _arg_oldPassword: alloc::string::String = _aidl_data.read()?;
      let _arg_newPassword: alloc::string::String = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setBarringPassword(_arg_serial, &_arg_facility, &_arg_oldPassword, &_arg_newPassword);
      Ok(())
    }
    transactions::r#setCdmaRoamingPreference => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_7_network_15_CdmaRoamingType = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setCdmaRoamingPreference(_arg_serial, _arg_type);
      Ok(())
    }
    transactions::r#setCellInfoListRate => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_rate: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setCellInfoListRate(_arg_serial, _arg_rate);
      Ok(())
    }
    transactions::r#setIndicationFilter => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_indicationFilter: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setIndicationFilter(_arg_serial, _arg_indicationFilter);
      Ok(())
    }
    transactions::r#setLinkCapacityReportingCriteria => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_hysteresisMs: i32 = _aidl_data.read()?;
      let _arg_hysteresisDlKbps: i32 = _aidl_data.read()?;
      let _arg_hysteresisUlKbps: i32 = _aidl_data.read()?;
      let _arg_thresholdsDownlinkKbps: alloc::vec::Vec<i32> = _aidl_data.read()?;
      let _arg_thresholdsUplinkKbps: alloc::vec::Vec<i32> = _aidl_data.read()?;
      let _arg_accessNetwork: crate::mangled::_7_android_8_hardware_5_radio_13_AccessNetwork = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setLinkCapacityReportingCriteria(_arg_serial, _arg_hysteresisMs, _arg_hysteresisDlKbps, _arg_hysteresisUlKbps, &_arg_thresholdsDownlinkKbps, &_arg_thresholdsUplinkKbps, _arg_accessNetwork);
      Ok(())
    }
    transactions::r#setLocationUpdates => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_enable: bool = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setLocationUpdates(_arg_serial, _arg_enable);
      Ok(())
    }
    transactions::r#setNetworkSelectionModeAutomatic => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setNetworkSelectionModeAutomatic(_arg_serial);
      Ok(())
    }
    transactions::r#setNetworkSelectionModeManual => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_operatorNumeric: alloc::string::String = _aidl_data.read()?;
      let _arg_ran: crate::mangled::_7_android_8_hardware_5_radio_13_AccessNetwork = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setNetworkSelectionModeManual(_arg_serial, &_arg_operatorNumeric, _arg_ran);
      Ok(())
    }
    transactions::r#setNrDualConnectivityState => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_nrDualConnectivityState: crate::mangled::_7_android_8_hardware_5_radio_7_network_23_NrDualConnectivityState = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setNrDualConnectivityState(_arg_serial, _arg_nrDualConnectivityState);
      Ok(())
    }
    transactions::r#setResponseFunctions => {
      let _arg_radioNetworkResponse: binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_7_network_21_IRadioNetworkResponse> = _aidl_data.read()?;
      let _arg_radioNetworkIndication: binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_7_network_23_IRadioNetworkIndication> = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setResponseFunctions(&_arg_radioNetworkResponse, &_arg_radioNetworkIndication);
      Ok(())
    }
    transactions::r#setSignalStrengthReportingCriteria => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_signalThresholdInfos: alloc::vec::Vec<crate::mangled::_7_android_8_hardware_5_radio_7_network_19_SignalThresholdInfo> = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setSignalStrengthReportingCriteria(_arg_serial, &_arg_signalThresholdInfos);
      Ok(())
    }
    transactions::r#setSuppServiceNotifications => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_enable: bool = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setSuppServiceNotifications(_arg_serial, _arg_enable);
      Ok(())
    }
    transactions::r#setSystemSelectionChannels => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_specifyChannels: bool = _aidl_data.read()?;
      let _arg_specifiers: alloc::vec::Vec<crate::mangled::_7_android_8_hardware_5_radio_7_network_20_RadioAccessSpecifier> = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setSystemSelectionChannels(_arg_serial, _arg_specifyChannels, &_arg_specifiers);
      Ok(())
    }
    transactions::r#startNetworkScan => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_request: crate::mangled::_7_android_8_hardware_5_radio_7_network_18_NetworkScanRequest = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#startNetworkScan(_arg_serial, &_arg_request);
      Ok(())
    }
    transactions::r#stopNetworkScan => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#stopNetworkScan(_arg_serial);
      Ok(())
    }
    transactions::r#supplyNetworkDepersonalization => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_netPin: alloc::string::String = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#supplyNetworkDepersonalization(_arg_serial, &_arg_netPin);
      Ok(())
    }
    transactions::r#setUsageSetting => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_usageSetting: crate::mangled::_7_android_8_hardware_5_radio_7_network_12_UsageSetting = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setUsageSetting(_arg_serial, _arg_usageSetting);
      Ok(())
    }
    transactions::r#getUsageSetting => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getUsageSetting(_arg_serial);
      Ok(())
    }
    transactions::r#setEmergencyMode => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_emcModeType: crate::mangled::_7_android_8_hardware_5_radio_7_network_13_EmergencyMode = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setEmergencyMode(_arg_serial, _arg_emcModeType);
      Ok(())
    }
    transactions::r#triggerEmergencyNetworkScan => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_request: crate::mangled::_7_android_8_hardware_5_radio_7_network_27_EmergencyNetworkScanTrigger = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#triggerEmergencyNetworkScan(_arg_serial, &_arg_request);
      Ok(())
    }
    transactions::r#cancelEmergencyNetworkScan => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_resetScan: bool = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#cancelEmergencyNetworkScan(_arg_serial, _arg_resetScan);
      Ok(())
    }
    transactions::r#exitEmergencyMode => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#exitEmergencyMode(_arg_serial);
      Ok(())
    }
    transactions::r#setNullCipherAndIntegrityEnabled => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_enabled: bool = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setNullCipherAndIntegrityEnabled(_arg_serial, _arg_enabled);
      Ok(())
    }
    transactions::r#isNullCipherAndIntegrityEnabled => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#isNullCipherAndIntegrityEnabled(_arg_serial);
      Ok(())
    }
    transactions::r#isN1ModeEnabled => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#isN1ModeEnabled(_arg_serial);
      Ok(())
    }
    transactions::r#setN1ModeEnabled => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_enable: bool = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setN1ModeEnabled(_arg_serial, _arg_enable);
      Ok(())
    }
    transactions::r#isCellularIdentifierTransparencyEnabled => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#isCellularIdentifierTransparencyEnabled(_arg_serial);
      Ok(())
    }
    transactions::r#setCellularIdentifierTransparencyEnabled => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_enabled: bool = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setCellularIdentifierTransparencyEnabled(_arg_serial, _arg_enabled);
      Ok(())
    }
    transactions::r#setSecurityAlgorithmsUpdatedEnabled => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_enable: bool = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setSecurityAlgorithmsUpdatedEnabled(_arg_serial, _arg_enable);
      Ok(())
    }
    transactions::r#isSecurityAlgorithmsUpdatedEnabled => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#isSecurityAlgorithmsUpdatedEnabled(_arg_serial);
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
 pub use super::r#IRadioNetwork as _7_android_8_hardware_5_radio_7_network_13_IRadioNetwork;
}
