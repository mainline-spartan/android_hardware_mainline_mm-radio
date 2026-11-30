/*
 * This file is auto-generated.  DO NOT MODIFY.
 * Using: /home/vlw/project/mainline/out/host/linux-x86/bin/aidl --lang=rust --structured --stability=vintf --version=3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.modem/3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio/3 -o /tmp/aidl_v3_android_hardware_radio_modem /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.modem/3/android/hardware/radio/modem/ActivityStatsInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.modem/3/android/hardware/radio/modem/ActivityStatsTechSpecificInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.modem/3/android/hardware/radio/modem/DeviceStateType.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.modem/3/android/hardware/radio/modem/HardwareConfig.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.modem/3/android/hardware/radio/modem/HardwareConfigModem.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.modem/3/android/hardware/radio/modem/HardwareConfigSim.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.modem/3/android/hardware/radio/modem/ImeiInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.modem/3/android/hardware/radio/modem/IRadioModem.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.modem/3/android/hardware/radio/modem/IRadioModemIndication.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.modem/3/android/hardware/radio/modem/IRadioModemResponse.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.modem/3/android/hardware/radio/modem/NvItem.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.modem/3/android/hardware/radio/modem/NvWriteItem.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.modem/3/android/hardware/radio/modem/RadioCapability.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.modem/3/android/hardware/radio/modem/RadioState.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.modem/3/android/hardware/radio/modem/ResetNvType.aidl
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
  IRadioModemResponse["android.hardware.radio.modem.IRadioModemResponse"] {
    native: BnRadioModemResponse(on_transact),
    proxy: BpRadioModemResponse {
      cached_version: core::sync::atomic::AtomicI32 = core::sync::atomic::AtomicI32::new(-1)
    },
    async: IRadioModemResponseAsync(try_into_local_async),
    stability: binder::binder_impl::Stability::Vintf,
  }
}
pub trait IRadioModemResponse: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.modem.IRadioModemResponse" }
  fn r#acknowledgeRequest<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#enableModemResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#getBasebandVersionResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_version: &'l2 str) -> binder::Result<()>;
  #[deprecated = "use getImeiResponse(RadioResponseInfo responseInfo, ImeiInfo imeiInfo)"]
  fn r#getDeviceIdentityResponse<'a, 'l1, 'l2, 'l3, 'l4, 'l5, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_imei: &'l2 str, _arg_imeisv: &'l3 str, _arg_esn: &'l4 str, _arg_meid: &'l5 str) -> binder::Result<()>;
  fn r#getHardwareConfigResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_config: &'l2 [crate::mangled::_7_android_8_hardware_5_radio_5_modem_14_HardwareConfig]) -> binder::Result<()>;
  fn r#getModemActivityInfoResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_activityInfo: &'l2 crate::mangled::_7_android_8_hardware_5_radio_5_modem_17_ActivityStatsInfo) -> binder::Result<()>;
  fn r#getModemStackStatusResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isEnabled: bool) -> binder::Result<()>;
  fn r#getRadioCapabilityResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_rc: &'l2 crate::mangled::_7_android_8_hardware_5_radio_5_modem_15_RadioCapability) -> binder::Result<()>;
  #[deprecated = "NV APIs are deprecated starting from Android U."]
  fn r#nvReadItemResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &'l2 str) -> binder::Result<()>;
  fn r#nvResetConfigResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  #[deprecated = "NV APIs are deprecated starting from Android U."]
  fn r#nvWriteCdmaPrlResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  #[deprecated = "NV APIs are deprecated starting from Android U."]
  fn r#nvWriteItemResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#requestShutdownResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#sendDeviceStateResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#setRadioCapabilityResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_rc: &'l2 crate::mangled::_7_android_8_hardware_5_radio_5_modem_15_RadioCapability) -> binder::Result<()>;
  fn r#setRadioPowerResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#getImeiResponse<'a, 'l1, 'l2, >(&'a self, _arg_responseInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_imeiInfo: Option<&'l2 crate::mangled::_7_android_8_hardware_5_radio_5_modem_8_ImeiInfo>) -> binder::Result<()>;
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> {
    Ok(VERSION)
  }
  fn try_as_async_server<'a>(&'a self) -> Option<&'a (dyn IRadioModemResponseAsyncServer + Send + Sync)> {
    None
  }
}
pub trait IRadioModemResponseAsync<P>: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.modem.IRadioModemResponse" }
  fn r#acknowledgeRequest<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#enableModemResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getBasebandVersionResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_version: &'a str) -> binder::BoxFuture<'a, binder::Result<()>>;
  #[deprecated = "use getImeiResponse(RadioResponseInfo responseInfo, ImeiInfo imeiInfo)"]
  fn r#getDeviceIdentityResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_imei: &'a str, _arg_imeisv: &'a str, _arg_esn: &'a str, _arg_meid: &'a str) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getHardwareConfigResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_config: &'a [crate::mangled::_7_android_8_hardware_5_radio_5_modem_14_HardwareConfig]) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getModemActivityInfoResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_activityInfo: &'a crate::mangled::_7_android_8_hardware_5_radio_5_modem_17_ActivityStatsInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getModemStackStatusResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isEnabled: bool) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getRadioCapabilityResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_rc: &'a crate::mangled::_7_android_8_hardware_5_radio_5_modem_15_RadioCapability) -> binder::BoxFuture<'a, binder::Result<()>>;
  #[deprecated = "NV APIs are deprecated starting from Android U."]
  fn r#nvReadItemResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &'a str) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#nvResetConfigResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  #[deprecated = "NV APIs are deprecated starting from Android U."]
  fn r#nvWriteCdmaPrlResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  #[deprecated = "NV APIs are deprecated starting from Android U."]
  fn r#nvWriteItemResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#requestShutdownResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#sendDeviceStateResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setRadioCapabilityResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_rc: &'a crate::mangled::_7_android_8_hardware_5_radio_5_modem_15_RadioCapability) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setRadioPowerResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getImeiResponse<'a, >(&'a self, _arg_responseInfo: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_imeiInfo: Option<&'a crate::mangled::_7_android_8_hardware_5_radio_5_modem_8_ImeiInfo>) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::BoxFuture<'a, binder::Result<i32>> {
    Box::pin(async move { Ok(VERSION) })
  }
}
#[::async_trait::async_trait]
pub trait IRadioModemResponseAsyncServer: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.modem.IRadioModemResponse" }
  async fn r#acknowledgeRequest<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#enableModemResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#getBasebandVersionResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_version: &'l2 str) -> binder::Result<()>;
  #[deprecated = "use getImeiResponse(RadioResponseInfo responseInfo, ImeiInfo imeiInfo)"]
  async fn r#getDeviceIdentityResponse<'a, 'l1, 'l2, 'l3, 'l4, 'l5, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_imei: &'l2 str, _arg_imeisv: &'l3 str, _arg_esn: &'l4 str, _arg_meid: &'l5 str) -> binder::Result<()>;
  async fn r#getHardwareConfigResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_config: &'l2 [crate::mangled::_7_android_8_hardware_5_radio_5_modem_14_HardwareConfig]) -> binder::Result<()>;
  async fn r#getModemActivityInfoResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_activityInfo: &'l2 crate::mangled::_7_android_8_hardware_5_radio_5_modem_17_ActivityStatsInfo) -> binder::Result<()>;
  async fn r#getModemStackStatusResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isEnabled: bool) -> binder::Result<()>;
  async fn r#getRadioCapabilityResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_rc: &'l2 crate::mangled::_7_android_8_hardware_5_radio_5_modem_15_RadioCapability) -> binder::Result<()>;
  #[deprecated = "NV APIs are deprecated starting from Android U."]
  async fn r#nvReadItemResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &'l2 str) -> binder::Result<()>;
  async fn r#nvResetConfigResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  #[deprecated = "NV APIs are deprecated starting from Android U."]
  async fn r#nvWriteCdmaPrlResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  #[deprecated = "NV APIs are deprecated starting from Android U."]
  async fn r#nvWriteItemResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#requestShutdownResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#sendDeviceStateResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#setRadioCapabilityResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_rc: &'l2 crate::mangled::_7_android_8_hardware_5_radio_5_modem_15_RadioCapability) -> binder::Result<()>;
  async fn r#setRadioPowerResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#getImeiResponse<'a, 'l1, 'l2, >(&'a self, _arg_responseInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_imeiInfo: Option<&'l2 crate::mangled::_7_android_8_hardware_5_radio_5_modem_8_ImeiInfo>) -> binder::Result<()>;
}
impl BnRadioModemResponse {
  /// Create a new async binder service.
  pub fn new_async_binder<T, R>(inner: T, rt: R, features: binder::BinderFeatures) -> binder::Strong<dyn IRadioModemResponse>
  where
    T: IRadioModemResponseAsyncServer + binder::Interface + Send + Sync + 'static,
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
    impl<T, R> IRadioModemResponse for Wrapper<T, R>
    where
      T: IRadioModemResponseAsyncServer + Send + Sync + 'static,
      R: binder::binder_impl::BinderAsyncRuntime + Send + Sync + 'static,
    {
      fn r#acknowledgeRequest<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#acknowledgeRequest(_arg_serial))
      }
      fn r#enableModemResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#enableModemResponse(_arg_info))
      }
      fn r#getBasebandVersionResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_version: &'l2 str) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getBasebandVersionResponse(_arg_info, _arg_version))
      }
      fn r#getDeviceIdentityResponse<'a, 'l1, 'l2, 'l3, 'l4, 'l5, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_imei: &'l2 str, _arg_imeisv: &'l3 str, _arg_esn: &'l4 str, _arg_meid: &'l5 str) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getDeviceIdentityResponse(_arg_info, _arg_imei, _arg_imeisv, _arg_esn, _arg_meid))
      }
      fn r#getHardwareConfigResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_config: &'l2 [crate::mangled::_7_android_8_hardware_5_radio_5_modem_14_HardwareConfig]) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getHardwareConfigResponse(_arg_info, _arg_config))
      }
      fn r#getModemActivityInfoResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_activityInfo: &'l2 crate::mangled::_7_android_8_hardware_5_radio_5_modem_17_ActivityStatsInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getModemActivityInfoResponse(_arg_info, _arg_activityInfo))
      }
      fn r#getModemStackStatusResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isEnabled: bool) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getModemStackStatusResponse(_arg_info, _arg_isEnabled))
      }
      fn r#getRadioCapabilityResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_rc: &'l2 crate::mangled::_7_android_8_hardware_5_radio_5_modem_15_RadioCapability) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getRadioCapabilityResponse(_arg_info, _arg_rc))
      }
      fn r#nvReadItemResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &'l2 str) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#nvReadItemResponse(_arg_info, _arg_result))
      }
      fn r#nvResetConfigResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#nvResetConfigResponse(_arg_info))
      }
      fn r#nvWriteCdmaPrlResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#nvWriteCdmaPrlResponse(_arg_info))
      }
      fn r#nvWriteItemResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#nvWriteItemResponse(_arg_info))
      }
      fn r#requestShutdownResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#requestShutdownResponse(_arg_info))
      }
      fn r#sendDeviceStateResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#sendDeviceStateResponse(_arg_info))
      }
      fn r#setRadioCapabilityResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_rc: &'l2 crate::mangled::_7_android_8_hardware_5_radio_5_modem_15_RadioCapability) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setRadioCapabilityResponse(_arg_info, _arg_rc))
      }
      fn r#setRadioPowerResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setRadioPowerResponse(_arg_info))
      }
      fn r#getImeiResponse<'a, 'l1, 'l2, >(&'a self, _arg_responseInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_imeiInfo: Option<&'l2 crate::mangled::_7_android_8_hardware_5_radio_5_modem_8_ImeiInfo>) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getImeiResponse(_arg_responseInfo, _arg_imeiInfo))
      }
      fn try_as_async_server(&self) -> Option<&(dyn IRadioModemResponseAsyncServer + Send + Sync)> {
        Some(&self._inner)
      }
    }
    let wrapped = Wrapper { _inner: inner, _rt: rt };
    Self::new_binder(wrapped, features)
  }
  pub fn try_into_local_async<P: binder::BinderAsyncPool + 'static>(_native: binder::binder_impl::Binder<Self>) -> Option<binder::Strong<dyn IRadioModemResponseAsync<P>>> {
    struct Wrapper {
      _native: binder::binder_impl::Binder<BnRadioModemResponse>
    }
    impl binder::Interface for Wrapper {}
    impl<P: binder::BinderAsyncPool> IRadioModemResponseAsync<P> for Wrapper {
      fn r#acknowledgeRequest<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#acknowledgeRequest(_arg_serial))
      }
      fn r#enableModemResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#enableModemResponse(_arg_info))
      }
      fn r#getBasebandVersionResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_version: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getBasebandVersionResponse(_arg_info, _arg_version))
      }
      fn r#getDeviceIdentityResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_imei: &'a str, _arg_imeisv: &'a str, _arg_esn: &'a str, _arg_meid: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getDeviceIdentityResponse(_arg_info, _arg_imei, _arg_imeisv, _arg_esn, _arg_meid))
      }
      fn r#getHardwareConfigResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_config: &'a [crate::mangled::_7_android_8_hardware_5_radio_5_modem_14_HardwareConfig]) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getHardwareConfigResponse(_arg_info, _arg_config))
      }
      fn r#getModemActivityInfoResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_activityInfo: &'a crate::mangled::_7_android_8_hardware_5_radio_5_modem_17_ActivityStatsInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getModemActivityInfoResponse(_arg_info, _arg_activityInfo))
      }
      fn r#getModemStackStatusResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isEnabled: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getModemStackStatusResponse(_arg_info, _arg_isEnabled))
      }
      fn r#getRadioCapabilityResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_rc: &'a crate::mangled::_7_android_8_hardware_5_radio_5_modem_15_RadioCapability) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getRadioCapabilityResponse(_arg_info, _arg_rc))
      }
      fn r#nvReadItemResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#nvReadItemResponse(_arg_info, _arg_result))
      }
      fn r#nvResetConfigResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#nvResetConfigResponse(_arg_info))
      }
      fn r#nvWriteCdmaPrlResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#nvWriteCdmaPrlResponse(_arg_info))
      }
      fn r#nvWriteItemResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#nvWriteItemResponse(_arg_info))
      }
      fn r#requestShutdownResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#requestShutdownResponse(_arg_info))
      }
      fn r#sendDeviceStateResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#sendDeviceStateResponse(_arg_info))
      }
      fn r#setRadioCapabilityResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_rc: &'a crate::mangled::_7_android_8_hardware_5_radio_5_modem_15_RadioCapability) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setRadioCapabilityResponse(_arg_info, _arg_rc))
      }
      fn r#setRadioPowerResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setRadioPowerResponse(_arg_info))
      }
      fn r#getImeiResponse<'a, >(&'a self, _arg_responseInfo: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_imeiInfo: Option<&'a crate::mangled::_7_android_8_hardware_5_radio_5_modem_8_ImeiInfo>) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getImeiResponse(_arg_responseInfo, _arg_imeiInfo))
      }
    }
    if _native.try_as_async_server().is_some() {
      Some(binder::Strong::new(Box::new(Wrapper { _native }) as Box<dyn IRadioModemResponseAsync<P>>))
    } else {
      None
    }
  }
}
pub mod transactions {
  pub const r#acknowledgeRequest: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 0;
  pub const r#enableModemResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 1;
  pub const r#getBasebandVersionResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 2;
  pub const r#getDeviceIdentityResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 3;
  pub const r#getHardwareConfigResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 4;
  pub const r#getModemActivityInfoResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 5;
  pub const r#getModemStackStatusResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 6;
  pub const r#getRadioCapabilityResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 7;
  pub const r#nvReadItemResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 8;
  pub const r#nvResetConfigResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 9;
  pub const r#nvWriteCdmaPrlResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 10;
  pub const r#nvWriteItemResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 11;
  pub const r#requestShutdownResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 12;
  pub const r#sendDeviceStateResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 13;
  pub const r#setRadioCapabilityResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 14;
  pub const r#setRadioPowerResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 15;
  pub const r#getImeiResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 16;
  pub const r#getInterfaceVersion: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 16777214;
}
pub const VERSION: i32 = 3;
impl BpRadioModemResponse {
  fn build_parcel_acknowledgeRequest(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_acknowledgeRequest(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_enableModemResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_enableModemResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getBasebandVersionResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_version: &str) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(_arg_version)?;
    Ok(aidl_data)
  }
  fn read_response_getBasebandVersionResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_version: &str, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getDeviceIdentityResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_imei: &str, _arg_imeisv: &str, _arg_esn: &str, _arg_meid: &str) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(_arg_imei)?;
    aidl_data.write(_arg_imeisv)?;
    aidl_data.write(_arg_esn)?;
    aidl_data.write(_arg_meid)?;
    Ok(aidl_data)
  }
  fn read_response_getDeviceIdentityResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_imei: &str, _arg_imeisv: &str, _arg_esn: &str, _arg_meid: &str, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getHardwareConfigResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_config: &[crate::mangled::_7_android_8_hardware_5_radio_5_modem_14_HardwareConfig]) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(_arg_config)?;
    Ok(aidl_data)
  }
  fn read_response_getHardwareConfigResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_config: &[crate::mangled::_7_android_8_hardware_5_radio_5_modem_14_HardwareConfig], _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getModemActivityInfoResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_activityInfo: &crate::mangled::_7_android_8_hardware_5_radio_5_modem_17_ActivityStatsInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(_arg_activityInfo)?;
    Ok(aidl_data)
  }
  fn read_response_getModemActivityInfoResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_activityInfo: &crate::mangled::_7_android_8_hardware_5_radio_5_modem_17_ActivityStatsInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getModemStackStatusResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isEnabled: bool) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(&_arg_isEnabled)?;
    Ok(aidl_data)
  }
  fn read_response_getModemStackStatusResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isEnabled: bool, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getRadioCapabilityResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_rc: &crate::mangled::_7_android_8_hardware_5_radio_5_modem_15_RadioCapability) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(_arg_rc)?;
    Ok(aidl_data)
  }
  fn read_response_getRadioCapabilityResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_rc: &crate::mangled::_7_android_8_hardware_5_radio_5_modem_15_RadioCapability, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_nvReadItemResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &str) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(_arg_result)?;
    Ok(aidl_data)
  }
  fn read_response_nvReadItemResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &str, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_nvResetConfigResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_nvResetConfigResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_nvWriteCdmaPrlResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_nvWriteCdmaPrlResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_nvWriteItemResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_nvWriteItemResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_requestShutdownResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_requestShutdownResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_sendDeviceStateResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_sendDeviceStateResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setRadioCapabilityResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_rc: &crate::mangled::_7_android_8_hardware_5_radio_5_modem_15_RadioCapability) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(_arg_rc)?;
    Ok(aidl_data)
  }
  fn read_response_setRadioCapabilityResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_rc: &crate::mangled::_7_android_8_hardware_5_radio_5_modem_15_RadioCapability, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setRadioPowerResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_setRadioPowerResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getImeiResponse(&self, _arg_responseInfo: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_imeiInfo: Option<&crate::mangled::_7_android_8_hardware_5_radio_5_modem_8_ImeiInfo>) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_responseInfo)?;
    aidl_data.write(&_arg_imeiInfo)?;
    Ok(aidl_data)
  }
  fn read_response_getImeiResponse(&self, _arg_responseInfo: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_imeiInfo: Option<&crate::mangled::_7_android_8_hardware_5_radio_5_modem_8_ImeiInfo>, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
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
impl IRadioModemResponse for BpRadioModemResponse {
  fn r#acknowledgeRequest<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_acknowledgeRequest(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#acknowledgeRequest, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_acknowledgeRequest(_arg_serial, _aidl_reply)
  }
  fn r#enableModemResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_enableModemResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#enableModemResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_enableModemResponse(_arg_info, _aidl_reply)
  }
  fn r#getBasebandVersionResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_version: &'l2 str) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getBasebandVersionResponse(_arg_info, _arg_version)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getBasebandVersionResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getBasebandVersionResponse(_arg_info, _arg_version, _aidl_reply)
  }
  fn r#getDeviceIdentityResponse<'a, 'l1, 'l2, 'l3, 'l4, 'l5, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_imei: &'l2 str, _arg_imeisv: &'l3 str, _arg_esn: &'l4 str, _arg_meid: &'l5 str) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getDeviceIdentityResponse(_arg_info, _arg_imei, _arg_imeisv, _arg_esn, _arg_meid)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getDeviceIdentityResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getDeviceIdentityResponse(_arg_info, _arg_imei, _arg_imeisv, _arg_esn, _arg_meid, _aidl_reply)
  }
  fn r#getHardwareConfigResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_config: &'l2 [crate::mangled::_7_android_8_hardware_5_radio_5_modem_14_HardwareConfig]) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getHardwareConfigResponse(_arg_info, _arg_config)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getHardwareConfigResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getHardwareConfigResponse(_arg_info, _arg_config, _aidl_reply)
  }
  fn r#getModemActivityInfoResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_activityInfo: &'l2 crate::mangled::_7_android_8_hardware_5_radio_5_modem_17_ActivityStatsInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getModemActivityInfoResponse(_arg_info, _arg_activityInfo)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getModemActivityInfoResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getModemActivityInfoResponse(_arg_info, _arg_activityInfo, _aidl_reply)
  }
  fn r#getModemStackStatusResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isEnabled: bool) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getModemStackStatusResponse(_arg_info, _arg_isEnabled)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getModemStackStatusResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getModemStackStatusResponse(_arg_info, _arg_isEnabled, _aidl_reply)
  }
  fn r#getRadioCapabilityResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_rc: &'l2 crate::mangled::_7_android_8_hardware_5_radio_5_modem_15_RadioCapability) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getRadioCapabilityResponse(_arg_info, _arg_rc)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getRadioCapabilityResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getRadioCapabilityResponse(_arg_info, _arg_rc, _aidl_reply)
  }
  fn r#nvReadItemResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &'l2 str) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_nvReadItemResponse(_arg_info, _arg_result)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#nvReadItemResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_nvReadItemResponse(_arg_info, _arg_result, _aidl_reply)
  }
  fn r#nvResetConfigResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_nvResetConfigResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#nvResetConfigResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_nvResetConfigResponse(_arg_info, _aidl_reply)
  }
  fn r#nvWriteCdmaPrlResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_nvWriteCdmaPrlResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#nvWriteCdmaPrlResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_nvWriteCdmaPrlResponse(_arg_info, _aidl_reply)
  }
  fn r#nvWriteItemResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_nvWriteItemResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#nvWriteItemResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_nvWriteItemResponse(_arg_info, _aidl_reply)
  }
  fn r#requestShutdownResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_requestShutdownResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#requestShutdownResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_requestShutdownResponse(_arg_info, _aidl_reply)
  }
  fn r#sendDeviceStateResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_sendDeviceStateResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#sendDeviceStateResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_sendDeviceStateResponse(_arg_info, _aidl_reply)
  }
  fn r#setRadioCapabilityResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_rc: &'l2 crate::mangled::_7_android_8_hardware_5_radio_5_modem_15_RadioCapability) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setRadioCapabilityResponse(_arg_info, _arg_rc)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setRadioCapabilityResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setRadioCapabilityResponse(_arg_info, _arg_rc, _aidl_reply)
  }
  fn r#setRadioPowerResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setRadioPowerResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setRadioPowerResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setRadioPowerResponse(_arg_info, _aidl_reply)
  }
  fn r#getImeiResponse<'a, 'l1, 'l2, >(&'a self, _arg_responseInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_imeiInfo: Option<&'l2 crate::mangled::_7_android_8_hardware_5_radio_5_modem_8_ImeiInfo>) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getImeiResponse(_arg_responseInfo, _arg_imeiInfo)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getImeiResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getImeiResponse(_arg_responseInfo, _arg_imeiInfo, _aidl_reply)
  }
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> {
    let _aidl_version = self.cached_version.load(core::sync::atomic::Ordering::Relaxed);
    if _aidl_version != -1 { return Ok(_aidl_version); }
    let _aidl_data = self.build_parcel_getInterfaceVersion()?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getInterfaceVersion, _aidl_data, FLAG_PRIVATE_LOCAL);
    self.read_response_getInterfaceVersion(_aidl_reply)
  }
}
impl<P: binder::BinderAsyncPool> IRadioModemResponseAsync<P> for BpRadioModemResponse {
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
  fn r#enableModemResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_enableModemResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#enableModemResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_enableModemResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#getBasebandVersionResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_version: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getBasebandVersionResponse(_arg_info, _arg_version) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getBasebandVersionResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getBasebandVersionResponse(_arg_info, _arg_version, _aidl_reply)
      }
    )
  }
  fn r#getDeviceIdentityResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_imei: &'a str, _arg_imeisv: &'a str, _arg_esn: &'a str, _arg_meid: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getDeviceIdentityResponse(_arg_info, _arg_imei, _arg_imeisv, _arg_esn, _arg_meid) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getDeviceIdentityResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getDeviceIdentityResponse(_arg_info, _arg_imei, _arg_imeisv, _arg_esn, _arg_meid, _aidl_reply)
      }
    )
  }
  fn r#getHardwareConfigResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_config: &'a [crate::mangled::_7_android_8_hardware_5_radio_5_modem_14_HardwareConfig]) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getHardwareConfigResponse(_arg_info, _arg_config) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getHardwareConfigResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getHardwareConfigResponse(_arg_info, _arg_config, _aidl_reply)
      }
    )
  }
  fn r#getModemActivityInfoResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_activityInfo: &'a crate::mangled::_7_android_8_hardware_5_radio_5_modem_17_ActivityStatsInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getModemActivityInfoResponse(_arg_info, _arg_activityInfo) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getModemActivityInfoResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getModemActivityInfoResponse(_arg_info, _arg_activityInfo, _aidl_reply)
      }
    )
  }
  fn r#getModemStackStatusResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isEnabled: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getModemStackStatusResponse(_arg_info, _arg_isEnabled) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getModemStackStatusResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getModemStackStatusResponse(_arg_info, _arg_isEnabled, _aidl_reply)
      }
    )
  }
  fn r#getRadioCapabilityResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_rc: &'a crate::mangled::_7_android_8_hardware_5_radio_5_modem_15_RadioCapability) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getRadioCapabilityResponse(_arg_info, _arg_rc) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getRadioCapabilityResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getRadioCapabilityResponse(_arg_info, _arg_rc, _aidl_reply)
      }
    )
  }
  fn r#nvReadItemResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_nvReadItemResponse(_arg_info, _arg_result) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#nvReadItemResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_nvReadItemResponse(_arg_info, _arg_result, _aidl_reply)
      }
    )
  }
  fn r#nvResetConfigResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_nvResetConfigResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#nvResetConfigResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_nvResetConfigResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#nvWriteCdmaPrlResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_nvWriteCdmaPrlResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#nvWriteCdmaPrlResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_nvWriteCdmaPrlResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#nvWriteItemResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_nvWriteItemResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#nvWriteItemResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_nvWriteItemResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#requestShutdownResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_requestShutdownResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#requestShutdownResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_requestShutdownResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#sendDeviceStateResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_sendDeviceStateResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#sendDeviceStateResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_sendDeviceStateResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#setRadioCapabilityResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_rc: &'a crate::mangled::_7_android_8_hardware_5_radio_5_modem_15_RadioCapability) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setRadioCapabilityResponse(_arg_info, _arg_rc) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setRadioCapabilityResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setRadioCapabilityResponse(_arg_info, _arg_rc, _aidl_reply)
      }
    )
  }
  fn r#setRadioPowerResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setRadioPowerResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setRadioPowerResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setRadioPowerResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#getImeiResponse<'a, >(&'a self, _arg_responseInfo: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_imeiInfo: Option<&'a crate::mangled::_7_android_8_hardware_5_radio_5_modem_8_ImeiInfo>) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getImeiResponse(_arg_responseInfo, _arg_imeiInfo) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getImeiResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getImeiResponse(_arg_responseInfo, _arg_imeiInfo, _aidl_reply)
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
impl IRadioModemResponse for binder::binder_impl::Binder<BnRadioModemResponse> {
  fn r#acknowledgeRequest<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#acknowledgeRequest(_arg_serial) }
  fn r#enableModemResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#enableModemResponse(_arg_info) }
  fn r#getBasebandVersionResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_version: &'l2 str) -> binder::Result<()> { self.0.r#getBasebandVersionResponse(_arg_info, _arg_version) }
  fn r#getDeviceIdentityResponse<'a, 'l1, 'l2, 'l3, 'l4, 'l5, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_imei: &'l2 str, _arg_imeisv: &'l3 str, _arg_esn: &'l4 str, _arg_meid: &'l5 str) -> binder::Result<()> { self.0.r#getDeviceIdentityResponse(_arg_info, _arg_imei, _arg_imeisv, _arg_esn, _arg_meid) }
  fn r#getHardwareConfigResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_config: &'l2 [crate::mangled::_7_android_8_hardware_5_radio_5_modem_14_HardwareConfig]) -> binder::Result<()> { self.0.r#getHardwareConfigResponse(_arg_info, _arg_config) }
  fn r#getModemActivityInfoResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_activityInfo: &'l2 crate::mangled::_7_android_8_hardware_5_radio_5_modem_17_ActivityStatsInfo) -> binder::Result<()> { self.0.r#getModemActivityInfoResponse(_arg_info, _arg_activityInfo) }
  fn r#getModemStackStatusResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_isEnabled: bool) -> binder::Result<()> { self.0.r#getModemStackStatusResponse(_arg_info, _arg_isEnabled) }
  fn r#getRadioCapabilityResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_rc: &'l2 crate::mangled::_7_android_8_hardware_5_radio_5_modem_15_RadioCapability) -> binder::Result<()> { self.0.r#getRadioCapabilityResponse(_arg_info, _arg_rc) }
  fn r#nvReadItemResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &'l2 str) -> binder::Result<()> { self.0.r#nvReadItemResponse(_arg_info, _arg_result) }
  fn r#nvResetConfigResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#nvResetConfigResponse(_arg_info) }
  fn r#nvWriteCdmaPrlResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#nvWriteCdmaPrlResponse(_arg_info) }
  fn r#nvWriteItemResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#nvWriteItemResponse(_arg_info) }
  fn r#requestShutdownResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#requestShutdownResponse(_arg_info) }
  fn r#sendDeviceStateResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#sendDeviceStateResponse(_arg_info) }
  fn r#setRadioCapabilityResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_rc: &'l2 crate::mangled::_7_android_8_hardware_5_radio_5_modem_15_RadioCapability) -> binder::Result<()> { self.0.r#setRadioCapabilityResponse(_arg_info, _arg_rc) }
  fn r#setRadioPowerResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#setRadioPowerResponse(_arg_info) }
  fn r#getImeiResponse<'a, 'l1, 'l2, >(&'a self, _arg_responseInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_imeiInfo: Option<&'l2 crate::mangled::_7_android_8_hardware_5_radio_5_modem_8_ImeiInfo>) -> binder::Result<()> { self.0.r#getImeiResponse(_arg_responseInfo, _arg_imeiInfo) }
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> { self.0.r#getInterfaceVersion() }
}
fn on_transact(_aidl_service: &dyn IRadioModemResponse, _aidl_code: binder::binder_impl::TransactionCode, _aidl_data: &binder::binder_impl::BorrowedParcel<'_>, _aidl_reply: &mut binder::binder_impl::BorrowedParcel<'_>) -> core::result::Result<(), binder::StatusCode> {
  match _aidl_code {
    transactions::r#acknowledgeRequest => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#acknowledgeRequest(_arg_serial);
      Ok(())
    }
    transactions::r#enableModemResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#enableModemResponse(&_arg_info);
      Ok(())
    }
    transactions::r#getBasebandVersionResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_version: alloc::string::String = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getBasebandVersionResponse(&_arg_info, &_arg_version);
      Ok(())
    }
    transactions::r#getDeviceIdentityResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_imei: alloc::string::String = _aidl_data.read()?;
      let _arg_imeisv: alloc::string::String = _aidl_data.read()?;
      let _arg_esn: alloc::string::String = _aidl_data.read()?;
      let _arg_meid: alloc::string::String = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getDeviceIdentityResponse(&_arg_info, &_arg_imei, &_arg_imeisv, &_arg_esn, &_arg_meid);
      Ok(())
    }
    transactions::r#getHardwareConfigResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_config: alloc::vec::Vec<crate::mangled::_7_android_8_hardware_5_radio_5_modem_14_HardwareConfig> = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getHardwareConfigResponse(&_arg_info, &_arg_config);
      Ok(())
    }
    transactions::r#getModemActivityInfoResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_activityInfo: crate::mangled::_7_android_8_hardware_5_radio_5_modem_17_ActivityStatsInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getModemActivityInfoResponse(&_arg_info, &_arg_activityInfo);
      Ok(())
    }
    transactions::r#getModemStackStatusResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_isEnabled: bool = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getModemStackStatusResponse(&_arg_info, _arg_isEnabled);
      Ok(())
    }
    transactions::r#getRadioCapabilityResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_rc: crate::mangled::_7_android_8_hardware_5_radio_5_modem_15_RadioCapability = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getRadioCapabilityResponse(&_arg_info, &_arg_rc);
      Ok(())
    }
    transactions::r#nvReadItemResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_result: alloc::string::String = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#nvReadItemResponse(&_arg_info, &_arg_result);
      Ok(())
    }
    transactions::r#nvResetConfigResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#nvResetConfigResponse(&_arg_info);
      Ok(())
    }
    transactions::r#nvWriteCdmaPrlResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#nvWriteCdmaPrlResponse(&_arg_info);
      Ok(())
    }
    transactions::r#nvWriteItemResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#nvWriteItemResponse(&_arg_info);
      Ok(())
    }
    transactions::r#requestShutdownResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#requestShutdownResponse(&_arg_info);
      Ok(())
    }
    transactions::r#sendDeviceStateResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#sendDeviceStateResponse(&_arg_info);
      Ok(())
    }
    transactions::r#setRadioCapabilityResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_rc: crate::mangled::_7_android_8_hardware_5_radio_5_modem_15_RadioCapability = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setRadioCapabilityResponse(&_arg_info, &_arg_rc);
      Ok(())
    }
    transactions::r#setRadioPowerResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setRadioPowerResponse(&_arg_info);
      Ok(())
    }
    transactions::r#getImeiResponse => {
      let _arg_responseInfo: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_imeiInfo: Option<crate::mangled::_7_android_8_hardware_5_radio_5_modem_8_ImeiInfo> = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getImeiResponse(&_arg_responseInfo, _arg_imeiInfo.as_ref());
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
 pub use super::r#IRadioModemResponse as _7_android_8_hardware_5_radio_5_modem_19_IRadioModemResponse;
}
