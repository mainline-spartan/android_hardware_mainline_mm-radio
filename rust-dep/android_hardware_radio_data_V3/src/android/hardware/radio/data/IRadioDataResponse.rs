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
  IRadioDataResponse["android.hardware.radio.data.IRadioDataResponse"] {
    native: BnRadioDataResponse(on_transact),
    proxy: BpRadioDataResponse {
      cached_version: core::sync::atomic::AtomicI32 = core::sync::atomic::AtomicI32::new(-1)
    },
    async: IRadioDataResponseAsync(try_into_local_async),
    stability: binder::binder_impl::Stability::Vintf,
  }
}
pub trait IRadioDataResponse: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.data.IRadioDataResponse" }
  fn r#acknowledgeRequest<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#allocatePduSessionIdResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_id: i32) -> binder::Result<()>;
  fn r#cancelHandoverResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#deactivateDataCallResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#getDataCallListResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_dcResponse: &'l2 [crate::mangled::_7_android_8_hardware_5_radio_4_data_19_SetupDataCallResult]) -> binder::Result<()>;
  fn r#getSlicingConfigResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_slicingConfig: &'l2 crate::mangled::_7_android_8_hardware_5_radio_4_data_13_SlicingConfig) -> binder::Result<()>;
  fn r#releasePduSessionIdResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#setDataAllowedResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#setDataProfileResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#setDataThrottlingResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#setInitialAttachApnResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#setupDataCallResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_dcResponse: &'l2 crate::mangled::_7_android_8_hardware_5_radio_4_data_19_SetupDataCallResult) -> binder::Result<()>;
  fn r#startHandoverResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#startKeepaliveResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_status: &'l2 crate::mangled::_7_android_8_hardware_5_radio_4_data_15_KeepaliveStatus) -> binder::Result<()>;
  fn r#stopKeepaliveResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> {
    Ok(VERSION)
  }
  fn try_as_async_server<'a>(&'a self) -> Option<&'a (dyn IRadioDataResponseAsyncServer + Send + Sync)> {
    None
  }
}
pub trait IRadioDataResponseAsync<P>: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.data.IRadioDataResponse" }
  fn r#acknowledgeRequest<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#allocatePduSessionIdResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_id: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#cancelHandoverResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#deactivateDataCallResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getDataCallListResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_dcResponse: &'a [crate::mangled::_7_android_8_hardware_5_radio_4_data_19_SetupDataCallResult]) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getSlicingConfigResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_slicingConfig: &'a crate::mangled::_7_android_8_hardware_5_radio_4_data_13_SlicingConfig) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#releasePduSessionIdResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setDataAllowedResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setDataProfileResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setDataThrottlingResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setInitialAttachApnResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setupDataCallResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_dcResponse: &'a crate::mangled::_7_android_8_hardware_5_radio_4_data_19_SetupDataCallResult) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#startHandoverResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#startKeepaliveResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_status: &'a crate::mangled::_7_android_8_hardware_5_radio_4_data_15_KeepaliveStatus) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#stopKeepaliveResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::BoxFuture<'a, binder::Result<i32>> {
    Box::pin(async move { Ok(VERSION) })
  }
}
#[::async_trait::async_trait]
pub trait IRadioDataResponseAsyncServer: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.data.IRadioDataResponse" }
  async fn r#acknowledgeRequest<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#allocatePduSessionIdResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_id: i32) -> binder::Result<()>;
  async fn r#cancelHandoverResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#deactivateDataCallResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#getDataCallListResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_dcResponse: &'l2 [crate::mangled::_7_android_8_hardware_5_radio_4_data_19_SetupDataCallResult]) -> binder::Result<()>;
  async fn r#getSlicingConfigResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_slicingConfig: &'l2 crate::mangled::_7_android_8_hardware_5_radio_4_data_13_SlicingConfig) -> binder::Result<()>;
  async fn r#releasePduSessionIdResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#setDataAllowedResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#setDataProfileResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#setDataThrottlingResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#setInitialAttachApnResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#setupDataCallResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_dcResponse: &'l2 crate::mangled::_7_android_8_hardware_5_radio_4_data_19_SetupDataCallResult) -> binder::Result<()>;
  async fn r#startHandoverResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#startKeepaliveResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_status: &'l2 crate::mangled::_7_android_8_hardware_5_radio_4_data_15_KeepaliveStatus) -> binder::Result<()>;
  async fn r#stopKeepaliveResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
}
impl BnRadioDataResponse {
  /// Create a new async binder service.
  pub fn new_async_binder<T, R>(inner: T, rt: R, features: binder::BinderFeatures) -> binder::Strong<dyn IRadioDataResponse>
  where
    T: IRadioDataResponseAsyncServer + binder::Interface + Send + Sync + 'static,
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
    impl<T, R> IRadioDataResponse for Wrapper<T, R>
    where
      T: IRadioDataResponseAsyncServer + Send + Sync + 'static,
      R: binder::binder_impl::BinderAsyncRuntime + Send + Sync + 'static,
    {
      fn r#acknowledgeRequest<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#acknowledgeRequest(_arg_serial))
      }
      fn r#allocatePduSessionIdResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_id: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#allocatePduSessionIdResponse(_arg_info, _arg_id))
      }
      fn r#cancelHandoverResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#cancelHandoverResponse(_arg_info))
      }
      fn r#deactivateDataCallResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#deactivateDataCallResponse(_arg_info))
      }
      fn r#getDataCallListResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_dcResponse: &'l2 [crate::mangled::_7_android_8_hardware_5_radio_4_data_19_SetupDataCallResult]) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getDataCallListResponse(_arg_info, _arg_dcResponse))
      }
      fn r#getSlicingConfigResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_slicingConfig: &'l2 crate::mangled::_7_android_8_hardware_5_radio_4_data_13_SlicingConfig) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getSlicingConfigResponse(_arg_info, _arg_slicingConfig))
      }
      fn r#releasePduSessionIdResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#releasePduSessionIdResponse(_arg_info))
      }
      fn r#setDataAllowedResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setDataAllowedResponse(_arg_info))
      }
      fn r#setDataProfileResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setDataProfileResponse(_arg_info))
      }
      fn r#setDataThrottlingResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setDataThrottlingResponse(_arg_info))
      }
      fn r#setInitialAttachApnResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setInitialAttachApnResponse(_arg_info))
      }
      fn r#setupDataCallResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_dcResponse: &'l2 crate::mangled::_7_android_8_hardware_5_radio_4_data_19_SetupDataCallResult) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setupDataCallResponse(_arg_info, _arg_dcResponse))
      }
      fn r#startHandoverResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#startHandoverResponse(_arg_info))
      }
      fn r#startKeepaliveResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_status: &'l2 crate::mangled::_7_android_8_hardware_5_radio_4_data_15_KeepaliveStatus) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#startKeepaliveResponse(_arg_info, _arg_status))
      }
      fn r#stopKeepaliveResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#stopKeepaliveResponse(_arg_info))
      }
      fn try_as_async_server(&self) -> Option<&(dyn IRadioDataResponseAsyncServer + Send + Sync)> {
        Some(&self._inner)
      }
    }
    let wrapped = Wrapper { _inner: inner, _rt: rt };
    Self::new_binder(wrapped, features)
  }
  pub fn try_into_local_async<P: binder::BinderAsyncPool + 'static>(_native: binder::binder_impl::Binder<Self>) -> Option<binder::Strong<dyn IRadioDataResponseAsync<P>>> {
    struct Wrapper {
      _native: binder::binder_impl::Binder<BnRadioDataResponse>
    }
    impl binder::Interface for Wrapper {}
    impl<P: binder::BinderAsyncPool> IRadioDataResponseAsync<P> for Wrapper {
      fn r#acknowledgeRequest<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#acknowledgeRequest(_arg_serial))
      }
      fn r#allocatePduSessionIdResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_id: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#allocatePduSessionIdResponse(_arg_info, _arg_id))
      }
      fn r#cancelHandoverResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#cancelHandoverResponse(_arg_info))
      }
      fn r#deactivateDataCallResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#deactivateDataCallResponse(_arg_info))
      }
      fn r#getDataCallListResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_dcResponse: &'a [crate::mangled::_7_android_8_hardware_5_radio_4_data_19_SetupDataCallResult]) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getDataCallListResponse(_arg_info, _arg_dcResponse))
      }
      fn r#getSlicingConfigResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_slicingConfig: &'a crate::mangled::_7_android_8_hardware_5_radio_4_data_13_SlicingConfig) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getSlicingConfigResponse(_arg_info, _arg_slicingConfig))
      }
      fn r#releasePduSessionIdResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#releasePduSessionIdResponse(_arg_info))
      }
      fn r#setDataAllowedResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setDataAllowedResponse(_arg_info))
      }
      fn r#setDataProfileResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setDataProfileResponse(_arg_info))
      }
      fn r#setDataThrottlingResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setDataThrottlingResponse(_arg_info))
      }
      fn r#setInitialAttachApnResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setInitialAttachApnResponse(_arg_info))
      }
      fn r#setupDataCallResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_dcResponse: &'a crate::mangled::_7_android_8_hardware_5_radio_4_data_19_SetupDataCallResult) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setupDataCallResponse(_arg_info, _arg_dcResponse))
      }
      fn r#startHandoverResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#startHandoverResponse(_arg_info))
      }
      fn r#startKeepaliveResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_status: &'a crate::mangled::_7_android_8_hardware_5_radio_4_data_15_KeepaliveStatus) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#startKeepaliveResponse(_arg_info, _arg_status))
      }
      fn r#stopKeepaliveResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#stopKeepaliveResponse(_arg_info))
      }
    }
    if _native.try_as_async_server().is_some() {
      Some(binder::Strong::new(Box::new(Wrapper { _native }) as Box<dyn IRadioDataResponseAsync<P>>))
    } else {
      None
    }
  }
}
pub mod transactions {
  pub const r#acknowledgeRequest: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 0;
  pub const r#allocatePduSessionIdResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 1;
  pub const r#cancelHandoverResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 2;
  pub const r#deactivateDataCallResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 3;
  pub const r#getDataCallListResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 4;
  pub const r#getSlicingConfigResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 5;
  pub const r#releasePduSessionIdResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 6;
  pub const r#setDataAllowedResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 7;
  pub const r#setDataProfileResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 8;
  pub const r#setDataThrottlingResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 9;
  pub const r#setInitialAttachApnResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 10;
  pub const r#setupDataCallResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 11;
  pub const r#startHandoverResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 12;
  pub const r#startKeepaliveResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 13;
  pub const r#stopKeepaliveResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 14;
  pub const r#getInterfaceVersion: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 16777214;
}
pub const VERSION: i32 = 3;
impl BpRadioDataResponse {
  fn build_parcel_acknowledgeRequest(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_acknowledgeRequest(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_allocatePduSessionIdResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_id: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(&_arg_id)?;
    Ok(aidl_data)
  }
  fn read_response_allocatePduSessionIdResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_id: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_cancelHandoverResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_cancelHandoverResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_deactivateDataCallResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_deactivateDataCallResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getDataCallListResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_dcResponse: &[crate::mangled::_7_android_8_hardware_5_radio_4_data_19_SetupDataCallResult]) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(_arg_dcResponse)?;
    Ok(aidl_data)
  }
  fn read_response_getDataCallListResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_dcResponse: &[crate::mangled::_7_android_8_hardware_5_radio_4_data_19_SetupDataCallResult], _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getSlicingConfigResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_slicingConfig: &crate::mangled::_7_android_8_hardware_5_radio_4_data_13_SlicingConfig) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(_arg_slicingConfig)?;
    Ok(aidl_data)
  }
  fn read_response_getSlicingConfigResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_slicingConfig: &crate::mangled::_7_android_8_hardware_5_radio_4_data_13_SlicingConfig, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_releasePduSessionIdResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_releasePduSessionIdResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setDataAllowedResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_setDataAllowedResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setDataProfileResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_setDataProfileResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setDataThrottlingResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_setDataThrottlingResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setInitialAttachApnResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_setInitialAttachApnResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setupDataCallResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_dcResponse: &crate::mangled::_7_android_8_hardware_5_radio_4_data_19_SetupDataCallResult) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(_arg_dcResponse)?;
    Ok(aidl_data)
  }
  fn read_response_setupDataCallResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_dcResponse: &crate::mangled::_7_android_8_hardware_5_radio_4_data_19_SetupDataCallResult, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_startHandoverResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_startHandoverResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_startKeepaliveResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_status: &crate::mangled::_7_android_8_hardware_5_radio_4_data_15_KeepaliveStatus) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(_arg_status)?;
    Ok(aidl_data)
  }
  fn read_response_startKeepaliveResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_status: &crate::mangled::_7_android_8_hardware_5_radio_4_data_15_KeepaliveStatus, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_stopKeepaliveResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_stopKeepaliveResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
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
impl IRadioDataResponse for BpRadioDataResponse {
  fn r#acknowledgeRequest<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_acknowledgeRequest(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#acknowledgeRequest, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_acknowledgeRequest(_arg_serial, _aidl_reply)
  }
  fn r#allocatePduSessionIdResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_id: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_allocatePduSessionIdResponse(_arg_info, _arg_id)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#allocatePduSessionIdResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_allocatePduSessionIdResponse(_arg_info, _arg_id, _aidl_reply)
  }
  fn r#cancelHandoverResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_cancelHandoverResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#cancelHandoverResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_cancelHandoverResponse(_arg_info, _aidl_reply)
  }
  fn r#deactivateDataCallResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_deactivateDataCallResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#deactivateDataCallResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_deactivateDataCallResponse(_arg_info, _aidl_reply)
  }
  fn r#getDataCallListResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_dcResponse: &'l2 [crate::mangled::_7_android_8_hardware_5_radio_4_data_19_SetupDataCallResult]) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getDataCallListResponse(_arg_info, _arg_dcResponse)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getDataCallListResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getDataCallListResponse(_arg_info, _arg_dcResponse, _aidl_reply)
  }
  fn r#getSlicingConfigResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_slicingConfig: &'l2 crate::mangled::_7_android_8_hardware_5_radio_4_data_13_SlicingConfig) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getSlicingConfigResponse(_arg_info, _arg_slicingConfig)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getSlicingConfigResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getSlicingConfigResponse(_arg_info, _arg_slicingConfig, _aidl_reply)
  }
  fn r#releasePduSessionIdResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_releasePduSessionIdResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#releasePduSessionIdResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_releasePduSessionIdResponse(_arg_info, _aidl_reply)
  }
  fn r#setDataAllowedResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setDataAllowedResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setDataAllowedResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setDataAllowedResponse(_arg_info, _aidl_reply)
  }
  fn r#setDataProfileResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setDataProfileResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setDataProfileResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setDataProfileResponse(_arg_info, _aidl_reply)
  }
  fn r#setDataThrottlingResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setDataThrottlingResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setDataThrottlingResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setDataThrottlingResponse(_arg_info, _aidl_reply)
  }
  fn r#setInitialAttachApnResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setInitialAttachApnResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setInitialAttachApnResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setInitialAttachApnResponse(_arg_info, _aidl_reply)
  }
  fn r#setupDataCallResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_dcResponse: &'l2 crate::mangled::_7_android_8_hardware_5_radio_4_data_19_SetupDataCallResult) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setupDataCallResponse(_arg_info, _arg_dcResponse)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setupDataCallResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setupDataCallResponse(_arg_info, _arg_dcResponse, _aidl_reply)
  }
  fn r#startHandoverResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_startHandoverResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#startHandoverResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_startHandoverResponse(_arg_info, _aidl_reply)
  }
  fn r#startKeepaliveResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_status: &'l2 crate::mangled::_7_android_8_hardware_5_radio_4_data_15_KeepaliveStatus) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_startKeepaliveResponse(_arg_info, _arg_status)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#startKeepaliveResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_startKeepaliveResponse(_arg_info, _arg_status, _aidl_reply)
  }
  fn r#stopKeepaliveResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_stopKeepaliveResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#stopKeepaliveResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_stopKeepaliveResponse(_arg_info, _aidl_reply)
  }
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> {
    let _aidl_version = self.cached_version.load(core::sync::atomic::Ordering::Relaxed);
    if _aidl_version != -1 { return Ok(_aidl_version); }
    let _aidl_data = self.build_parcel_getInterfaceVersion()?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getInterfaceVersion, _aidl_data, FLAG_PRIVATE_LOCAL);
    self.read_response_getInterfaceVersion(_aidl_reply)
  }
}
impl<P: binder::BinderAsyncPool> IRadioDataResponseAsync<P> for BpRadioDataResponse {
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
  fn r#allocatePduSessionIdResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_id: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_allocatePduSessionIdResponse(_arg_info, _arg_id) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#allocatePduSessionIdResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_allocatePduSessionIdResponse(_arg_info, _arg_id, _aidl_reply)
      }
    )
  }
  fn r#cancelHandoverResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_cancelHandoverResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#cancelHandoverResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_cancelHandoverResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#deactivateDataCallResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_deactivateDataCallResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#deactivateDataCallResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_deactivateDataCallResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#getDataCallListResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_dcResponse: &'a [crate::mangled::_7_android_8_hardware_5_radio_4_data_19_SetupDataCallResult]) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getDataCallListResponse(_arg_info, _arg_dcResponse) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getDataCallListResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getDataCallListResponse(_arg_info, _arg_dcResponse, _aidl_reply)
      }
    )
  }
  fn r#getSlicingConfigResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_slicingConfig: &'a crate::mangled::_7_android_8_hardware_5_radio_4_data_13_SlicingConfig) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getSlicingConfigResponse(_arg_info, _arg_slicingConfig) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getSlicingConfigResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getSlicingConfigResponse(_arg_info, _arg_slicingConfig, _aidl_reply)
      }
    )
  }
  fn r#releasePduSessionIdResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_releasePduSessionIdResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#releasePduSessionIdResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_releasePduSessionIdResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#setDataAllowedResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setDataAllowedResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setDataAllowedResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setDataAllowedResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#setDataProfileResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setDataProfileResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setDataProfileResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setDataProfileResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#setDataThrottlingResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setDataThrottlingResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setDataThrottlingResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setDataThrottlingResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#setInitialAttachApnResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setInitialAttachApnResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setInitialAttachApnResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setInitialAttachApnResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#setupDataCallResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_dcResponse: &'a crate::mangled::_7_android_8_hardware_5_radio_4_data_19_SetupDataCallResult) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setupDataCallResponse(_arg_info, _arg_dcResponse) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setupDataCallResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setupDataCallResponse(_arg_info, _arg_dcResponse, _aidl_reply)
      }
    )
  }
  fn r#startHandoverResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_startHandoverResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#startHandoverResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_startHandoverResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#startKeepaliveResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_status: &'a crate::mangled::_7_android_8_hardware_5_radio_4_data_15_KeepaliveStatus) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_startKeepaliveResponse(_arg_info, _arg_status) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#startKeepaliveResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_startKeepaliveResponse(_arg_info, _arg_status, _aidl_reply)
      }
    )
  }
  fn r#stopKeepaliveResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_stopKeepaliveResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#stopKeepaliveResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_stopKeepaliveResponse(_arg_info, _aidl_reply)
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
impl IRadioDataResponse for binder::binder_impl::Binder<BnRadioDataResponse> {
  fn r#acknowledgeRequest<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#acknowledgeRequest(_arg_serial) }
  fn r#allocatePduSessionIdResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_id: i32) -> binder::Result<()> { self.0.r#allocatePduSessionIdResponse(_arg_info, _arg_id) }
  fn r#cancelHandoverResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#cancelHandoverResponse(_arg_info) }
  fn r#deactivateDataCallResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#deactivateDataCallResponse(_arg_info) }
  fn r#getDataCallListResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_dcResponse: &'l2 [crate::mangled::_7_android_8_hardware_5_radio_4_data_19_SetupDataCallResult]) -> binder::Result<()> { self.0.r#getDataCallListResponse(_arg_info, _arg_dcResponse) }
  fn r#getSlicingConfigResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_slicingConfig: &'l2 crate::mangled::_7_android_8_hardware_5_radio_4_data_13_SlicingConfig) -> binder::Result<()> { self.0.r#getSlicingConfigResponse(_arg_info, _arg_slicingConfig) }
  fn r#releasePduSessionIdResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#releasePduSessionIdResponse(_arg_info) }
  fn r#setDataAllowedResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#setDataAllowedResponse(_arg_info) }
  fn r#setDataProfileResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#setDataProfileResponse(_arg_info) }
  fn r#setDataThrottlingResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#setDataThrottlingResponse(_arg_info) }
  fn r#setInitialAttachApnResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#setInitialAttachApnResponse(_arg_info) }
  fn r#setupDataCallResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_dcResponse: &'l2 crate::mangled::_7_android_8_hardware_5_radio_4_data_19_SetupDataCallResult) -> binder::Result<()> { self.0.r#setupDataCallResponse(_arg_info, _arg_dcResponse) }
  fn r#startHandoverResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#startHandoverResponse(_arg_info) }
  fn r#startKeepaliveResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_status: &'l2 crate::mangled::_7_android_8_hardware_5_radio_4_data_15_KeepaliveStatus) -> binder::Result<()> { self.0.r#startKeepaliveResponse(_arg_info, _arg_status) }
  fn r#stopKeepaliveResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#stopKeepaliveResponse(_arg_info) }
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> { self.0.r#getInterfaceVersion() }
}
fn on_transact(_aidl_service: &dyn IRadioDataResponse, _aidl_code: binder::binder_impl::TransactionCode, _aidl_data: &binder::binder_impl::BorrowedParcel<'_>, _aidl_reply: &mut binder::binder_impl::BorrowedParcel<'_>) -> core::result::Result<(), binder::StatusCode> {
  match _aidl_code {
    transactions::r#acknowledgeRequest => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#acknowledgeRequest(_arg_serial);
      Ok(())
    }
    transactions::r#allocatePduSessionIdResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_id: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#allocatePduSessionIdResponse(&_arg_info, _arg_id);
      Ok(())
    }
    transactions::r#cancelHandoverResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#cancelHandoverResponse(&_arg_info);
      Ok(())
    }
    transactions::r#deactivateDataCallResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#deactivateDataCallResponse(&_arg_info);
      Ok(())
    }
    transactions::r#getDataCallListResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_dcResponse: alloc::vec::Vec<crate::mangled::_7_android_8_hardware_5_radio_4_data_19_SetupDataCallResult> = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getDataCallListResponse(&_arg_info, &_arg_dcResponse);
      Ok(())
    }
    transactions::r#getSlicingConfigResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_slicingConfig: crate::mangled::_7_android_8_hardware_5_radio_4_data_13_SlicingConfig = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getSlicingConfigResponse(&_arg_info, &_arg_slicingConfig);
      Ok(())
    }
    transactions::r#releasePduSessionIdResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#releasePduSessionIdResponse(&_arg_info);
      Ok(())
    }
    transactions::r#setDataAllowedResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setDataAllowedResponse(&_arg_info);
      Ok(())
    }
    transactions::r#setDataProfileResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setDataProfileResponse(&_arg_info);
      Ok(())
    }
    transactions::r#setDataThrottlingResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setDataThrottlingResponse(&_arg_info);
      Ok(())
    }
    transactions::r#setInitialAttachApnResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setInitialAttachApnResponse(&_arg_info);
      Ok(())
    }
    transactions::r#setupDataCallResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_dcResponse: crate::mangled::_7_android_8_hardware_5_radio_4_data_19_SetupDataCallResult = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setupDataCallResponse(&_arg_info, &_arg_dcResponse);
      Ok(())
    }
    transactions::r#startHandoverResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#startHandoverResponse(&_arg_info);
      Ok(())
    }
    transactions::r#startKeepaliveResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_status: crate::mangled::_7_android_8_hardware_5_radio_4_data_15_KeepaliveStatus = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#startKeepaliveResponse(&_arg_info, &_arg_status);
      Ok(())
    }
    transactions::r#stopKeepaliveResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#stopKeepaliveResponse(&_arg_info);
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
 pub use super::r#IRadioDataResponse as _7_android_8_hardware_5_radio_4_data_18_IRadioDataResponse;
}
