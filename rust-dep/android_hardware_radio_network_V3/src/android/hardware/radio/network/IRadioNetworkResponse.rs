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
  IRadioNetworkResponse["android.hardware.radio.network.IRadioNetworkResponse"] {
    native: BnRadioNetworkResponse(on_transact),
    proxy: BpRadioNetworkResponse {
      cached_version: core::sync::atomic::AtomicI32 = core::sync::atomic::AtomicI32::new(-1)
    },
    async: IRadioNetworkResponseAsync(try_into_local_async),
    stability: binder::binder_impl::Stability::Vintf,
  }
}
pub trait IRadioNetworkResponse: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.network.IRadioNetworkResponse" }
  fn r#acknowledgeRequest<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#getAllowedNetworkTypesBitmapResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_networkTypeBitmap: i32) -> binder::Result<()>;
  fn r#getAvailableBandModesResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_bandModes: &'l2 [crate::mangled::_7_android_8_hardware_5_radio_7_network_13_RadioBandMode]) -> binder::Result<()>;
  fn r#getAvailableNetworksResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_networkInfos: &'l2 [crate::mangled::_7_android_8_hardware_5_radio_7_network_12_OperatorInfo]) -> binder::Result<()>;
  fn r#getBarringInfoResponse<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_cellIdentity: &'l2 crate::mangled::_7_android_8_hardware_5_radio_7_network_12_CellIdentity, _arg_barringInfos: &'l3 [crate::mangled::_7_android_8_hardware_5_radio_7_network_11_BarringInfo]) -> binder::Result<()>;
  fn r#getCdmaRoamingPreferenceResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_7_network_15_CdmaRoamingType) -> binder::Result<()>;
  fn r#getCellInfoListResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_cellInfo: &'l2 [crate::mangled::_7_android_8_hardware_5_radio_7_network_8_CellInfo]) -> binder::Result<()>;
  fn r#getDataRegistrationStateResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_dataRegResponse: &'l2 crate::mangled::_7_android_8_hardware_5_radio_7_network_14_RegStateResult) -> binder::Result<()>;
  #[deprecated = "Deprecated starting from Android U."]
  fn r#getImsRegistrationStateResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isRegistered: bool, _arg_ratFamily: crate::mangled::_7_android_8_hardware_5_radio_21_RadioTechnologyFamily) -> binder::Result<()>;
  fn r#getNetworkSelectionModeResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_manual: bool) -> binder::Result<()>;
  fn r#getOperatorResponse<'a, 'l1, 'l2, 'l3, 'l4, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_longName: &'l2 str, _arg_shortName: &'l3 str, _arg_numeric: &'l4 str) -> binder::Result<()>;
  fn r#getSignalStrengthResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_signalStrength: &'l2 crate::mangled::_7_android_8_hardware_5_radio_7_network_14_SignalStrength) -> binder::Result<()>;
  fn r#getSystemSelectionChannelsResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_specifiers: &'l2 [crate::mangled::_7_android_8_hardware_5_radio_7_network_20_RadioAccessSpecifier]) -> binder::Result<()>;
  fn r#getVoiceRadioTechnologyResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_rat: crate::mangled::_7_android_8_hardware_5_radio_15_RadioTechnology) -> binder::Result<()>;
  fn r#getVoiceRegistrationStateResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_voiceRegResponse: &'l2 crate::mangled::_7_android_8_hardware_5_radio_7_network_14_RegStateResult) -> binder::Result<()>;
  fn r#isNrDualConnectivityEnabledResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isEnabled: bool) -> binder::Result<()>;
  fn r#setAllowedNetworkTypesBitmapResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#setBandModeResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#setBarringPasswordResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#setCdmaRoamingPreferenceResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#setCellInfoListRateResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#setIndicationFilterResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#setLinkCapacityReportingCriteriaResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#setLocationUpdatesResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#setNetworkSelectionModeAutomaticResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#setNetworkSelectionModeManualResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#setNrDualConnectivityStateResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#setSignalStrengthReportingCriteriaResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#setSuppServiceNotificationsResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#setSystemSelectionChannelsResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#startNetworkScanResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#stopNetworkScanResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#supplyNetworkDepersonalizationResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<()>;
  fn r#setUsageSettingResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#getUsageSettingResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_usageSetting: crate::mangled::_7_android_8_hardware_5_radio_7_network_12_UsageSetting) -> binder::Result<()>;
  fn r#setEmergencyModeResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_regState: &'l2 crate::mangled::_7_android_8_hardware_5_radio_7_network_18_EmergencyRegResult) -> binder::Result<()>;
  fn r#triggerEmergencyNetworkScanResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#exitEmergencyModeResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#cancelEmergencyNetworkScanResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#setNullCipherAndIntegrityEnabledResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#isNullCipherAndIntegrityEnabledResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isEnabled: bool) -> binder::Result<()>;
  fn r#isN1ModeEnabledResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isEnabled: bool) -> binder::Result<()>;
  fn r#setN1ModeEnabledResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#isCellularIdentifierTransparencyEnabledResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isEnabled: bool) -> binder::Result<()>;
  fn r#setCellularIdentifierTransparencyEnabledResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#setSecurityAlgorithmsUpdatedEnabledResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#isSecurityAlgorithmsUpdatedEnabledResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isEnabled: bool) -> binder::Result<()>;
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> {
    Ok(VERSION)
  }
  fn try_as_async_server<'a>(&'a self) -> Option<&'a (dyn IRadioNetworkResponseAsyncServer + Send + Sync)> {
    None
  }
}
pub trait IRadioNetworkResponseAsync<P>: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.network.IRadioNetworkResponse" }
  fn r#acknowledgeRequest<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getAllowedNetworkTypesBitmapResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_networkTypeBitmap: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getAvailableBandModesResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_bandModes: &'a [crate::mangled::_7_android_8_hardware_5_radio_7_network_13_RadioBandMode]) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getAvailableNetworksResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_networkInfos: &'a [crate::mangled::_7_android_8_hardware_5_radio_7_network_12_OperatorInfo]) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getBarringInfoResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_cellIdentity: &'a crate::mangled::_7_android_8_hardware_5_radio_7_network_12_CellIdentity, _arg_barringInfos: &'a [crate::mangled::_7_android_8_hardware_5_radio_7_network_11_BarringInfo]) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getCdmaRoamingPreferenceResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_7_network_15_CdmaRoamingType) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getCellInfoListResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_cellInfo: &'a [crate::mangled::_7_android_8_hardware_5_radio_7_network_8_CellInfo]) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getDataRegistrationStateResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_dataRegResponse: &'a crate::mangled::_7_android_8_hardware_5_radio_7_network_14_RegStateResult) -> binder::BoxFuture<'a, binder::Result<()>>;
  #[deprecated = "Deprecated starting from Android U."]
  fn r#getImsRegistrationStateResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isRegistered: bool, _arg_ratFamily: crate::mangled::_7_android_8_hardware_5_radio_21_RadioTechnologyFamily) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getNetworkSelectionModeResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_manual: bool) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getOperatorResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_longName: &'a str, _arg_shortName: &'a str, _arg_numeric: &'a str) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getSignalStrengthResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_signalStrength: &'a crate::mangled::_7_android_8_hardware_5_radio_7_network_14_SignalStrength) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getSystemSelectionChannelsResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_specifiers: &'a [crate::mangled::_7_android_8_hardware_5_radio_7_network_20_RadioAccessSpecifier]) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getVoiceRadioTechnologyResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_rat: crate::mangled::_7_android_8_hardware_5_radio_15_RadioTechnology) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getVoiceRegistrationStateResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_voiceRegResponse: &'a crate::mangled::_7_android_8_hardware_5_radio_7_network_14_RegStateResult) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#isNrDualConnectivityEnabledResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isEnabled: bool) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setAllowedNetworkTypesBitmapResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setBandModeResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setBarringPasswordResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setCdmaRoamingPreferenceResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setCellInfoListRateResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setIndicationFilterResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setLinkCapacityReportingCriteriaResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setLocationUpdatesResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setNetworkSelectionModeAutomaticResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setNetworkSelectionModeManualResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setNrDualConnectivityStateResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setSignalStrengthReportingCriteriaResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setSuppServiceNotificationsResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setSystemSelectionChannelsResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#startNetworkScanResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#stopNetworkScanResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#supplyNetworkDepersonalizationResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setUsageSettingResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getUsageSettingResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_usageSetting: crate::mangled::_7_android_8_hardware_5_radio_7_network_12_UsageSetting) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setEmergencyModeResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_regState: &'a crate::mangled::_7_android_8_hardware_5_radio_7_network_18_EmergencyRegResult) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#triggerEmergencyNetworkScanResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#exitEmergencyModeResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#cancelEmergencyNetworkScanResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setNullCipherAndIntegrityEnabledResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#isNullCipherAndIntegrityEnabledResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isEnabled: bool) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#isN1ModeEnabledResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isEnabled: bool) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setN1ModeEnabledResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#isCellularIdentifierTransparencyEnabledResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isEnabled: bool) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setCellularIdentifierTransparencyEnabledResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setSecurityAlgorithmsUpdatedEnabledResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#isSecurityAlgorithmsUpdatedEnabledResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isEnabled: bool) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::BoxFuture<'a, binder::Result<i32>> {
    Box::pin(async move { Ok(VERSION) })
  }
}
#[::async_trait::async_trait]
pub trait IRadioNetworkResponseAsyncServer: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.network.IRadioNetworkResponse" }
  async fn r#acknowledgeRequest<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#getAllowedNetworkTypesBitmapResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_networkTypeBitmap: i32) -> binder::Result<()>;
  async fn r#getAvailableBandModesResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_bandModes: &'l2 [crate::mangled::_7_android_8_hardware_5_radio_7_network_13_RadioBandMode]) -> binder::Result<()>;
  async fn r#getAvailableNetworksResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_networkInfos: &'l2 [crate::mangled::_7_android_8_hardware_5_radio_7_network_12_OperatorInfo]) -> binder::Result<()>;
  async fn r#getBarringInfoResponse<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_cellIdentity: &'l2 crate::mangled::_7_android_8_hardware_5_radio_7_network_12_CellIdentity, _arg_barringInfos: &'l3 [crate::mangled::_7_android_8_hardware_5_radio_7_network_11_BarringInfo]) -> binder::Result<()>;
  async fn r#getCdmaRoamingPreferenceResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_7_network_15_CdmaRoamingType) -> binder::Result<()>;
  async fn r#getCellInfoListResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_cellInfo: &'l2 [crate::mangled::_7_android_8_hardware_5_radio_7_network_8_CellInfo]) -> binder::Result<()>;
  async fn r#getDataRegistrationStateResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_dataRegResponse: &'l2 crate::mangled::_7_android_8_hardware_5_radio_7_network_14_RegStateResult) -> binder::Result<()>;
  #[deprecated = "Deprecated starting from Android U."]
  async fn r#getImsRegistrationStateResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isRegistered: bool, _arg_ratFamily: crate::mangled::_7_android_8_hardware_5_radio_21_RadioTechnologyFamily) -> binder::Result<()>;
  async fn r#getNetworkSelectionModeResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_manual: bool) -> binder::Result<()>;
  async fn r#getOperatorResponse<'a, 'l1, 'l2, 'l3, 'l4, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_longName: &'l2 str, _arg_shortName: &'l3 str, _arg_numeric: &'l4 str) -> binder::Result<()>;
  async fn r#getSignalStrengthResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_signalStrength: &'l2 crate::mangled::_7_android_8_hardware_5_radio_7_network_14_SignalStrength) -> binder::Result<()>;
  async fn r#getSystemSelectionChannelsResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_specifiers: &'l2 [crate::mangled::_7_android_8_hardware_5_radio_7_network_20_RadioAccessSpecifier]) -> binder::Result<()>;
  async fn r#getVoiceRadioTechnologyResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_rat: crate::mangled::_7_android_8_hardware_5_radio_15_RadioTechnology) -> binder::Result<()>;
  async fn r#getVoiceRegistrationStateResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_voiceRegResponse: &'l2 crate::mangled::_7_android_8_hardware_5_radio_7_network_14_RegStateResult) -> binder::Result<()>;
  async fn r#isNrDualConnectivityEnabledResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isEnabled: bool) -> binder::Result<()>;
  async fn r#setAllowedNetworkTypesBitmapResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#setBandModeResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#setBarringPasswordResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#setCdmaRoamingPreferenceResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#setCellInfoListRateResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#setIndicationFilterResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#setLinkCapacityReportingCriteriaResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#setLocationUpdatesResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#setNetworkSelectionModeAutomaticResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#setNetworkSelectionModeManualResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#setNrDualConnectivityStateResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#setSignalStrengthReportingCriteriaResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#setSuppServiceNotificationsResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#setSystemSelectionChannelsResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#startNetworkScanResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#stopNetworkScanResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#supplyNetworkDepersonalizationResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<()>;
  async fn r#setUsageSettingResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#getUsageSettingResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_usageSetting: crate::mangled::_7_android_8_hardware_5_radio_7_network_12_UsageSetting) -> binder::Result<()>;
  async fn r#setEmergencyModeResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_regState: &'l2 crate::mangled::_7_android_8_hardware_5_radio_7_network_18_EmergencyRegResult) -> binder::Result<()>;
  async fn r#triggerEmergencyNetworkScanResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#exitEmergencyModeResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#cancelEmergencyNetworkScanResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#setNullCipherAndIntegrityEnabledResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#isNullCipherAndIntegrityEnabledResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isEnabled: bool) -> binder::Result<()>;
  async fn r#isN1ModeEnabledResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isEnabled: bool) -> binder::Result<()>;
  async fn r#setN1ModeEnabledResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#isCellularIdentifierTransparencyEnabledResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isEnabled: bool) -> binder::Result<()>;
  async fn r#setCellularIdentifierTransparencyEnabledResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#setSecurityAlgorithmsUpdatedEnabledResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#isSecurityAlgorithmsUpdatedEnabledResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isEnabled: bool) -> binder::Result<()>;
}
impl BnRadioNetworkResponse {
  /// Create a new async binder service.
  pub fn new_async_binder<T, R>(inner: T, rt: R, features: binder::BinderFeatures) -> binder::Strong<dyn IRadioNetworkResponse>
  where
    T: IRadioNetworkResponseAsyncServer + binder::Interface + Send + Sync + 'static,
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
    impl<T, R> IRadioNetworkResponse for Wrapper<T, R>
    where
      T: IRadioNetworkResponseAsyncServer + Send + Sync + 'static,
      R: binder::binder_impl::BinderAsyncRuntime + Send + Sync + 'static,
    {
      fn r#acknowledgeRequest<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#acknowledgeRequest(_arg_serial))
      }
      fn r#getAllowedNetworkTypesBitmapResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_networkTypeBitmap: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getAllowedNetworkTypesBitmapResponse(_arg_info, _arg_networkTypeBitmap))
      }
      fn r#getAvailableBandModesResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_bandModes: &'l2 [crate::mangled::_7_android_8_hardware_5_radio_7_network_13_RadioBandMode]) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getAvailableBandModesResponse(_arg_info, _arg_bandModes))
      }
      fn r#getAvailableNetworksResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_networkInfos: &'l2 [crate::mangled::_7_android_8_hardware_5_radio_7_network_12_OperatorInfo]) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getAvailableNetworksResponse(_arg_info, _arg_networkInfos))
      }
      fn r#getBarringInfoResponse<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_cellIdentity: &'l2 crate::mangled::_7_android_8_hardware_5_radio_7_network_12_CellIdentity, _arg_barringInfos: &'l3 [crate::mangled::_7_android_8_hardware_5_radio_7_network_11_BarringInfo]) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getBarringInfoResponse(_arg_info, _arg_cellIdentity, _arg_barringInfos))
      }
      fn r#getCdmaRoamingPreferenceResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_7_network_15_CdmaRoamingType) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getCdmaRoamingPreferenceResponse(_arg_info, _arg_type))
      }
      fn r#getCellInfoListResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_cellInfo: &'l2 [crate::mangled::_7_android_8_hardware_5_radio_7_network_8_CellInfo]) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getCellInfoListResponse(_arg_info, _arg_cellInfo))
      }
      fn r#getDataRegistrationStateResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_dataRegResponse: &'l2 crate::mangled::_7_android_8_hardware_5_radio_7_network_14_RegStateResult) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getDataRegistrationStateResponse(_arg_info, _arg_dataRegResponse))
      }
      fn r#getImsRegistrationStateResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isRegistered: bool, _arg_ratFamily: crate::mangled::_7_android_8_hardware_5_radio_21_RadioTechnologyFamily) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getImsRegistrationStateResponse(_arg_info, _arg_isRegistered, _arg_ratFamily))
      }
      fn r#getNetworkSelectionModeResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_manual: bool) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getNetworkSelectionModeResponse(_arg_info, _arg_manual))
      }
      fn r#getOperatorResponse<'a, 'l1, 'l2, 'l3, 'l4, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_longName: &'l2 str, _arg_shortName: &'l3 str, _arg_numeric: &'l4 str) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getOperatorResponse(_arg_info, _arg_longName, _arg_shortName, _arg_numeric))
      }
      fn r#getSignalStrengthResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_signalStrength: &'l2 crate::mangled::_7_android_8_hardware_5_radio_7_network_14_SignalStrength) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getSignalStrengthResponse(_arg_info, _arg_signalStrength))
      }
      fn r#getSystemSelectionChannelsResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_specifiers: &'l2 [crate::mangled::_7_android_8_hardware_5_radio_7_network_20_RadioAccessSpecifier]) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getSystemSelectionChannelsResponse(_arg_info, _arg_specifiers))
      }
      fn r#getVoiceRadioTechnologyResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_rat: crate::mangled::_7_android_8_hardware_5_radio_15_RadioTechnology) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getVoiceRadioTechnologyResponse(_arg_info, _arg_rat))
      }
      fn r#getVoiceRegistrationStateResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_voiceRegResponse: &'l2 crate::mangled::_7_android_8_hardware_5_radio_7_network_14_RegStateResult) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getVoiceRegistrationStateResponse(_arg_info, _arg_voiceRegResponse))
      }
      fn r#isNrDualConnectivityEnabledResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isEnabled: bool) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#isNrDualConnectivityEnabledResponse(_arg_info, _arg_isEnabled))
      }
      fn r#setAllowedNetworkTypesBitmapResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setAllowedNetworkTypesBitmapResponse(_arg_info))
      }
      fn r#setBandModeResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setBandModeResponse(_arg_info))
      }
      fn r#setBarringPasswordResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setBarringPasswordResponse(_arg_info))
      }
      fn r#setCdmaRoamingPreferenceResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setCdmaRoamingPreferenceResponse(_arg_info))
      }
      fn r#setCellInfoListRateResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setCellInfoListRateResponse(_arg_info))
      }
      fn r#setIndicationFilterResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setIndicationFilterResponse(_arg_info))
      }
      fn r#setLinkCapacityReportingCriteriaResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setLinkCapacityReportingCriteriaResponse(_arg_info))
      }
      fn r#setLocationUpdatesResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setLocationUpdatesResponse(_arg_info))
      }
      fn r#setNetworkSelectionModeAutomaticResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setNetworkSelectionModeAutomaticResponse(_arg_info))
      }
      fn r#setNetworkSelectionModeManualResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setNetworkSelectionModeManualResponse(_arg_info))
      }
      fn r#setNrDualConnectivityStateResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setNrDualConnectivityStateResponse(_arg_info))
      }
      fn r#setSignalStrengthReportingCriteriaResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setSignalStrengthReportingCriteriaResponse(_arg_info))
      }
      fn r#setSuppServiceNotificationsResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setSuppServiceNotificationsResponse(_arg_info))
      }
      fn r#setSystemSelectionChannelsResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setSystemSelectionChannelsResponse(_arg_info))
      }
      fn r#startNetworkScanResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#startNetworkScanResponse(_arg_info))
      }
      fn r#stopNetworkScanResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#stopNetworkScanResponse(_arg_info))
      }
      fn r#supplyNetworkDepersonalizationResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#supplyNetworkDepersonalizationResponse(_arg_info, _arg_remainingRetries))
      }
      fn r#setUsageSettingResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setUsageSettingResponse(_arg_info))
      }
      fn r#getUsageSettingResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_usageSetting: crate::mangled::_7_android_8_hardware_5_radio_7_network_12_UsageSetting) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getUsageSettingResponse(_arg_info, _arg_usageSetting))
      }
      fn r#setEmergencyModeResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_regState: &'l2 crate::mangled::_7_android_8_hardware_5_radio_7_network_18_EmergencyRegResult) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setEmergencyModeResponse(_arg_info, _arg_regState))
      }
      fn r#triggerEmergencyNetworkScanResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#triggerEmergencyNetworkScanResponse(_arg_info))
      }
      fn r#exitEmergencyModeResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#exitEmergencyModeResponse(_arg_info))
      }
      fn r#cancelEmergencyNetworkScanResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#cancelEmergencyNetworkScanResponse(_arg_info))
      }
      fn r#setNullCipherAndIntegrityEnabledResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setNullCipherAndIntegrityEnabledResponse(_arg_info))
      }
      fn r#isNullCipherAndIntegrityEnabledResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isEnabled: bool) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#isNullCipherAndIntegrityEnabledResponse(_arg_info, _arg_isEnabled))
      }
      fn r#isN1ModeEnabledResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isEnabled: bool) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#isN1ModeEnabledResponse(_arg_info, _arg_isEnabled))
      }
      fn r#setN1ModeEnabledResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setN1ModeEnabledResponse(_arg_info))
      }
      fn r#isCellularIdentifierTransparencyEnabledResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isEnabled: bool) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#isCellularIdentifierTransparencyEnabledResponse(_arg_info, _arg_isEnabled))
      }
      fn r#setCellularIdentifierTransparencyEnabledResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setCellularIdentifierTransparencyEnabledResponse(_arg_info))
      }
      fn r#setSecurityAlgorithmsUpdatedEnabledResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setSecurityAlgorithmsUpdatedEnabledResponse(_arg_info))
      }
      fn r#isSecurityAlgorithmsUpdatedEnabledResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isEnabled: bool) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#isSecurityAlgorithmsUpdatedEnabledResponse(_arg_info, _arg_isEnabled))
      }
      fn try_as_async_server(&self) -> Option<&(dyn IRadioNetworkResponseAsyncServer + Send + Sync)> {
        Some(&self._inner)
      }
    }
    let wrapped = Wrapper { _inner: inner, _rt: rt };
    Self::new_binder(wrapped, features)
  }
  pub fn try_into_local_async<P: binder::BinderAsyncPool + 'static>(_native: binder::binder_impl::Binder<Self>) -> Option<binder::Strong<dyn IRadioNetworkResponseAsync<P>>> {
    struct Wrapper {
      _native: binder::binder_impl::Binder<BnRadioNetworkResponse>
    }
    impl binder::Interface for Wrapper {}
    impl<P: binder::BinderAsyncPool> IRadioNetworkResponseAsync<P> for Wrapper {
      fn r#acknowledgeRequest<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#acknowledgeRequest(_arg_serial))
      }
      fn r#getAllowedNetworkTypesBitmapResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_networkTypeBitmap: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getAllowedNetworkTypesBitmapResponse(_arg_info, _arg_networkTypeBitmap))
      }
      fn r#getAvailableBandModesResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_bandModes: &'a [crate::mangled::_7_android_8_hardware_5_radio_7_network_13_RadioBandMode]) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getAvailableBandModesResponse(_arg_info, _arg_bandModes))
      }
      fn r#getAvailableNetworksResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_networkInfos: &'a [crate::mangled::_7_android_8_hardware_5_radio_7_network_12_OperatorInfo]) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getAvailableNetworksResponse(_arg_info, _arg_networkInfos))
      }
      fn r#getBarringInfoResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_cellIdentity: &'a crate::mangled::_7_android_8_hardware_5_radio_7_network_12_CellIdentity, _arg_barringInfos: &'a [crate::mangled::_7_android_8_hardware_5_radio_7_network_11_BarringInfo]) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getBarringInfoResponse(_arg_info, _arg_cellIdentity, _arg_barringInfos))
      }
      fn r#getCdmaRoamingPreferenceResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_7_network_15_CdmaRoamingType) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getCdmaRoamingPreferenceResponse(_arg_info, _arg_type))
      }
      fn r#getCellInfoListResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_cellInfo: &'a [crate::mangled::_7_android_8_hardware_5_radio_7_network_8_CellInfo]) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getCellInfoListResponse(_arg_info, _arg_cellInfo))
      }
      fn r#getDataRegistrationStateResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_dataRegResponse: &'a crate::mangled::_7_android_8_hardware_5_radio_7_network_14_RegStateResult) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getDataRegistrationStateResponse(_arg_info, _arg_dataRegResponse))
      }
      fn r#getImsRegistrationStateResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isRegistered: bool, _arg_ratFamily: crate::mangled::_7_android_8_hardware_5_radio_21_RadioTechnologyFamily) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getImsRegistrationStateResponse(_arg_info, _arg_isRegistered, _arg_ratFamily))
      }
      fn r#getNetworkSelectionModeResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_manual: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getNetworkSelectionModeResponse(_arg_info, _arg_manual))
      }
      fn r#getOperatorResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_longName: &'a str, _arg_shortName: &'a str, _arg_numeric: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getOperatorResponse(_arg_info, _arg_longName, _arg_shortName, _arg_numeric))
      }
      fn r#getSignalStrengthResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_signalStrength: &'a crate::mangled::_7_android_8_hardware_5_radio_7_network_14_SignalStrength) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getSignalStrengthResponse(_arg_info, _arg_signalStrength))
      }
      fn r#getSystemSelectionChannelsResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_specifiers: &'a [crate::mangled::_7_android_8_hardware_5_radio_7_network_20_RadioAccessSpecifier]) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getSystemSelectionChannelsResponse(_arg_info, _arg_specifiers))
      }
      fn r#getVoiceRadioTechnologyResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_rat: crate::mangled::_7_android_8_hardware_5_radio_15_RadioTechnology) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getVoiceRadioTechnologyResponse(_arg_info, _arg_rat))
      }
      fn r#getVoiceRegistrationStateResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_voiceRegResponse: &'a crate::mangled::_7_android_8_hardware_5_radio_7_network_14_RegStateResult) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getVoiceRegistrationStateResponse(_arg_info, _arg_voiceRegResponse))
      }
      fn r#isNrDualConnectivityEnabledResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isEnabled: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#isNrDualConnectivityEnabledResponse(_arg_info, _arg_isEnabled))
      }
      fn r#setAllowedNetworkTypesBitmapResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setAllowedNetworkTypesBitmapResponse(_arg_info))
      }
      fn r#setBandModeResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setBandModeResponse(_arg_info))
      }
      fn r#setBarringPasswordResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setBarringPasswordResponse(_arg_info))
      }
      fn r#setCdmaRoamingPreferenceResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setCdmaRoamingPreferenceResponse(_arg_info))
      }
      fn r#setCellInfoListRateResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setCellInfoListRateResponse(_arg_info))
      }
      fn r#setIndicationFilterResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setIndicationFilterResponse(_arg_info))
      }
      fn r#setLinkCapacityReportingCriteriaResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setLinkCapacityReportingCriteriaResponse(_arg_info))
      }
      fn r#setLocationUpdatesResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setLocationUpdatesResponse(_arg_info))
      }
      fn r#setNetworkSelectionModeAutomaticResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setNetworkSelectionModeAutomaticResponse(_arg_info))
      }
      fn r#setNetworkSelectionModeManualResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setNetworkSelectionModeManualResponse(_arg_info))
      }
      fn r#setNrDualConnectivityStateResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setNrDualConnectivityStateResponse(_arg_info))
      }
      fn r#setSignalStrengthReportingCriteriaResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setSignalStrengthReportingCriteriaResponse(_arg_info))
      }
      fn r#setSuppServiceNotificationsResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setSuppServiceNotificationsResponse(_arg_info))
      }
      fn r#setSystemSelectionChannelsResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setSystemSelectionChannelsResponse(_arg_info))
      }
      fn r#startNetworkScanResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#startNetworkScanResponse(_arg_info))
      }
      fn r#stopNetworkScanResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#stopNetworkScanResponse(_arg_info))
      }
      fn r#supplyNetworkDepersonalizationResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#supplyNetworkDepersonalizationResponse(_arg_info, _arg_remainingRetries))
      }
      fn r#setUsageSettingResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setUsageSettingResponse(_arg_info))
      }
      fn r#getUsageSettingResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_usageSetting: crate::mangled::_7_android_8_hardware_5_radio_7_network_12_UsageSetting) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getUsageSettingResponse(_arg_info, _arg_usageSetting))
      }
      fn r#setEmergencyModeResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_regState: &'a crate::mangled::_7_android_8_hardware_5_radio_7_network_18_EmergencyRegResult) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setEmergencyModeResponse(_arg_info, _arg_regState))
      }
      fn r#triggerEmergencyNetworkScanResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#triggerEmergencyNetworkScanResponse(_arg_info))
      }
      fn r#exitEmergencyModeResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#exitEmergencyModeResponse(_arg_info))
      }
      fn r#cancelEmergencyNetworkScanResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#cancelEmergencyNetworkScanResponse(_arg_info))
      }
      fn r#setNullCipherAndIntegrityEnabledResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setNullCipherAndIntegrityEnabledResponse(_arg_info))
      }
      fn r#isNullCipherAndIntegrityEnabledResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isEnabled: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#isNullCipherAndIntegrityEnabledResponse(_arg_info, _arg_isEnabled))
      }
      fn r#isN1ModeEnabledResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isEnabled: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#isN1ModeEnabledResponse(_arg_info, _arg_isEnabled))
      }
      fn r#setN1ModeEnabledResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setN1ModeEnabledResponse(_arg_info))
      }
      fn r#isCellularIdentifierTransparencyEnabledResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isEnabled: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#isCellularIdentifierTransparencyEnabledResponse(_arg_info, _arg_isEnabled))
      }
      fn r#setCellularIdentifierTransparencyEnabledResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setCellularIdentifierTransparencyEnabledResponse(_arg_info))
      }
      fn r#setSecurityAlgorithmsUpdatedEnabledResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setSecurityAlgorithmsUpdatedEnabledResponse(_arg_info))
      }
      fn r#isSecurityAlgorithmsUpdatedEnabledResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isEnabled: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#isSecurityAlgorithmsUpdatedEnabledResponse(_arg_info, _arg_isEnabled))
      }
    }
    if _native.try_as_async_server().is_some() {
      Some(binder::Strong::new(Box::new(Wrapper { _native }) as Box<dyn IRadioNetworkResponseAsync<P>>))
    } else {
      None
    }
  }
}
pub mod transactions {
  pub const r#acknowledgeRequest: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 0;
  pub const r#getAllowedNetworkTypesBitmapResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 1;
  pub const r#getAvailableBandModesResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 2;
  pub const r#getAvailableNetworksResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 3;
  pub const r#getBarringInfoResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 4;
  pub const r#getCdmaRoamingPreferenceResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 5;
  pub const r#getCellInfoListResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 6;
  pub const r#getDataRegistrationStateResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 7;
  pub const r#getImsRegistrationStateResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 8;
  pub const r#getNetworkSelectionModeResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 9;
  pub const r#getOperatorResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 10;
  pub const r#getSignalStrengthResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 11;
  pub const r#getSystemSelectionChannelsResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 12;
  pub const r#getVoiceRadioTechnologyResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 13;
  pub const r#getVoiceRegistrationStateResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 14;
  pub const r#isNrDualConnectivityEnabledResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 15;
  pub const r#setAllowedNetworkTypesBitmapResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 16;
  pub const r#setBandModeResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 17;
  pub const r#setBarringPasswordResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 18;
  pub const r#setCdmaRoamingPreferenceResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 19;
  pub const r#setCellInfoListRateResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 20;
  pub const r#setIndicationFilterResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 21;
  pub const r#setLinkCapacityReportingCriteriaResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 22;
  pub const r#setLocationUpdatesResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 23;
  pub const r#setNetworkSelectionModeAutomaticResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 24;
  pub const r#setNetworkSelectionModeManualResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 25;
  pub const r#setNrDualConnectivityStateResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 26;
  pub const r#setSignalStrengthReportingCriteriaResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 27;
  pub const r#setSuppServiceNotificationsResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 28;
  pub const r#setSystemSelectionChannelsResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 29;
  pub const r#startNetworkScanResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 30;
  pub const r#stopNetworkScanResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 31;
  pub const r#supplyNetworkDepersonalizationResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 32;
  pub const r#setUsageSettingResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 33;
  pub const r#getUsageSettingResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 34;
  pub const r#setEmergencyModeResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 35;
  pub const r#triggerEmergencyNetworkScanResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 36;
  pub const r#exitEmergencyModeResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 37;
  pub const r#cancelEmergencyNetworkScanResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 38;
  pub const r#setNullCipherAndIntegrityEnabledResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 39;
  pub const r#isNullCipherAndIntegrityEnabledResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 40;
  pub const r#isN1ModeEnabledResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 41;
  pub const r#setN1ModeEnabledResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 42;
  pub const r#isCellularIdentifierTransparencyEnabledResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 43;
  pub const r#setCellularIdentifierTransparencyEnabledResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 44;
  pub const r#setSecurityAlgorithmsUpdatedEnabledResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 45;
  pub const r#isSecurityAlgorithmsUpdatedEnabledResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 46;
  pub const r#getInterfaceVersion: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 16777214;
}
pub const VERSION: i32 = 3;
impl BpRadioNetworkResponse {
  fn build_parcel_acknowledgeRequest(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_acknowledgeRequest(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getAllowedNetworkTypesBitmapResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_networkTypeBitmap: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(&_arg_networkTypeBitmap)?;
    Ok(aidl_data)
  }
  fn read_response_getAllowedNetworkTypesBitmapResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_networkTypeBitmap: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getAvailableBandModesResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_bandModes: &[crate::mangled::_7_android_8_hardware_5_radio_7_network_13_RadioBandMode]) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(_arg_bandModes)?;
    Ok(aidl_data)
  }
  fn read_response_getAvailableBandModesResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_bandModes: &[crate::mangled::_7_android_8_hardware_5_radio_7_network_13_RadioBandMode], _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getAvailableNetworksResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_networkInfos: &[crate::mangled::_7_android_8_hardware_5_radio_7_network_12_OperatorInfo]) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(_arg_networkInfos)?;
    Ok(aidl_data)
  }
  fn read_response_getAvailableNetworksResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_networkInfos: &[crate::mangled::_7_android_8_hardware_5_radio_7_network_12_OperatorInfo], _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getBarringInfoResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_cellIdentity: &crate::mangled::_7_android_8_hardware_5_radio_7_network_12_CellIdentity, _arg_barringInfos: &[crate::mangled::_7_android_8_hardware_5_radio_7_network_11_BarringInfo]) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(_arg_cellIdentity)?;
    aidl_data.write(_arg_barringInfos)?;
    Ok(aidl_data)
  }
  fn read_response_getBarringInfoResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_cellIdentity: &crate::mangled::_7_android_8_hardware_5_radio_7_network_12_CellIdentity, _arg_barringInfos: &[crate::mangled::_7_android_8_hardware_5_radio_7_network_11_BarringInfo], _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getCdmaRoamingPreferenceResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_7_network_15_CdmaRoamingType) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(&_arg_type)?;
    Ok(aidl_data)
  }
  fn read_response_getCdmaRoamingPreferenceResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_7_network_15_CdmaRoamingType, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getCellInfoListResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_cellInfo: &[crate::mangled::_7_android_8_hardware_5_radio_7_network_8_CellInfo]) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(_arg_cellInfo)?;
    Ok(aidl_data)
  }
  fn read_response_getCellInfoListResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_cellInfo: &[crate::mangled::_7_android_8_hardware_5_radio_7_network_8_CellInfo], _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getDataRegistrationStateResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_dataRegResponse: &crate::mangled::_7_android_8_hardware_5_radio_7_network_14_RegStateResult) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(_arg_dataRegResponse)?;
    Ok(aidl_data)
  }
  fn read_response_getDataRegistrationStateResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_dataRegResponse: &crate::mangled::_7_android_8_hardware_5_radio_7_network_14_RegStateResult, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getImsRegistrationStateResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isRegistered: bool, _arg_ratFamily: crate::mangled::_7_android_8_hardware_5_radio_21_RadioTechnologyFamily) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(&_arg_isRegistered)?;
    aidl_data.write(&_arg_ratFamily)?;
    Ok(aidl_data)
  }
  fn read_response_getImsRegistrationStateResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isRegistered: bool, _arg_ratFamily: crate::mangled::_7_android_8_hardware_5_radio_21_RadioTechnologyFamily, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getNetworkSelectionModeResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_manual: bool) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(&_arg_manual)?;
    Ok(aidl_data)
  }
  fn read_response_getNetworkSelectionModeResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_manual: bool, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getOperatorResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_longName: &str, _arg_shortName: &str, _arg_numeric: &str) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(_arg_longName)?;
    aidl_data.write(_arg_shortName)?;
    aidl_data.write(_arg_numeric)?;
    Ok(aidl_data)
  }
  fn read_response_getOperatorResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_longName: &str, _arg_shortName: &str, _arg_numeric: &str, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getSignalStrengthResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_signalStrength: &crate::mangled::_7_android_8_hardware_5_radio_7_network_14_SignalStrength) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(_arg_signalStrength)?;
    Ok(aidl_data)
  }
  fn read_response_getSignalStrengthResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_signalStrength: &crate::mangled::_7_android_8_hardware_5_radio_7_network_14_SignalStrength, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getSystemSelectionChannelsResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_specifiers: &[crate::mangled::_7_android_8_hardware_5_radio_7_network_20_RadioAccessSpecifier]) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(_arg_specifiers)?;
    Ok(aidl_data)
  }
  fn read_response_getSystemSelectionChannelsResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_specifiers: &[crate::mangled::_7_android_8_hardware_5_radio_7_network_20_RadioAccessSpecifier], _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getVoiceRadioTechnologyResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_rat: crate::mangled::_7_android_8_hardware_5_radio_15_RadioTechnology) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(&_arg_rat)?;
    Ok(aidl_data)
  }
  fn read_response_getVoiceRadioTechnologyResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_rat: crate::mangled::_7_android_8_hardware_5_radio_15_RadioTechnology, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getVoiceRegistrationStateResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_voiceRegResponse: &crate::mangled::_7_android_8_hardware_5_radio_7_network_14_RegStateResult) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(_arg_voiceRegResponse)?;
    Ok(aidl_data)
  }
  fn read_response_getVoiceRegistrationStateResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_voiceRegResponse: &crate::mangled::_7_android_8_hardware_5_radio_7_network_14_RegStateResult, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_isNrDualConnectivityEnabledResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isEnabled: bool) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(&_arg_isEnabled)?;
    Ok(aidl_data)
  }
  fn read_response_isNrDualConnectivityEnabledResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isEnabled: bool, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setAllowedNetworkTypesBitmapResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_setAllowedNetworkTypesBitmapResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setBandModeResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_setBandModeResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setBarringPasswordResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_setBarringPasswordResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setCdmaRoamingPreferenceResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_setCdmaRoamingPreferenceResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setCellInfoListRateResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_setCellInfoListRateResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setIndicationFilterResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_setIndicationFilterResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setLinkCapacityReportingCriteriaResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_setLinkCapacityReportingCriteriaResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setLocationUpdatesResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_setLocationUpdatesResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setNetworkSelectionModeAutomaticResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_setNetworkSelectionModeAutomaticResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setNetworkSelectionModeManualResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_setNetworkSelectionModeManualResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setNrDualConnectivityStateResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_setNrDualConnectivityStateResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setSignalStrengthReportingCriteriaResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_setSignalStrengthReportingCriteriaResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setSuppServiceNotificationsResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_setSuppServiceNotificationsResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setSystemSelectionChannelsResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_setSystemSelectionChannelsResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_startNetworkScanResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_startNetworkScanResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_stopNetworkScanResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_stopNetworkScanResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_supplyNetworkDepersonalizationResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(&_arg_remainingRetries)?;
    Ok(aidl_data)
  }
  fn read_response_supplyNetworkDepersonalizationResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setUsageSettingResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_setUsageSettingResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getUsageSettingResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_usageSetting: crate::mangled::_7_android_8_hardware_5_radio_7_network_12_UsageSetting) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(&_arg_usageSetting)?;
    Ok(aidl_data)
  }
  fn read_response_getUsageSettingResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_usageSetting: crate::mangled::_7_android_8_hardware_5_radio_7_network_12_UsageSetting, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setEmergencyModeResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_regState: &crate::mangled::_7_android_8_hardware_5_radio_7_network_18_EmergencyRegResult) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(_arg_regState)?;
    Ok(aidl_data)
  }
  fn read_response_setEmergencyModeResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_regState: &crate::mangled::_7_android_8_hardware_5_radio_7_network_18_EmergencyRegResult, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_triggerEmergencyNetworkScanResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_triggerEmergencyNetworkScanResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_exitEmergencyModeResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_exitEmergencyModeResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_cancelEmergencyNetworkScanResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_cancelEmergencyNetworkScanResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setNullCipherAndIntegrityEnabledResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_setNullCipherAndIntegrityEnabledResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_isNullCipherAndIntegrityEnabledResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isEnabled: bool) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(&_arg_isEnabled)?;
    Ok(aidl_data)
  }
  fn read_response_isNullCipherAndIntegrityEnabledResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isEnabled: bool, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_isN1ModeEnabledResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isEnabled: bool) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(&_arg_isEnabled)?;
    Ok(aidl_data)
  }
  fn read_response_isN1ModeEnabledResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isEnabled: bool, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setN1ModeEnabledResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_setN1ModeEnabledResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_isCellularIdentifierTransparencyEnabledResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isEnabled: bool) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(&_arg_isEnabled)?;
    Ok(aidl_data)
  }
  fn read_response_isCellularIdentifierTransparencyEnabledResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isEnabled: bool, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setCellularIdentifierTransparencyEnabledResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_setCellularIdentifierTransparencyEnabledResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setSecurityAlgorithmsUpdatedEnabledResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_setSecurityAlgorithmsUpdatedEnabledResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_isSecurityAlgorithmsUpdatedEnabledResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isEnabled: bool) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(&_arg_isEnabled)?;
    Ok(aidl_data)
  }
  fn read_response_isSecurityAlgorithmsUpdatedEnabledResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isEnabled: bool, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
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
impl IRadioNetworkResponse for BpRadioNetworkResponse {
  fn r#acknowledgeRequest<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_acknowledgeRequest(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#acknowledgeRequest, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_acknowledgeRequest(_arg_serial, _aidl_reply)
  }
  fn r#getAllowedNetworkTypesBitmapResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_networkTypeBitmap: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getAllowedNetworkTypesBitmapResponse(_arg_info, _arg_networkTypeBitmap)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getAllowedNetworkTypesBitmapResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getAllowedNetworkTypesBitmapResponse(_arg_info, _arg_networkTypeBitmap, _aidl_reply)
  }
  fn r#getAvailableBandModesResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_bandModes: &'l2 [crate::mangled::_7_android_8_hardware_5_radio_7_network_13_RadioBandMode]) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getAvailableBandModesResponse(_arg_info, _arg_bandModes)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getAvailableBandModesResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getAvailableBandModesResponse(_arg_info, _arg_bandModes, _aidl_reply)
  }
  fn r#getAvailableNetworksResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_networkInfos: &'l2 [crate::mangled::_7_android_8_hardware_5_radio_7_network_12_OperatorInfo]) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getAvailableNetworksResponse(_arg_info, _arg_networkInfos)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getAvailableNetworksResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getAvailableNetworksResponse(_arg_info, _arg_networkInfos, _aidl_reply)
  }
  fn r#getBarringInfoResponse<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_cellIdentity: &'l2 crate::mangled::_7_android_8_hardware_5_radio_7_network_12_CellIdentity, _arg_barringInfos: &'l3 [crate::mangled::_7_android_8_hardware_5_radio_7_network_11_BarringInfo]) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getBarringInfoResponse(_arg_info, _arg_cellIdentity, _arg_barringInfos)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getBarringInfoResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getBarringInfoResponse(_arg_info, _arg_cellIdentity, _arg_barringInfos, _aidl_reply)
  }
  fn r#getCdmaRoamingPreferenceResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_7_network_15_CdmaRoamingType) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getCdmaRoamingPreferenceResponse(_arg_info, _arg_type)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getCdmaRoamingPreferenceResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getCdmaRoamingPreferenceResponse(_arg_info, _arg_type, _aidl_reply)
  }
  fn r#getCellInfoListResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_cellInfo: &'l2 [crate::mangled::_7_android_8_hardware_5_radio_7_network_8_CellInfo]) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getCellInfoListResponse(_arg_info, _arg_cellInfo)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getCellInfoListResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getCellInfoListResponse(_arg_info, _arg_cellInfo, _aidl_reply)
  }
  fn r#getDataRegistrationStateResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_dataRegResponse: &'l2 crate::mangled::_7_android_8_hardware_5_radio_7_network_14_RegStateResult) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getDataRegistrationStateResponse(_arg_info, _arg_dataRegResponse)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getDataRegistrationStateResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getDataRegistrationStateResponse(_arg_info, _arg_dataRegResponse, _aidl_reply)
  }
  fn r#getImsRegistrationStateResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isRegistered: bool, _arg_ratFamily: crate::mangled::_7_android_8_hardware_5_radio_21_RadioTechnologyFamily) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getImsRegistrationStateResponse(_arg_info, _arg_isRegistered, _arg_ratFamily)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getImsRegistrationStateResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getImsRegistrationStateResponse(_arg_info, _arg_isRegistered, _arg_ratFamily, _aidl_reply)
  }
  fn r#getNetworkSelectionModeResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_manual: bool) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getNetworkSelectionModeResponse(_arg_info, _arg_manual)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getNetworkSelectionModeResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getNetworkSelectionModeResponse(_arg_info, _arg_manual, _aidl_reply)
  }
  fn r#getOperatorResponse<'a, 'l1, 'l2, 'l3, 'l4, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_longName: &'l2 str, _arg_shortName: &'l3 str, _arg_numeric: &'l4 str) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getOperatorResponse(_arg_info, _arg_longName, _arg_shortName, _arg_numeric)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getOperatorResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getOperatorResponse(_arg_info, _arg_longName, _arg_shortName, _arg_numeric, _aidl_reply)
  }
  fn r#getSignalStrengthResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_signalStrength: &'l2 crate::mangled::_7_android_8_hardware_5_radio_7_network_14_SignalStrength) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getSignalStrengthResponse(_arg_info, _arg_signalStrength)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getSignalStrengthResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getSignalStrengthResponse(_arg_info, _arg_signalStrength, _aidl_reply)
  }
  fn r#getSystemSelectionChannelsResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_specifiers: &'l2 [crate::mangled::_7_android_8_hardware_5_radio_7_network_20_RadioAccessSpecifier]) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getSystemSelectionChannelsResponse(_arg_info, _arg_specifiers)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getSystemSelectionChannelsResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getSystemSelectionChannelsResponse(_arg_info, _arg_specifiers, _aidl_reply)
  }
  fn r#getVoiceRadioTechnologyResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_rat: crate::mangled::_7_android_8_hardware_5_radio_15_RadioTechnology) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getVoiceRadioTechnologyResponse(_arg_info, _arg_rat)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getVoiceRadioTechnologyResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getVoiceRadioTechnologyResponse(_arg_info, _arg_rat, _aidl_reply)
  }
  fn r#getVoiceRegistrationStateResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_voiceRegResponse: &'l2 crate::mangled::_7_android_8_hardware_5_radio_7_network_14_RegStateResult) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getVoiceRegistrationStateResponse(_arg_info, _arg_voiceRegResponse)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getVoiceRegistrationStateResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getVoiceRegistrationStateResponse(_arg_info, _arg_voiceRegResponse, _aidl_reply)
  }
  fn r#isNrDualConnectivityEnabledResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isEnabled: bool) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_isNrDualConnectivityEnabledResponse(_arg_info, _arg_isEnabled)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#isNrDualConnectivityEnabledResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_isNrDualConnectivityEnabledResponse(_arg_info, _arg_isEnabled, _aidl_reply)
  }
  fn r#setAllowedNetworkTypesBitmapResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setAllowedNetworkTypesBitmapResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setAllowedNetworkTypesBitmapResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setAllowedNetworkTypesBitmapResponse(_arg_info, _aidl_reply)
  }
  fn r#setBandModeResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setBandModeResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setBandModeResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setBandModeResponse(_arg_info, _aidl_reply)
  }
  fn r#setBarringPasswordResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setBarringPasswordResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setBarringPasswordResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setBarringPasswordResponse(_arg_info, _aidl_reply)
  }
  fn r#setCdmaRoamingPreferenceResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setCdmaRoamingPreferenceResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setCdmaRoamingPreferenceResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setCdmaRoamingPreferenceResponse(_arg_info, _aidl_reply)
  }
  fn r#setCellInfoListRateResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setCellInfoListRateResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setCellInfoListRateResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setCellInfoListRateResponse(_arg_info, _aidl_reply)
  }
  fn r#setIndicationFilterResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setIndicationFilterResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setIndicationFilterResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setIndicationFilterResponse(_arg_info, _aidl_reply)
  }
  fn r#setLinkCapacityReportingCriteriaResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setLinkCapacityReportingCriteriaResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setLinkCapacityReportingCriteriaResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setLinkCapacityReportingCriteriaResponse(_arg_info, _aidl_reply)
  }
  fn r#setLocationUpdatesResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setLocationUpdatesResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setLocationUpdatesResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setLocationUpdatesResponse(_arg_info, _aidl_reply)
  }
  fn r#setNetworkSelectionModeAutomaticResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setNetworkSelectionModeAutomaticResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setNetworkSelectionModeAutomaticResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setNetworkSelectionModeAutomaticResponse(_arg_info, _aidl_reply)
  }
  fn r#setNetworkSelectionModeManualResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setNetworkSelectionModeManualResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setNetworkSelectionModeManualResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setNetworkSelectionModeManualResponse(_arg_info, _aidl_reply)
  }
  fn r#setNrDualConnectivityStateResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setNrDualConnectivityStateResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setNrDualConnectivityStateResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setNrDualConnectivityStateResponse(_arg_info, _aidl_reply)
  }
  fn r#setSignalStrengthReportingCriteriaResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setSignalStrengthReportingCriteriaResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setSignalStrengthReportingCriteriaResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setSignalStrengthReportingCriteriaResponse(_arg_info, _aidl_reply)
  }
  fn r#setSuppServiceNotificationsResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setSuppServiceNotificationsResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setSuppServiceNotificationsResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setSuppServiceNotificationsResponse(_arg_info, _aidl_reply)
  }
  fn r#setSystemSelectionChannelsResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setSystemSelectionChannelsResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setSystemSelectionChannelsResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setSystemSelectionChannelsResponse(_arg_info, _aidl_reply)
  }
  fn r#startNetworkScanResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_startNetworkScanResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#startNetworkScanResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_startNetworkScanResponse(_arg_info, _aidl_reply)
  }
  fn r#stopNetworkScanResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_stopNetworkScanResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#stopNetworkScanResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_stopNetworkScanResponse(_arg_info, _aidl_reply)
  }
  fn r#supplyNetworkDepersonalizationResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_supplyNetworkDepersonalizationResponse(_arg_info, _arg_remainingRetries)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#supplyNetworkDepersonalizationResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_supplyNetworkDepersonalizationResponse(_arg_info, _arg_remainingRetries, _aidl_reply)
  }
  fn r#setUsageSettingResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setUsageSettingResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setUsageSettingResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setUsageSettingResponse(_arg_info, _aidl_reply)
  }
  fn r#getUsageSettingResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_usageSetting: crate::mangled::_7_android_8_hardware_5_radio_7_network_12_UsageSetting) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getUsageSettingResponse(_arg_info, _arg_usageSetting)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getUsageSettingResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getUsageSettingResponse(_arg_info, _arg_usageSetting, _aidl_reply)
  }
  fn r#setEmergencyModeResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_regState: &'l2 crate::mangled::_7_android_8_hardware_5_radio_7_network_18_EmergencyRegResult) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setEmergencyModeResponse(_arg_info, _arg_regState)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setEmergencyModeResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setEmergencyModeResponse(_arg_info, _arg_regState, _aidl_reply)
  }
  fn r#triggerEmergencyNetworkScanResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_triggerEmergencyNetworkScanResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#triggerEmergencyNetworkScanResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_triggerEmergencyNetworkScanResponse(_arg_info, _aidl_reply)
  }
  fn r#exitEmergencyModeResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_exitEmergencyModeResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#exitEmergencyModeResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_exitEmergencyModeResponse(_arg_info, _aidl_reply)
  }
  fn r#cancelEmergencyNetworkScanResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_cancelEmergencyNetworkScanResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#cancelEmergencyNetworkScanResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_cancelEmergencyNetworkScanResponse(_arg_info, _aidl_reply)
  }
  fn r#setNullCipherAndIntegrityEnabledResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setNullCipherAndIntegrityEnabledResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setNullCipherAndIntegrityEnabledResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setNullCipherAndIntegrityEnabledResponse(_arg_info, _aidl_reply)
  }
  fn r#isNullCipherAndIntegrityEnabledResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isEnabled: bool) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_isNullCipherAndIntegrityEnabledResponse(_arg_info, _arg_isEnabled)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#isNullCipherAndIntegrityEnabledResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_isNullCipherAndIntegrityEnabledResponse(_arg_info, _arg_isEnabled, _aidl_reply)
  }
  fn r#isN1ModeEnabledResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isEnabled: bool) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_isN1ModeEnabledResponse(_arg_info, _arg_isEnabled)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#isN1ModeEnabledResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_isN1ModeEnabledResponse(_arg_info, _arg_isEnabled, _aidl_reply)
  }
  fn r#setN1ModeEnabledResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setN1ModeEnabledResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setN1ModeEnabledResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setN1ModeEnabledResponse(_arg_info, _aidl_reply)
  }
  fn r#isCellularIdentifierTransparencyEnabledResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isEnabled: bool) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_isCellularIdentifierTransparencyEnabledResponse(_arg_info, _arg_isEnabled)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#isCellularIdentifierTransparencyEnabledResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_isCellularIdentifierTransparencyEnabledResponse(_arg_info, _arg_isEnabled, _aidl_reply)
  }
  fn r#setCellularIdentifierTransparencyEnabledResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setCellularIdentifierTransparencyEnabledResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setCellularIdentifierTransparencyEnabledResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setCellularIdentifierTransparencyEnabledResponse(_arg_info, _aidl_reply)
  }
  fn r#setSecurityAlgorithmsUpdatedEnabledResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setSecurityAlgorithmsUpdatedEnabledResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setSecurityAlgorithmsUpdatedEnabledResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setSecurityAlgorithmsUpdatedEnabledResponse(_arg_info, _aidl_reply)
  }
  fn r#isSecurityAlgorithmsUpdatedEnabledResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isEnabled: bool) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_isSecurityAlgorithmsUpdatedEnabledResponse(_arg_info, _arg_isEnabled)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#isSecurityAlgorithmsUpdatedEnabledResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_isSecurityAlgorithmsUpdatedEnabledResponse(_arg_info, _arg_isEnabled, _aidl_reply)
  }
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> {
    let _aidl_version = self.cached_version.load(core::sync::atomic::Ordering::Relaxed);
    if _aidl_version != -1 { return Ok(_aidl_version); }
    let _aidl_data = self.build_parcel_getInterfaceVersion()?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getInterfaceVersion, _aidl_data, FLAG_PRIVATE_LOCAL);
    self.read_response_getInterfaceVersion(_aidl_reply)
  }
}
impl<P: binder::BinderAsyncPool> IRadioNetworkResponseAsync<P> for BpRadioNetworkResponse {
  fn r#acknowledgeRequest<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_acknowledgeRequest(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#acknowledgeRequest, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_acknowledgeRequest(_arg_serial, _aidl_reply)
      }
    )
  }
  fn r#getAllowedNetworkTypesBitmapResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_networkTypeBitmap: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getAllowedNetworkTypesBitmapResponse(_arg_info, _arg_networkTypeBitmap) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getAllowedNetworkTypesBitmapResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getAllowedNetworkTypesBitmapResponse(_arg_info, _arg_networkTypeBitmap, _aidl_reply)
      }
    )
  }
  fn r#getAvailableBandModesResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_bandModes: &'a [crate::mangled::_7_android_8_hardware_5_radio_7_network_13_RadioBandMode]) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getAvailableBandModesResponse(_arg_info, _arg_bandModes) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getAvailableBandModesResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getAvailableBandModesResponse(_arg_info, _arg_bandModes, _aidl_reply)
      }
    )
  }
  fn r#getAvailableNetworksResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_networkInfos: &'a [crate::mangled::_7_android_8_hardware_5_radio_7_network_12_OperatorInfo]) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getAvailableNetworksResponse(_arg_info, _arg_networkInfos) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getAvailableNetworksResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getAvailableNetworksResponse(_arg_info, _arg_networkInfos, _aidl_reply)
      }
    )
  }
  fn r#getBarringInfoResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_cellIdentity: &'a crate::mangled::_7_android_8_hardware_5_radio_7_network_12_CellIdentity, _arg_barringInfos: &'a [crate::mangled::_7_android_8_hardware_5_radio_7_network_11_BarringInfo]) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getBarringInfoResponse(_arg_info, _arg_cellIdentity, _arg_barringInfos) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getBarringInfoResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getBarringInfoResponse(_arg_info, _arg_cellIdentity, _arg_barringInfos, _aidl_reply)
      }
    )
  }
  fn r#getCdmaRoamingPreferenceResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_7_network_15_CdmaRoamingType) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getCdmaRoamingPreferenceResponse(_arg_info, _arg_type) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getCdmaRoamingPreferenceResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getCdmaRoamingPreferenceResponse(_arg_info, _arg_type, _aidl_reply)
      }
    )
  }
  fn r#getCellInfoListResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_cellInfo: &'a [crate::mangled::_7_android_8_hardware_5_radio_7_network_8_CellInfo]) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getCellInfoListResponse(_arg_info, _arg_cellInfo) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getCellInfoListResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getCellInfoListResponse(_arg_info, _arg_cellInfo, _aidl_reply)
      }
    )
  }
  fn r#getDataRegistrationStateResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_dataRegResponse: &'a crate::mangled::_7_android_8_hardware_5_radio_7_network_14_RegStateResult) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getDataRegistrationStateResponse(_arg_info, _arg_dataRegResponse) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getDataRegistrationStateResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getDataRegistrationStateResponse(_arg_info, _arg_dataRegResponse, _aidl_reply)
      }
    )
  }
  fn r#getImsRegistrationStateResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isRegistered: bool, _arg_ratFamily: crate::mangled::_7_android_8_hardware_5_radio_21_RadioTechnologyFamily) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getImsRegistrationStateResponse(_arg_info, _arg_isRegistered, _arg_ratFamily) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getImsRegistrationStateResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getImsRegistrationStateResponse(_arg_info, _arg_isRegistered, _arg_ratFamily, _aidl_reply)
      }
    )
  }
  fn r#getNetworkSelectionModeResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_manual: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getNetworkSelectionModeResponse(_arg_info, _arg_manual) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getNetworkSelectionModeResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getNetworkSelectionModeResponse(_arg_info, _arg_manual, _aidl_reply)
      }
    )
  }
  fn r#getOperatorResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_longName: &'a str, _arg_shortName: &'a str, _arg_numeric: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getOperatorResponse(_arg_info, _arg_longName, _arg_shortName, _arg_numeric) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getOperatorResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getOperatorResponse(_arg_info, _arg_longName, _arg_shortName, _arg_numeric, _aidl_reply)
      }
    )
  }
  fn r#getSignalStrengthResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_signalStrength: &'a crate::mangled::_7_android_8_hardware_5_radio_7_network_14_SignalStrength) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getSignalStrengthResponse(_arg_info, _arg_signalStrength) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getSignalStrengthResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getSignalStrengthResponse(_arg_info, _arg_signalStrength, _aidl_reply)
      }
    )
  }
  fn r#getSystemSelectionChannelsResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_specifiers: &'a [crate::mangled::_7_android_8_hardware_5_radio_7_network_20_RadioAccessSpecifier]) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getSystemSelectionChannelsResponse(_arg_info, _arg_specifiers) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getSystemSelectionChannelsResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getSystemSelectionChannelsResponse(_arg_info, _arg_specifiers, _aidl_reply)
      }
    )
  }
  fn r#getVoiceRadioTechnologyResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_rat: crate::mangled::_7_android_8_hardware_5_radio_15_RadioTechnology) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getVoiceRadioTechnologyResponse(_arg_info, _arg_rat) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getVoiceRadioTechnologyResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getVoiceRadioTechnologyResponse(_arg_info, _arg_rat, _aidl_reply)
      }
    )
  }
  fn r#getVoiceRegistrationStateResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_voiceRegResponse: &'a crate::mangled::_7_android_8_hardware_5_radio_7_network_14_RegStateResult) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getVoiceRegistrationStateResponse(_arg_info, _arg_voiceRegResponse) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getVoiceRegistrationStateResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getVoiceRegistrationStateResponse(_arg_info, _arg_voiceRegResponse, _aidl_reply)
      }
    )
  }
  fn r#isNrDualConnectivityEnabledResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isEnabled: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_isNrDualConnectivityEnabledResponse(_arg_info, _arg_isEnabled) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#isNrDualConnectivityEnabledResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_isNrDualConnectivityEnabledResponse(_arg_info, _arg_isEnabled, _aidl_reply)
      }
    )
  }
  fn r#setAllowedNetworkTypesBitmapResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setAllowedNetworkTypesBitmapResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setAllowedNetworkTypesBitmapResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setAllowedNetworkTypesBitmapResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#setBandModeResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setBandModeResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setBandModeResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setBandModeResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#setBarringPasswordResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setBarringPasswordResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setBarringPasswordResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setBarringPasswordResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#setCdmaRoamingPreferenceResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setCdmaRoamingPreferenceResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setCdmaRoamingPreferenceResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setCdmaRoamingPreferenceResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#setCellInfoListRateResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setCellInfoListRateResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setCellInfoListRateResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setCellInfoListRateResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#setIndicationFilterResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setIndicationFilterResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setIndicationFilterResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setIndicationFilterResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#setLinkCapacityReportingCriteriaResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setLinkCapacityReportingCriteriaResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setLinkCapacityReportingCriteriaResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setLinkCapacityReportingCriteriaResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#setLocationUpdatesResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setLocationUpdatesResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setLocationUpdatesResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setLocationUpdatesResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#setNetworkSelectionModeAutomaticResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setNetworkSelectionModeAutomaticResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setNetworkSelectionModeAutomaticResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setNetworkSelectionModeAutomaticResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#setNetworkSelectionModeManualResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setNetworkSelectionModeManualResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setNetworkSelectionModeManualResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setNetworkSelectionModeManualResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#setNrDualConnectivityStateResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setNrDualConnectivityStateResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setNrDualConnectivityStateResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setNrDualConnectivityStateResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#setSignalStrengthReportingCriteriaResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setSignalStrengthReportingCriteriaResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setSignalStrengthReportingCriteriaResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setSignalStrengthReportingCriteriaResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#setSuppServiceNotificationsResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setSuppServiceNotificationsResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setSuppServiceNotificationsResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setSuppServiceNotificationsResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#setSystemSelectionChannelsResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setSystemSelectionChannelsResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setSystemSelectionChannelsResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setSystemSelectionChannelsResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#startNetworkScanResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_startNetworkScanResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#startNetworkScanResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_startNetworkScanResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#stopNetworkScanResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_stopNetworkScanResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#stopNetworkScanResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_stopNetworkScanResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#supplyNetworkDepersonalizationResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_supplyNetworkDepersonalizationResponse(_arg_info, _arg_remainingRetries) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#supplyNetworkDepersonalizationResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_supplyNetworkDepersonalizationResponse(_arg_info, _arg_remainingRetries, _aidl_reply)
      }
    )
  }
  fn r#setUsageSettingResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setUsageSettingResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setUsageSettingResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setUsageSettingResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#getUsageSettingResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_usageSetting: crate::mangled::_7_android_8_hardware_5_radio_7_network_12_UsageSetting) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getUsageSettingResponse(_arg_info, _arg_usageSetting) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getUsageSettingResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getUsageSettingResponse(_arg_info, _arg_usageSetting, _aidl_reply)
      }
    )
  }
  fn r#setEmergencyModeResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_regState: &'a crate::mangled::_7_android_8_hardware_5_radio_7_network_18_EmergencyRegResult) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setEmergencyModeResponse(_arg_info, _arg_regState) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setEmergencyModeResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setEmergencyModeResponse(_arg_info, _arg_regState, _aidl_reply)
      }
    )
  }
  fn r#triggerEmergencyNetworkScanResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_triggerEmergencyNetworkScanResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#triggerEmergencyNetworkScanResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_triggerEmergencyNetworkScanResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#exitEmergencyModeResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_exitEmergencyModeResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#exitEmergencyModeResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_exitEmergencyModeResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#cancelEmergencyNetworkScanResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_cancelEmergencyNetworkScanResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#cancelEmergencyNetworkScanResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_cancelEmergencyNetworkScanResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#setNullCipherAndIntegrityEnabledResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setNullCipherAndIntegrityEnabledResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setNullCipherAndIntegrityEnabledResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setNullCipherAndIntegrityEnabledResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#isNullCipherAndIntegrityEnabledResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isEnabled: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_isNullCipherAndIntegrityEnabledResponse(_arg_info, _arg_isEnabled) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#isNullCipherAndIntegrityEnabledResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_isNullCipherAndIntegrityEnabledResponse(_arg_info, _arg_isEnabled, _aidl_reply)
      }
    )
  }
  fn r#isN1ModeEnabledResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isEnabled: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_isN1ModeEnabledResponse(_arg_info, _arg_isEnabled) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#isN1ModeEnabledResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_isN1ModeEnabledResponse(_arg_info, _arg_isEnabled, _aidl_reply)
      }
    )
  }
  fn r#setN1ModeEnabledResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setN1ModeEnabledResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setN1ModeEnabledResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setN1ModeEnabledResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#isCellularIdentifierTransparencyEnabledResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isEnabled: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_isCellularIdentifierTransparencyEnabledResponse(_arg_info, _arg_isEnabled) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#isCellularIdentifierTransparencyEnabledResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_isCellularIdentifierTransparencyEnabledResponse(_arg_info, _arg_isEnabled, _aidl_reply)
      }
    )
  }
  fn r#setCellularIdentifierTransparencyEnabledResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setCellularIdentifierTransparencyEnabledResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setCellularIdentifierTransparencyEnabledResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setCellularIdentifierTransparencyEnabledResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#setSecurityAlgorithmsUpdatedEnabledResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setSecurityAlgorithmsUpdatedEnabledResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setSecurityAlgorithmsUpdatedEnabledResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setSecurityAlgorithmsUpdatedEnabledResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#isSecurityAlgorithmsUpdatedEnabledResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isEnabled: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_isSecurityAlgorithmsUpdatedEnabledResponse(_arg_info, _arg_isEnabled) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#isSecurityAlgorithmsUpdatedEnabledResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_isSecurityAlgorithmsUpdatedEnabledResponse(_arg_info, _arg_isEnabled, _aidl_reply)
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
impl IRadioNetworkResponse for binder::binder_impl::Binder<BnRadioNetworkResponse> {
  fn r#acknowledgeRequest<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#acknowledgeRequest(_arg_serial) }
  fn r#getAllowedNetworkTypesBitmapResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_networkTypeBitmap: i32) -> binder::Result<()> { self.0.r#getAllowedNetworkTypesBitmapResponse(_arg_info, _arg_networkTypeBitmap) }
  fn r#getAvailableBandModesResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_bandModes: &'l2 [crate::mangled::_7_android_8_hardware_5_radio_7_network_13_RadioBandMode]) -> binder::Result<()> { self.0.r#getAvailableBandModesResponse(_arg_info, _arg_bandModes) }
  fn r#getAvailableNetworksResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_networkInfos: &'l2 [crate::mangled::_7_android_8_hardware_5_radio_7_network_12_OperatorInfo]) -> binder::Result<()> { self.0.r#getAvailableNetworksResponse(_arg_info, _arg_networkInfos) }
  fn r#getBarringInfoResponse<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_cellIdentity: &'l2 crate::mangled::_7_android_8_hardware_5_radio_7_network_12_CellIdentity, _arg_barringInfos: &'l3 [crate::mangled::_7_android_8_hardware_5_radio_7_network_11_BarringInfo]) -> binder::Result<()> { self.0.r#getBarringInfoResponse(_arg_info, _arg_cellIdentity, _arg_barringInfos) }
  fn r#getCdmaRoamingPreferenceResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_7_network_15_CdmaRoamingType) -> binder::Result<()> { self.0.r#getCdmaRoamingPreferenceResponse(_arg_info, _arg_type) }
  fn r#getCellInfoListResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_cellInfo: &'l2 [crate::mangled::_7_android_8_hardware_5_radio_7_network_8_CellInfo]) -> binder::Result<()> { self.0.r#getCellInfoListResponse(_arg_info, _arg_cellInfo) }
  fn r#getDataRegistrationStateResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_dataRegResponse: &'l2 crate::mangled::_7_android_8_hardware_5_radio_7_network_14_RegStateResult) -> binder::Result<()> { self.0.r#getDataRegistrationStateResponse(_arg_info, _arg_dataRegResponse) }
  fn r#getImsRegistrationStateResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isRegistered: bool, _arg_ratFamily: crate::mangled::_7_android_8_hardware_5_radio_21_RadioTechnologyFamily) -> binder::Result<()> { self.0.r#getImsRegistrationStateResponse(_arg_info, _arg_isRegistered, _arg_ratFamily) }
  fn r#getNetworkSelectionModeResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_manual: bool) -> binder::Result<()> { self.0.r#getNetworkSelectionModeResponse(_arg_info, _arg_manual) }
  fn r#getOperatorResponse<'a, 'l1, 'l2, 'l3, 'l4, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_longName: &'l2 str, _arg_shortName: &'l3 str, _arg_numeric: &'l4 str) -> binder::Result<()> { self.0.r#getOperatorResponse(_arg_info, _arg_longName, _arg_shortName, _arg_numeric) }
  fn r#getSignalStrengthResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_signalStrength: &'l2 crate::mangled::_7_android_8_hardware_5_radio_7_network_14_SignalStrength) -> binder::Result<()> { self.0.r#getSignalStrengthResponse(_arg_info, _arg_signalStrength) }
  fn r#getSystemSelectionChannelsResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_specifiers: &'l2 [crate::mangled::_7_android_8_hardware_5_radio_7_network_20_RadioAccessSpecifier]) -> binder::Result<()> { self.0.r#getSystemSelectionChannelsResponse(_arg_info, _arg_specifiers) }
  fn r#getVoiceRadioTechnologyResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_rat: crate::mangled::_7_android_8_hardware_5_radio_15_RadioTechnology) -> binder::Result<()> { self.0.r#getVoiceRadioTechnologyResponse(_arg_info, _arg_rat) }
  fn r#getVoiceRegistrationStateResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_voiceRegResponse: &'l2 crate::mangled::_7_android_8_hardware_5_radio_7_network_14_RegStateResult) -> binder::Result<()> { self.0.r#getVoiceRegistrationStateResponse(_arg_info, _arg_voiceRegResponse) }
  fn r#isNrDualConnectivityEnabledResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isEnabled: bool) -> binder::Result<()> { self.0.r#isNrDualConnectivityEnabledResponse(_arg_info, _arg_isEnabled) }
  fn r#setAllowedNetworkTypesBitmapResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#setAllowedNetworkTypesBitmapResponse(_arg_info) }
  fn r#setBandModeResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#setBandModeResponse(_arg_info) }
  fn r#setBarringPasswordResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#setBarringPasswordResponse(_arg_info) }
  fn r#setCdmaRoamingPreferenceResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#setCdmaRoamingPreferenceResponse(_arg_info) }
  fn r#setCellInfoListRateResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#setCellInfoListRateResponse(_arg_info) }
  fn r#setIndicationFilterResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#setIndicationFilterResponse(_arg_info) }
  fn r#setLinkCapacityReportingCriteriaResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#setLinkCapacityReportingCriteriaResponse(_arg_info) }
  fn r#setLocationUpdatesResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#setLocationUpdatesResponse(_arg_info) }
  fn r#setNetworkSelectionModeAutomaticResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#setNetworkSelectionModeAutomaticResponse(_arg_info) }
  fn r#setNetworkSelectionModeManualResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#setNetworkSelectionModeManualResponse(_arg_info) }
  fn r#setNrDualConnectivityStateResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#setNrDualConnectivityStateResponse(_arg_info) }
  fn r#setSignalStrengthReportingCriteriaResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#setSignalStrengthReportingCriteriaResponse(_arg_info) }
  fn r#setSuppServiceNotificationsResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#setSuppServiceNotificationsResponse(_arg_info) }
  fn r#setSystemSelectionChannelsResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#setSystemSelectionChannelsResponse(_arg_info) }
  fn r#startNetworkScanResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#startNetworkScanResponse(_arg_info) }
  fn r#stopNetworkScanResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#stopNetworkScanResponse(_arg_info) }
  fn r#supplyNetworkDepersonalizationResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<()> { self.0.r#supplyNetworkDepersonalizationResponse(_arg_info, _arg_remainingRetries) }
  fn r#setUsageSettingResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#setUsageSettingResponse(_arg_info) }
  fn r#getUsageSettingResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_usageSetting: crate::mangled::_7_android_8_hardware_5_radio_7_network_12_UsageSetting) -> binder::Result<()> { self.0.r#getUsageSettingResponse(_arg_info, _arg_usageSetting) }
  fn r#setEmergencyModeResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_regState: &'l2 crate::mangled::_7_android_8_hardware_5_radio_7_network_18_EmergencyRegResult) -> binder::Result<()> { self.0.r#setEmergencyModeResponse(_arg_info, _arg_regState) }
  fn r#triggerEmergencyNetworkScanResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#triggerEmergencyNetworkScanResponse(_arg_info) }
  fn r#exitEmergencyModeResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#exitEmergencyModeResponse(_arg_info) }
  fn r#cancelEmergencyNetworkScanResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#cancelEmergencyNetworkScanResponse(_arg_info) }
  fn r#setNullCipherAndIntegrityEnabledResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#setNullCipherAndIntegrityEnabledResponse(_arg_info) }
  fn r#isNullCipherAndIntegrityEnabledResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isEnabled: bool) -> binder::Result<()> { self.0.r#isNullCipherAndIntegrityEnabledResponse(_arg_info, _arg_isEnabled) }
  fn r#isN1ModeEnabledResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isEnabled: bool) -> binder::Result<()> { self.0.r#isN1ModeEnabledResponse(_arg_info, _arg_isEnabled) }
  fn r#setN1ModeEnabledResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#setN1ModeEnabledResponse(_arg_info) }
  fn r#isCellularIdentifierTransparencyEnabledResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isEnabled: bool) -> binder::Result<()> { self.0.r#isCellularIdentifierTransparencyEnabledResponse(_arg_info, _arg_isEnabled) }
  fn r#setCellularIdentifierTransparencyEnabledResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#setCellularIdentifierTransparencyEnabledResponse(_arg_info) }
  fn r#setSecurityAlgorithmsUpdatedEnabledResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#setSecurityAlgorithmsUpdatedEnabledResponse(_arg_info) }
  fn r#isSecurityAlgorithmsUpdatedEnabledResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isEnabled: bool) -> binder::Result<()> { self.0.r#isSecurityAlgorithmsUpdatedEnabledResponse(_arg_info, _arg_isEnabled) }
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> { self.0.r#getInterfaceVersion() }
}
fn on_transact(_aidl_service: &dyn IRadioNetworkResponse, _aidl_code: binder::binder_impl::TransactionCode, _aidl_data: &binder::binder_impl::BorrowedParcel<'_>, _aidl_reply: &mut binder::binder_impl::BorrowedParcel<'_>) -> core::result::Result<(), binder::StatusCode> {
  match _aidl_code {
    transactions::r#acknowledgeRequest => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#acknowledgeRequest(_arg_serial);
      Ok(())
    }
    transactions::r#getAllowedNetworkTypesBitmapResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_networkTypeBitmap: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getAllowedNetworkTypesBitmapResponse(&_arg_info, _arg_networkTypeBitmap);
      Ok(())
    }
    transactions::r#getAvailableBandModesResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_bandModes: alloc::vec::Vec<crate::mangled::_7_android_8_hardware_5_radio_7_network_13_RadioBandMode> = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getAvailableBandModesResponse(&_arg_info, &_arg_bandModes);
      Ok(())
    }
    transactions::r#getAvailableNetworksResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_networkInfos: alloc::vec::Vec<crate::mangled::_7_android_8_hardware_5_radio_7_network_12_OperatorInfo> = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getAvailableNetworksResponse(&_arg_info, &_arg_networkInfos);
      Ok(())
    }
    transactions::r#getBarringInfoResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_cellIdentity: crate::mangled::_7_android_8_hardware_5_radio_7_network_12_CellIdentity = _aidl_data.read()?;
      let _arg_barringInfos: alloc::vec::Vec<crate::mangled::_7_android_8_hardware_5_radio_7_network_11_BarringInfo> = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getBarringInfoResponse(&_arg_info, &_arg_cellIdentity, &_arg_barringInfos);
      Ok(())
    }
    transactions::r#getCdmaRoamingPreferenceResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_7_network_15_CdmaRoamingType = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getCdmaRoamingPreferenceResponse(&_arg_info, _arg_type);
      Ok(())
    }
    transactions::r#getCellInfoListResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_cellInfo: alloc::vec::Vec<crate::mangled::_7_android_8_hardware_5_radio_7_network_8_CellInfo> = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getCellInfoListResponse(&_arg_info, &_arg_cellInfo);
      Ok(())
    }
    transactions::r#getDataRegistrationStateResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_dataRegResponse: crate::mangled::_7_android_8_hardware_5_radio_7_network_14_RegStateResult = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getDataRegistrationStateResponse(&_arg_info, &_arg_dataRegResponse);
      Ok(())
    }
    transactions::r#getImsRegistrationStateResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_isRegistered: bool = _aidl_data.read()?;
      let _arg_ratFamily: crate::mangled::_7_android_8_hardware_5_radio_21_RadioTechnologyFamily = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getImsRegistrationStateResponse(&_arg_info, _arg_isRegistered, _arg_ratFamily);
      Ok(())
    }
    transactions::r#getNetworkSelectionModeResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_manual: bool = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getNetworkSelectionModeResponse(&_arg_info, _arg_manual);
      Ok(())
    }
    transactions::r#getOperatorResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_longName: alloc::string::String = _aidl_data.read()?;
      let _arg_shortName: alloc::string::String = _aidl_data.read()?;
      let _arg_numeric: alloc::string::String = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getOperatorResponse(&_arg_info, &_arg_longName, &_arg_shortName, &_arg_numeric);
      Ok(())
    }
    transactions::r#getSignalStrengthResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_signalStrength: crate::mangled::_7_android_8_hardware_5_radio_7_network_14_SignalStrength = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getSignalStrengthResponse(&_arg_info, &_arg_signalStrength);
      Ok(())
    }
    transactions::r#getSystemSelectionChannelsResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_specifiers: alloc::vec::Vec<crate::mangled::_7_android_8_hardware_5_radio_7_network_20_RadioAccessSpecifier> = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getSystemSelectionChannelsResponse(&_arg_info, &_arg_specifiers);
      Ok(())
    }
    transactions::r#getVoiceRadioTechnologyResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_rat: crate::mangled::_7_android_8_hardware_5_radio_15_RadioTechnology = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getVoiceRadioTechnologyResponse(&_arg_info, _arg_rat);
      Ok(())
    }
    transactions::r#getVoiceRegistrationStateResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_voiceRegResponse: crate::mangled::_7_android_8_hardware_5_radio_7_network_14_RegStateResult = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getVoiceRegistrationStateResponse(&_arg_info, &_arg_voiceRegResponse);
      Ok(())
    }
    transactions::r#isNrDualConnectivityEnabledResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_isEnabled: bool = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#isNrDualConnectivityEnabledResponse(&_arg_info, _arg_isEnabled);
      Ok(())
    }
    transactions::r#setAllowedNetworkTypesBitmapResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setAllowedNetworkTypesBitmapResponse(&_arg_info);
      Ok(())
    }
    transactions::r#setBandModeResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setBandModeResponse(&_arg_info);
      Ok(())
    }
    transactions::r#setBarringPasswordResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setBarringPasswordResponse(&_arg_info);
      Ok(())
    }
    transactions::r#setCdmaRoamingPreferenceResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setCdmaRoamingPreferenceResponse(&_arg_info);
      Ok(())
    }
    transactions::r#setCellInfoListRateResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setCellInfoListRateResponse(&_arg_info);
      Ok(())
    }
    transactions::r#setIndicationFilterResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setIndicationFilterResponse(&_arg_info);
      Ok(())
    }
    transactions::r#setLinkCapacityReportingCriteriaResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setLinkCapacityReportingCriteriaResponse(&_arg_info);
      Ok(())
    }
    transactions::r#setLocationUpdatesResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setLocationUpdatesResponse(&_arg_info);
      Ok(())
    }
    transactions::r#setNetworkSelectionModeAutomaticResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setNetworkSelectionModeAutomaticResponse(&_arg_info);
      Ok(())
    }
    transactions::r#setNetworkSelectionModeManualResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setNetworkSelectionModeManualResponse(&_arg_info);
      Ok(())
    }
    transactions::r#setNrDualConnectivityStateResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setNrDualConnectivityStateResponse(&_arg_info);
      Ok(())
    }
    transactions::r#setSignalStrengthReportingCriteriaResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setSignalStrengthReportingCriteriaResponse(&_arg_info);
      Ok(())
    }
    transactions::r#setSuppServiceNotificationsResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setSuppServiceNotificationsResponse(&_arg_info);
      Ok(())
    }
    transactions::r#setSystemSelectionChannelsResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setSystemSelectionChannelsResponse(&_arg_info);
      Ok(())
    }
    transactions::r#startNetworkScanResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#startNetworkScanResponse(&_arg_info);
      Ok(())
    }
    transactions::r#stopNetworkScanResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#stopNetworkScanResponse(&_arg_info);
      Ok(())
    }
    transactions::r#supplyNetworkDepersonalizationResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_remainingRetries: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#supplyNetworkDepersonalizationResponse(&_arg_info, _arg_remainingRetries);
      Ok(())
    }
    transactions::r#setUsageSettingResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setUsageSettingResponse(&_arg_info);
      Ok(())
    }
    transactions::r#getUsageSettingResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_usageSetting: crate::mangled::_7_android_8_hardware_5_radio_7_network_12_UsageSetting = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getUsageSettingResponse(&_arg_info, _arg_usageSetting);
      Ok(())
    }
    transactions::r#setEmergencyModeResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_regState: crate::mangled::_7_android_8_hardware_5_radio_7_network_18_EmergencyRegResult = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setEmergencyModeResponse(&_arg_info, &_arg_regState);
      Ok(())
    }
    transactions::r#triggerEmergencyNetworkScanResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#triggerEmergencyNetworkScanResponse(&_arg_info);
      Ok(())
    }
    transactions::r#exitEmergencyModeResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#exitEmergencyModeResponse(&_arg_info);
      Ok(())
    }
    transactions::r#cancelEmergencyNetworkScanResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#cancelEmergencyNetworkScanResponse(&_arg_info);
      Ok(())
    }
    transactions::r#setNullCipherAndIntegrityEnabledResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setNullCipherAndIntegrityEnabledResponse(&_arg_info);
      Ok(())
    }
    transactions::r#isNullCipherAndIntegrityEnabledResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_isEnabled: bool = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#isNullCipherAndIntegrityEnabledResponse(&_arg_info, _arg_isEnabled);
      Ok(())
    }
    transactions::r#isN1ModeEnabledResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_isEnabled: bool = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#isN1ModeEnabledResponse(&_arg_info, _arg_isEnabled);
      Ok(())
    }
    transactions::r#setN1ModeEnabledResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setN1ModeEnabledResponse(&_arg_info);
      Ok(())
    }
    transactions::r#isCellularIdentifierTransparencyEnabledResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_isEnabled: bool = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#isCellularIdentifierTransparencyEnabledResponse(&_arg_info, _arg_isEnabled);
      Ok(())
    }
    transactions::r#setCellularIdentifierTransparencyEnabledResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setCellularIdentifierTransparencyEnabledResponse(&_arg_info);
      Ok(())
    }
    transactions::r#setSecurityAlgorithmsUpdatedEnabledResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setSecurityAlgorithmsUpdatedEnabledResponse(&_arg_info);
      Ok(())
    }
    transactions::r#isSecurityAlgorithmsUpdatedEnabledResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_isEnabled: bool = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#isSecurityAlgorithmsUpdatedEnabledResponse(&_arg_info, _arg_isEnabled);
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
 pub use super::r#IRadioNetworkResponse as _7_android_8_hardware_5_radio_7_network_21_IRadioNetworkResponse;
}
