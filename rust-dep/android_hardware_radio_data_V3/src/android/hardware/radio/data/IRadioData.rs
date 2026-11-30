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
  IRadioData["android.hardware.radio.data.IRadioData"] {
    native: BnRadioData(on_transact),
    proxy: BpRadioData {
      cached_version: core::sync::atomic::AtomicI32 = core::sync::atomic::AtomicI32::new(-1)
    },
    async: IRadioDataAsync(try_into_local_async),
    stability: binder::binder_impl::Stability::Vintf,
  }
}
pub trait IRadioData: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.data.IRadioData" }
  fn r#allocatePduSessionId<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#cancelHandover<'a, >(&'a self, _arg_serial: i32, _arg_callId: i32) -> binder::Result<()>;
  fn r#deactivateDataCall<'a, >(&'a self, _arg_serial: i32, _arg_cid: i32, _arg_reason: crate::mangled::_7_android_8_hardware_5_radio_4_data_17_DataRequestReason) -> binder::Result<()>;
  fn r#getDataCallList<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#getSlicingConfig<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#releasePduSessionId<'a, >(&'a self, _arg_serial: i32, _arg_id: i32) -> binder::Result<()>;
  fn r#responseAcknowledgement<'a, >(&'a self) -> binder::Result<()>;
  fn r#setDataAllowed<'a, >(&'a self, _arg_serial: i32, _arg_allow: bool) -> binder::Result<()>;
  fn r#setDataProfile<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_profiles: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_4_data_15_DataProfileInfo]) -> binder::Result<()>;
  fn r#setDataThrottling<'a, >(&'a self, _arg_serial: i32, _arg_dataThrottlingAction: crate::mangled::_7_android_8_hardware_5_radio_4_data_20_DataThrottlingAction, _arg_completionDurationMillis: i64) -> binder::Result<()>;
  fn r#setInitialAttachApn<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_dataProfileInfo: Option<&'l1 crate::mangled::_7_android_8_hardware_5_radio_4_data_15_DataProfileInfo>) -> binder::Result<()>;
  fn r#setResponseFunctions<'a, 'l1, 'l2, >(&'a self, _arg_radioDataResponse: &'l1 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_4_data_18_IRadioDataResponse>, _arg_radioDataIndication: &'l2 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_4_data_20_IRadioDataIndication>) -> binder::Result<()>;
  fn r#setupDataCall<'a, 'l1, 'l2, 'l3, 'l4, >(&'a self, _arg_serial: i32, _arg_accessNetwork: crate::mangled::_7_android_8_hardware_5_radio_13_AccessNetwork, _arg_dataProfileInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_4_data_15_DataProfileInfo, _arg_roamingAllowed: bool, _arg_reason: crate::mangled::_7_android_8_hardware_5_radio_4_data_17_DataRequestReason, _arg_addresses: &'l2 [crate::mangled::_7_android_8_hardware_5_radio_4_data_11_LinkAddress], _arg_dnses: &'l3 [alloc::string::String], _arg_pduSessionId: i32, _arg_sliceInfo: Option<&'l4 crate::mangled::_7_android_8_hardware_5_radio_4_data_9_SliceInfo>, _arg_matchAllRuleAllowed: bool) -> binder::Result<()>;
  fn r#startHandover<'a, >(&'a self, _arg_serial: i32, _arg_callId: i32) -> binder::Result<()>;
  fn r#startKeepalive<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_keepalive: &'l1 crate::mangled::_7_android_8_hardware_5_radio_4_data_16_KeepaliveRequest) -> binder::Result<()>;
  fn r#stopKeepalive<'a, >(&'a self, _arg_serial: i32, _arg_sessionHandle: i32) -> binder::Result<()>;
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> {
    Ok(VERSION)
  }
  fn try_as_async_server<'a>(&'a self) -> Option<&'a (dyn IRadioDataAsyncServer + Send + Sync)> {
    None
  }
}
pub trait IRadioDataAsync<P>: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.data.IRadioData" }
  fn r#allocatePduSessionId<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#cancelHandover<'a, >(&'a self, _arg_serial: i32, _arg_callId: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#deactivateDataCall<'a, >(&'a self, _arg_serial: i32, _arg_cid: i32, _arg_reason: crate::mangled::_7_android_8_hardware_5_radio_4_data_17_DataRequestReason) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getDataCallList<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getSlicingConfig<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#releasePduSessionId<'a, >(&'a self, _arg_serial: i32, _arg_id: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#responseAcknowledgement<'a, >(&'a self) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setDataAllowed<'a, >(&'a self, _arg_serial: i32, _arg_allow: bool) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setDataProfile<'a, >(&'a self, _arg_serial: i32, _arg_profiles: &'a [crate::mangled::_7_android_8_hardware_5_radio_4_data_15_DataProfileInfo]) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setDataThrottling<'a, >(&'a self, _arg_serial: i32, _arg_dataThrottlingAction: crate::mangled::_7_android_8_hardware_5_radio_4_data_20_DataThrottlingAction, _arg_completionDurationMillis: i64) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setInitialAttachApn<'a, >(&'a self, _arg_serial: i32, _arg_dataProfileInfo: Option<&'a crate::mangled::_7_android_8_hardware_5_radio_4_data_15_DataProfileInfo>) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setResponseFunctions<'a, >(&'a self, _arg_radioDataResponse: &'a binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_4_data_18_IRadioDataResponse>, _arg_radioDataIndication: &'a binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_4_data_20_IRadioDataIndication>) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setupDataCall<'a, >(&'a self, _arg_serial: i32, _arg_accessNetwork: crate::mangled::_7_android_8_hardware_5_radio_13_AccessNetwork, _arg_dataProfileInfo: &'a crate::mangled::_7_android_8_hardware_5_radio_4_data_15_DataProfileInfo, _arg_roamingAllowed: bool, _arg_reason: crate::mangled::_7_android_8_hardware_5_radio_4_data_17_DataRequestReason, _arg_addresses: &'a [crate::mangled::_7_android_8_hardware_5_radio_4_data_11_LinkAddress], _arg_dnses: &'a [alloc::string::String], _arg_pduSessionId: i32, _arg_sliceInfo: Option<&'a crate::mangled::_7_android_8_hardware_5_radio_4_data_9_SliceInfo>, _arg_matchAllRuleAllowed: bool) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#startHandover<'a, >(&'a self, _arg_serial: i32, _arg_callId: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#startKeepalive<'a, >(&'a self, _arg_serial: i32, _arg_keepalive: &'a crate::mangled::_7_android_8_hardware_5_radio_4_data_16_KeepaliveRequest) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#stopKeepalive<'a, >(&'a self, _arg_serial: i32, _arg_sessionHandle: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::BoxFuture<'a, binder::Result<i32>> {
    Box::pin(async move { Ok(VERSION) })
  }
}
#[::async_trait::async_trait]
pub trait IRadioDataAsyncServer: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.data.IRadioData" }
  async fn r#allocatePduSessionId<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#cancelHandover<'a, >(&'a self, _arg_serial: i32, _arg_callId: i32) -> binder::Result<()>;
  async fn r#deactivateDataCall<'a, >(&'a self, _arg_serial: i32, _arg_cid: i32, _arg_reason: crate::mangled::_7_android_8_hardware_5_radio_4_data_17_DataRequestReason) -> binder::Result<()>;
  async fn r#getDataCallList<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#getSlicingConfig<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#releasePduSessionId<'a, >(&'a self, _arg_serial: i32, _arg_id: i32) -> binder::Result<()>;
  async fn r#responseAcknowledgement<'a, >(&'a self) -> binder::Result<()>;
  async fn r#setDataAllowed<'a, >(&'a self, _arg_serial: i32, _arg_allow: bool) -> binder::Result<()>;
  async fn r#setDataProfile<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_profiles: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_4_data_15_DataProfileInfo]) -> binder::Result<()>;
  async fn r#setDataThrottling<'a, >(&'a self, _arg_serial: i32, _arg_dataThrottlingAction: crate::mangled::_7_android_8_hardware_5_radio_4_data_20_DataThrottlingAction, _arg_completionDurationMillis: i64) -> binder::Result<()>;
  async fn r#setInitialAttachApn<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_dataProfileInfo: Option<&'l1 crate::mangled::_7_android_8_hardware_5_radio_4_data_15_DataProfileInfo>) -> binder::Result<()>;
  async fn r#setResponseFunctions<'a, 'l1, 'l2, >(&'a self, _arg_radioDataResponse: &'l1 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_4_data_18_IRadioDataResponse>, _arg_radioDataIndication: &'l2 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_4_data_20_IRadioDataIndication>) -> binder::Result<()>;
  async fn r#setupDataCall<'a, 'l1, 'l2, 'l3, 'l4, >(&'a self, _arg_serial: i32, _arg_accessNetwork: crate::mangled::_7_android_8_hardware_5_radio_13_AccessNetwork, _arg_dataProfileInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_4_data_15_DataProfileInfo, _arg_roamingAllowed: bool, _arg_reason: crate::mangled::_7_android_8_hardware_5_radio_4_data_17_DataRequestReason, _arg_addresses: &'l2 [crate::mangled::_7_android_8_hardware_5_radio_4_data_11_LinkAddress], _arg_dnses: &'l3 [alloc::string::String], _arg_pduSessionId: i32, _arg_sliceInfo: Option<&'l4 crate::mangled::_7_android_8_hardware_5_radio_4_data_9_SliceInfo>, _arg_matchAllRuleAllowed: bool) -> binder::Result<()>;
  async fn r#startHandover<'a, >(&'a self, _arg_serial: i32, _arg_callId: i32) -> binder::Result<()>;
  async fn r#startKeepalive<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_keepalive: &'l1 crate::mangled::_7_android_8_hardware_5_radio_4_data_16_KeepaliveRequest) -> binder::Result<()>;
  async fn r#stopKeepalive<'a, >(&'a self, _arg_serial: i32, _arg_sessionHandle: i32) -> binder::Result<()>;
}
impl BnRadioData {
  /// Create a new async binder service.
  pub fn new_async_binder<T, R>(inner: T, rt: R, features: binder::BinderFeatures) -> binder::Strong<dyn IRadioData>
  where
    T: IRadioDataAsyncServer + binder::Interface + Send + Sync + 'static,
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
    impl<T, R> IRadioData for Wrapper<T, R>
    where
      T: IRadioDataAsyncServer + Send + Sync + 'static,
      R: binder::binder_impl::BinderAsyncRuntime + Send + Sync + 'static,
    {
      fn r#allocatePduSessionId<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#allocatePduSessionId(_arg_serial))
      }
      fn r#cancelHandover<'a, >(&'a self, _arg_serial: i32, _arg_callId: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#cancelHandover(_arg_serial, _arg_callId))
      }
      fn r#deactivateDataCall<'a, >(&'a self, _arg_serial: i32, _arg_cid: i32, _arg_reason: crate::mangled::_7_android_8_hardware_5_radio_4_data_17_DataRequestReason) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#deactivateDataCall(_arg_serial, _arg_cid, _arg_reason))
      }
      fn r#getDataCallList<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getDataCallList(_arg_serial))
      }
      fn r#getSlicingConfig<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getSlicingConfig(_arg_serial))
      }
      fn r#releasePduSessionId<'a, >(&'a self, _arg_serial: i32, _arg_id: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#releasePduSessionId(_arg_serial, _arg_id))
      }
      fn r#responseAcknowledgement<'a, >(&'a self) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#responseAcknowledgement())
      }
      fn r#setDataAllowed<'a, >(&'a self, _arg_serial: i32, _arg_allow: bool) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setDataAllowed(_arg_serial, _arg_allow))
      }
      fn r#setDataProfile<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_profiles: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_4_data_15_DataProfileInfo]) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setDataProfile(_arg_serial, _arg_profiles))
      }
      fn r#setDataThrottling<'a, >(&'a self, _arg_serial: i32, _arg_dataThrottlingAction: crate::mangled::_7_android_8_hardware_5_radio_4_data_20_DataThrottlingAction, _arg_completionDurationMillis: i64) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setDataThrottling(_arg_serial, _arg_dataThrottlingAction, _arg_completionDurationMillis))
      }
      fn r#setInitialAttachApn<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_dataProfileInfo: Option<&'l1 crate::mangled::_7_android_8_hardware_5_radio_4_data_15_DataProfileInfo>) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setInitialAttachApn(_arg_serial, _arg_dataProfileInfo))
      }
      fn r#setResponseFunctions<'a, 'l1, 'l2, >(&'a self, _arg_radioDataResponse: &'l1 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_4_data_18_IRadioDataResponse>, _arg_radioDataIndication: &'l2 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_4_data_20_IRadioDataIndication>) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setResponseFunctions(_arg_radioDataResponse, _arg_radioDataIndication))
      }
      fn r#setupDataCall<'a, 'l1, 'l2, 'l3, 'l4, >(&'a self, _arg_serial: i32, _arg_accessNetwork: crate::mangled::_7_android_8_hardware_5_radio_13_AccessNetwork, _arg_dataProfileInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_4_data_15_DataProfileInfo, _arg_roamingAllowed: bool, _arg_reason: crate::mangled::_7_android_8_hardware_5_radio_4_data_17_DataRequestReason, _arg_addresses: &'l2 [crate::mangled::_7_android_8_hardware_5_radio_4_data_11_LinkAddress], _arg_dnses: &'l3 [alloc::string::String], _arg_pduSessionId: i32, _arg_sliceInfo: Option<&'l4 crate::mangled::_7_android_8_hardware_5_radio_4_data_9_SliceInfo>, _arg_matchAllRuleAllowed: bool) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setupDataCall(_arg_serial, _arg_accessNetwork, _arg_dataProfileInfo, _arg_roamingAllowed, _arg_reason, _arg_addresses, _arg_dnses, _arg_pduSessionId, _arg_sliceInfo, _arg_matchAllRuleAllowed))
      }
      fn r#startHandover<'a, >(&'a self, _arg_serial: i32, _arg_callId: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#startHandover(_arg_serial, _arg_callId))
      }
      fn r#startKeepalive<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_keepalive: &'l1 crate::mangled::_7_android_8_hardware_5_radio_4_data_16_KeepaliveRequest) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#startKeepalive(_arg_serial, _arg_keepalive))
      }
      fn r#stopKeepalive<'a, >(&'a self, _arg_serial: i32, _arg_sessionHandle: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#stopKeepalive(_arg_serial, _arg_sessionHandle))
      }
      fn try_as_async_server(&self) -> Option<&(dyn IRadioDataAsyncServer + Send + Sync)> {
        Some(&self._inner)
      }
    }
    let wrapped = Wrapper { _inner: inner, _rt: rt };
    Self::new_binder(wrapped, features)
  }
  pub fn try_into_local_async<P: binder::BinderAsyncPool + 'static>(_native: binder::binder_impl::Binder<Self>) -> Option<binder::Strong<dyn IRadioDataAsync<P>>> {
    struct Wrapper {
      _native: binder::binder_impl::Binder<BnRadioData>
    }
    impl binder::Interface for Wrapper {}
    impl<P: binder::BinderAsyncPool> IRadioDataAsync<P> for Wrapper {
      fn r#allocatePduSessionId<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#allocatePduSessionId(_arg_serial))
      }
      fn r#cancelHandover<'a, >(&'a self, _arg_serial: i32, _arg_callId: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#cancelHandover(_arg_serial, _arg_callId))
      }
      fn r#deactivateDataCall<'a, >(&'a self, _arg_serial: i32, _arg_cid: i32, _arg_reason: crate::mangled::_7_android_8_hardware_5_radio_4_data_17_DataRequestReason) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#deactivateDataCall(_arg_serial, _arg_cid, _arg_reason))
      }
      fn r#getDataCallList<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getDataCallList(_arg_serial))
      }
      fn r#getSlicingConfig<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getSlicingConfig(_arg_serial))
      }
      fn r#releasePduSessionId<'a, >(&'a self, _arg_serial: i32, _arg_id: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#releasePduSessionId(_arg_serial, _arg_id))
      }
      fn r#responseAcknowledgement<'a, >(&'a self) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#responseAcknowledgement())
      }
      fn r#setDataAllowed<'a, >(&'a self, _arg_serial: i32, _arg_allow: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setDataAllowed(_arg_serial, _arg_allow))
      }
      fn r#setDataProfile<'a, >(&'a self, _arg_serial: i32, _arg_profiles: &'a [crate::mangled::_7_android_8_hardware_5_radio_4_data_15_DataProfileInfo]) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setDataProfile(_arg_serial, _arg_profiles))
      }
      fn r#setDataThrottling<'a, >(&'a self, _arg_serial: i32, _arg_dataThrottlingAction: crate::mangled::_7_android_8_hardware_5_radio_4_data_20_DataThrottlingAction, _arg_completionDurationMillis: i64) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setDataThrottling(_arg_serial, _arg_dataThrottlingAction, _arg_completionDurationMillis))
      }
      fn r#setInitialAttachApn<'a, >(&'a self, _arg_serial: i32, _arg_dataProfileInfo: Option<&'a crate::mangled::_7_android_8_hardware_5_radio_4_data_15_DataProfileInfo>) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setInitialAttachApn(_arg_serial, _arg_dataProfileInfo))
      }
      fn r#setResponseFunctions<'a, >(&'a self, _arg_radioDataResponse: &'a binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_4_data_18_IRadioDataResponse>, _arg_radioDataIndication: &'a binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_4_data_20_IRadioDataIndication>) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setResponseFunctions(_arg_radioDataResponse, _arg_radioDataIndication))
      }
      fn r#setupDataCall<'a, >(&'a self, _arg_serial: i32, _arg_accessNetwork: crate::mangled::_7_android_8_hardware_5_radio_13_AccessNetwork, _arg_dataProfileInfo: &'a crate::mangled::_7_android_8_hardware_5_radio_4_data_15_DataProfileInfo, _arg_roamingAllowed: bool, _arg_reason: crate::mangled::_7_android_8_hardware_5_radio_4_data_17_DataRequestReason, _arg_addresses: &'a [crate::mangled::_7_android_8_hardware_5_radio_4_data_11_LinkAddress], _arg_dnses: &'a [alloc::string::String], _arg_pduSessionId: i32, _arg_sliceInfo: Option<&'a crate::mangled::_7_android_8_hardware_5_radio_4_data_9_SliceInfo>, _arg_matchAllRuleAllowed: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setupDataCall(_arg_serial, _arg_accessNetwork, _arg_dataProfileInfo, _arg_roamingAllowed, _arg_reason, _arg_addresses, _arg_dnses, _arg_pduSessionId, _arg_sliceInfo, _arg_matchAllRuleAllowed))
      }
      fn r#startHandover<'a, >(&'a self, _arg_serial: i32, _arg_callId: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#startHandover(_arg_serial, _arg_callId))
      }
      fn r#startKeepalive<'a, >(&'a self, _arg_serial: i32, _arg_keepalive: &'a crate::mangled::_7_android_8_hardware_5_radio_4_data_16_KeepaliveRequest) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#startKeepalive(_arg_serial, _arg_keepalive))
      }
      fn r#stopKeepalive<'a, >(&'a self, _arg_serial: i32, _arg_sessionHandle: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#stopKeepalive(_arg_serial, _arg_sessionHandle))
      }
    }
    if _native.try_as_async_server().is_some() {
      Some(binder::Strong::new(Box::new(Wrapper { _native }) as Box<dyn IRadioDataAsync<P>>))
    } else {
      None
    }
  }
}
pub mod transactions {
  pub const r#allocatePduSessionId: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 0;
  pub const r#cancelHandover: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 1;
  pub const r#deactivateDataCall: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 2;
  pub const r#getDataCallList: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 3;
  pub const r#getSlicingConfig: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 4;
  pub const r#releasePduSessionId: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 5;
  pub const r#responseAcknowledgement: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 6;
  pub const r#setDataAllowed: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 7;
  pub const r#setDataProfile: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 8;
  pub const r#setDataThrottling: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 9;
  pub const r#setInitialAttachApn: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 10;
  pub const r#setResponseFunctions: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 11;
  pub const r#setupDataCall: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 12;
  pub const r#startHandover: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 13;
  pub const r#startKeepalive: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 14;
  pub const r#stopKeepalive: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 15;
  pub const r#getInterfaceVersion: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 16777214;
}
pub const VERSION: i32 = 3;
impl BpRadioData {
  fn build_parcel_allocatePduSessionId(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_allocatePduSessionId(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_cancelHandover(&self, _arg_serial: i32, _arg_callId: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(&_arg_callId)?;
    Ok(aidl_data)
  }
  fn read_response_cancelHandover(&self, _arg_serial: i32, _arg_callId: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_deactivateDataCall(&self, _arg_serial: i32, _arg_cid: i32, _arg_reason: crate::mangled::_7_android_8_hardware_5_radio_4_data_17_DataRequestReason) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(&_arg_cid)?;
    aidl_data.write(&_arg_reason)?;
    Ok(aidl_data)
  }
  fn read_response_deactivateDataCall(&self, _arg_serial: i32, _arg_cid: i32, _arg_reason: crate::mangled::_7_android_8_hardware_5_radio_4_data_17_DataRequestReason, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getDataCallList(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_getDataCallList(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getSlicingConfig(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_getSlicingConfig(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_releasePduSessionId(&self, _arg_serial: i32, _arg_id: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(&_arg_id)?;
    Ok(aidl_data)
  }
  fn read_response_releasePduSessionId(&self, _arg_serial: i32, _arg_id: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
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
  fn build_parcel_setDataAllowed(&self, _arg_serial: i32, _arg_allow: bool) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(&_arg_allow)?;
    Ok(aidl_data)
  }
  fn read_response_setDataAllowed(&self, _arg_serial: i32, _arg_allow: bool, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setDataProfile(&self, _arg_serial: i32, _arg_profiles: &[crate::mangled::_7_android_8_hardware_5_radio_4_data_15_DataProfileInfo]) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(_arg_profiles)?;
    Ok(aidl_data)
  }
  fn read_response_setDataProfile(&self, _arg_serial: i32, _arg_profiles: &[crate::mangled::_7_android_8_hardware_5_radio_4_data_15_DataProfileInfo], _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setDataThrottling(&self, _arg_serial: i32, _arg_dataThrottlingAction: crate::mangled::_7_android_8_hardware_5_radio_4_data_20_DataThrottlingAction, _arg_completionDurationMillis: i64) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(&_arg_dataThrottlingAction)?;
    aidl_data.write(&_arg_completionDurationMillis)?;
    Ok(aidl_data)
  }
  fn read_response_setDataThrottling(&self, _arg_serial: i32, _arg_dataThrottlingAction: crate::mangled::_7_android_8_hardware_5_radio_4_data_20_DataThrottlingAction, _arg_completionDurationMillis: i64, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setInitialAttachApn(&self, _arg_serial: i32, _arg_dataProfileInfo: Option<&crate::mangled::_7_android_8_hardware_5_radio_4_data_15_DataProfileInfo>) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(&_arg_dataProfileInfo)?;
    Ok(aidl_data)
  }
  fn read_response_setInitialAttachApn(&self, _arg_serial: i32, _arg_dataProfileInfo: Option<&crate::mangled::_7_android_8_hardware_5_radio_4_data_15_DataProfileInfo>, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setResponseFunctions(&self, _arg_radioDataResponse: &binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_4_data_18_IRadioDataResponse>, _arg_radioDataIndication: &binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_4_data_20_IRadioDataIndication>) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_radioDataResponse)?;
    aidl_data.write(_arg_radioDataIndication)?;
    Ok(aidl_data)
  }
  fn read_response_setResponseFunctions(&self, _arg_radioDataResponse: &binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_4_data_18_IRadioDataResponse>, _arg_radioDataIndication: &binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_4_data_20_IRadioDataIndication>, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setupDataCall(&self, _arg_serial: i32, _arg_accessNetwork: crate::mangled::_7_android_8_hardware_5_radio_13_AccessNetwork, _arg_dataProfileInfo: &crate::mangled::_7_android_8_hardware_5_radio_4_data_15_DataProfileInfo, _arg_roamingAllowed: bool, _arg_reason: crate::mangled::_7_android_8_hardware_5_radio_4_data_17_DataRequestReason, _arg_addresses: &[crate::mangled::_7_android_8_hardware_5_radio_4_data_11_LinkAddress], _arg_dnses: &[alloc::string::String], _arg_pduSessionId: i32, _arg_sliceInfo: Option<&crate::mangled::_7_android_8_hardware_5_radio_4_data_9_SliceInfo>, _arg_matchAllRuleAllowed: bool) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(&_arg_accessNetwork)?;
    aidl_data.write(_arg_dataProfileInfo)?;
    aidl_data.write(&_arg_roamingAllowed)?;
    aidl_data.write(&_arg_reason)?;
    aidl_data.write(_arg_addresses)?;
    aidl_data.write(_arg_dnses)?;
    aidl_data.write(&_arg_pduSessionId)?;
    aidl_data.write(&_arg_sliceInfo)?;
    aidl_data.write(&_arg_matchAllRuleAllowed)?;
    Ok(aidl_data)
  }
  fn read_response_setupDataCall(&self, _arg_serial: i32, _arg_accessNetwork: crate::mangled::_7_android_8_hardware_5_radio_13_AccessNetwork, _arg_dataProfileInfo: &crate::mangled::_7_android_8_hardware_5_radio_4_data_15_DataProfileInfo, _arg_roamingAllowed: bool, _arg_reason: crate::mangled::_7_android_8_hardware_5_radio_4_data_17_DataRequestReason, _arg_addresses: &[crate::mangled::_7_android_8_hardware_5_radio_4_data_11_LinkAddress], _arg_dnses: &[alloc::string::String], _arg_pduSessionId: i32, _arg_sliceInfo: Option<&crate::mangled::_7_android_8_hardware_5_radio_4_data_9_SliceInfo>, _arg_matchAllRuleAllowed: bool, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_startHandover(&self, _arg_serial: i32, _arg_callId: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(&_arg_callId)?;
    Ok(aidl_data)
  }
  fn read_response_startHandover(&self, _arg_serial: i32, _arg_callId: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_startKeepalive(&self, _arg_serial: i32, _arg_keepalive: &crate::mangled::_7_android_8_hardware_5_radio_4_data_16_KeepaliveRequest) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(_arg_keepalive)?;
    Ok(aidl_data)
  }
  fn read_response_startKeepalive(&self, _arg_serial: i32, _arg_keepalive: &crate::mangled::_7_android_8_hardware_5_radio_4_data_16_KeepaliveRequest, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_stopKeepalive(&self, _arg_serial: i32, _arg_sessionHandle: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(&_arg_sessionHandle)?;
    Ok(aidl_data)
  }
  fn read_response_stopKeepalive(&self, _arg_serial: i32, _arg_sessionHandle: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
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
impl IRadioData for BpRadioData {
  fn r#allocatePduSessionId<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_allocatePduSessionId(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#allocatePduSessionId, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_allocatePduSessionId(_arg_serial, _aidl_reply)
  }
  fn r#cancelHandover<'a, >(&'a self, _arg_serial: i32, _arg_callId: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_cancelHandover(_arg_serial, _arg_callId)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#cancelHandover, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_cancelHandover(_arg_serial, _arg_callId, _aidl_reply)
  }
  fn r#deactivateDataCall<'a, >(&'a self, _arg_serial: i32, _arg_cid: i32, _arg_reason: crate::mangled::_7_android_8_hardware_5_radio_4_data_17_DataRequestReason) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_deactivateDataCall(_arg_serial, _arg_cid, _arg_reason)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#deactivateDataCall, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_deactivateDataCall(_arg_serial, _arg_cid, _arg_reason, _aidl_reply)
  }
  fn r#getDataCallList<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getDataCallList(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getDataCallList, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getDataCallList(_arg_serial, _aidl_reply)
  }
  fn r#getSlicingConfig<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getSlicingConfig(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getSlicingConfig, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getSlicingConfig(_arg_serial, _aidl_reply)
  }
  fn r#releasePduSessionId<'a, >(&'a self, _arg_serial: i32, _arg_id: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_releasePduSessionId(_arg_serial, _arg_id)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#releasePduSessionId, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_releasePduSessionId(_arg_serial, _arg_id, _aidl_reply)
  }
  fn r#responseAcknowledgement<'a, >(&'a self) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_responseAcknowledgement()?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#responseAcknowledgement, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_responseAcknowledgement(_aidl_reply)
  }
  fn r#setDataAllowed<'a, >(&'a self, _arg_serial: i32, _arg_allow: bool) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setDataAllowed(_arg_serial, _arg_allow)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setDataAllowed, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setDataAllowed(_arg_serial, _arg_allow, _aidl_reply)
  }
  fn r#setDataProfile<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_profiles: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_4_data_15_DataProfileInfo]) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setDataProfile(_arg_serial, _arg_profiles)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setDataProfile, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setDataProfile(_arg_serial, _arg_profiles, _aidl_reply)
  }
  fn r#setDataThrottling<'a, >(&'a self, _arg_serial: i32, _arg_dataThrottlingAction: crate::mangled::_7_android_8_hardware_5_radio_4_data_20_DataThrottlingAction, _arg_completionDurationMillis: i64) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setDataThrottling(_arg_serial, _arg_dataThrottlingAction, _arg_completionDurationMillis)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setDataThrottling, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setDataThrottling(_arg_serial, _arg_dataThrottlingAction, _arg_completionDurationMillis, _aidl_reply)
  }
  fn r#setInitialAttachApn<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_dataProfileInfo: Option<&'l1 crate::mangled::_7_android_8_hardware_5_radio_4_data_15_DataProfileInfo>) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setInitialAttachApn(_arg_serial, _arg_dataProfileInfo)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setInitialAttachApn, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setInitialAttachApn(_arg_serial, _arg_dataProfileInfo, _aidl_reply)
  }
  fn r#setResponseFunctions<'a, 'l1, 'l2, >(&'a self, _arg_radioDataResponse: &'l1 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_4_data_18_IRadioDataResponse>, _arg_radioDataIndication: &'l2 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_4_data_20_IRadioDataIndication>) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setResponseFunctions(_arg_radioDataResponse, _arg_radioDataIndication)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setResponseFunctions, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setResponseFunctions(_arg_radioDataResponse, _arg_radioDataIndication, _aidl_reply)
  }
  fn r#setupDataCall<'a, 'l1, 'l2, 'l3, 'l4, >(&'a self, _arg_serial: i32, _arg_accessNetwork: crate::mangled::_7_android_8_hardware_5_radio_13_AccessNetwork, _arg_dataProfileInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_4_data_15_DataProfileInfo, _arg_roamingAllowed: bool, _arg_reason: crate::mangled::_7_android_8_hardware_5_radio_4_data_17_DataRequestReason, _arg_addresses: &'l2 [crate::mangled::_7_android_8_hardware_5_radio_4_data_11_LinkAddress], _arg_dnses: &'l3 [alloc::string::String], _arg_pduSessionId: i32, _arg_sliceInfo: Option<&'l4 crate::mangled::_7_android_8_hardware_5_radio_4_data_9_SliceInfo>, _arg_matchAllRuleAllowed: bool) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setupDataCall(_arg_serial, _arg_accessNetwork, _arg_dataProfileInfo, _arg_roamingAllowed, _arg_reason, _arg_addresses, _arg_dnses, _arg_pduSessionId, _arg_sliceInfo, _arg_matchAllRuleAllowed)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setupDataCall, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setupDataCall(_arg_serial, _arg_accessNetwork, _arg_dataProfileInfo, _arg_roamingAllowed, _arg_reason, _arg_addresses, _arg_dnses, _arg_pduSessionId, _arg_sliceInfo, _arg_matchAllRuleAllowed, _aidl_reply)
  }
  fn r#startHandover<'a, >(&'a self, _arg_serial: i32, _arg_callId: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_startHandover(_arg_serial, _arg_callId)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#startHandover, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_startHandover(_arg_serial, _arg_callId, _aidl_reply)
  }
  fn r#startKeepalive<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_keepalive: &'l1 crate::mangled::_7_android_8_hardware_5_radio_4_data_16_KeepaliveRequest) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_startKeepalive(_arg_serial, _arg_keepalive)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#startKeepalive, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_startKeepalive(_arg_serial, _arg_keepalive, _aidl_reply)
  }
  fn r#stopKeepalive<'a, >(&'a self, _arg_serial: i32, _arg_sessionHandle: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_stopKeepalive(_arg_serial, _arg_sessionHandle)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#stopKeepalive, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_stopKeepalive(_arg_serial, _arg_sessionHandle, _aidl_reply)
  }
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> {
    let _aidl_version = self.cached_version.load(core::sync::atomic::Ordering::Relaxed);
    if _aidl_version != -1 { return Ok(_aidl_version); }
    let _aidl_data = self.build_parcel_getInterfaceVersion()?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getInterfaceVersion, _aidl_data, FLAG_PRIVATE_LOCAL);
    self.read_response_getInterfaceVersion(_aidl_reply)
  }
}
impl<P: binder::BinderAsyncPool> IRadioDataAsync<P> for BpRadioData {
  fn r#allocatePduSessionId<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_allocatePduSessionId(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#allocatePduSessionId, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_allocatePduSessionId(_arg_serial, _aidl_reply)
      }
    )
  }
  fn r#cancelHandover<'a, >(&'a self, _arg_serial: i32, _arg_callId: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_cancelHandover(_arg_serial, _arg_callId) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#cancelHandover, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_cancelHandover(_arg_serial, _arg_callId, _aidl_reply)
      }
    )
  }
  fn r#deactivateDataCall<'a, >(&'a self, _arg_serial: i32, _arg_cid: i32, _arg_reason: crate::mangled::_7_android_8_hardware_5_radio_4_data_17_DataRequestReason) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_deactivateDataCall(_arg_serial, _arg_cid, _arg_reason) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#deactivateDataCall, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_deactivateDataCall(_arg_serial, _arg_cid, _arg_reason, _aidl_reply)
      }
    )
  }
  fn r#getDataCallList<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getDataCallList(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getDataCallList, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getDataCallList(_arg_serial, _aidl_reply)
      }
    )
  }
  fn r#getSlicingConfig<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getSlicingConfig(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getSlicingConfig, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getSlicingConfig(_arg_serial, _aidl_reply)
      }
    )
  }
  fn r#releasePduSessionId<'a, >(&'a self, _arg_serial: i32, _arg_id: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_releasePduSessionId(_arg_serial, _arg_id) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#releasePduSessionId, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_releasePduSessionId(_arg_serial, _arg_id, _aidl_reply)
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
  fn r#setDataAllowed<'a, >(&'a self, _arg_serial: i32, _arg_allow: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setDataAllowed(_arg_serial, _arg_allow) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setDataAllowed, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setDataAllowed(_arg_serial, _arg_allow, _aidl_reply)
      }
    )
  }
  fn r#setDataProfile<'a, >(&'a self, _arg_serial: i32, _arg_profiles: &'a [crate::mangled::_7_android_8_hardware_5_radio_4_data_15_DataProfileInfo]) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setDataProfile(_arg_serial, _arg_profiles) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setDataProfile, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setDataProfile(_arg_serial, _arg_profiles, _aidl_reply)
      }
    )
  }
  fn r#setDataThrottling<'a, >(&'a self, _arg_serial: i32, _arg_dataThrottlingAction: crate::mangled::_7_android_8_hardware_5_radio_4_data_20_DataThrottlingAction, _arg_completionDurationMillis: i64) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setDataThrottling(_arg_serial, _arg_dataThrottlingAction, _arg_completionDurationMillis) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setDataThrottling, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setDataThrottling(_arg_serial, _arg_dataThrottlingAction, _arg_completionDurationMillis, _aidl_reply)
      }
    )
  }
  fn r#setInitialAttachApn<'a, >(&'a self, _arg_serial: i32, _arg_dataProfileInfo: Option<&'a crate::mangled::_7_android_8_hardware_5_radio_4_data_15_DataProfileInfo>) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setInitialAttachApn(_arg_serial, _arg_dataProfileInfo) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setInitialAttachApn, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setInitialAttachApn(_arg_serial, _arg_dataProfileInfo, _aidl_reply)
      }
    )
  }
  fn r#setResponseFunctions<'a, >(&'a self, _arg_radioDataResponse: &'a binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_4_data_18_IRadioDataResponse>, _arg_radioDataIndication: &'a binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_4_data_20_IRadioDataIndication>) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setResponseFunctions(_arg_radioDataResponse, _arg_radioDataIndication) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setResponseFunctions, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setResponseFunctions(_arg_radioDataResponse, _arg_radioDataIndication, _aidl_reply)
      }
    )
  }
  fn r#setupDataCall<'a, >(&'a self, _arg_serial: i32, _arg_accessNetwork: crate::mangled::_7_android_8_hardware_5_radio_13_AccessNetwork, _arg_dataProfileInfo: &'a crate::mangled::_7_android_8_hardware_5_radio_4_data_15_DataProfileInfo, _arg_roamingAllowed: bool, _arg_reason: crate::mangled::_7_android_8_hardware_5_radio_4_data_17_DataRequestReason, _arg_addresses: &'a [crate::mangled::_7_android_8_hardware_5_radio_4_data_11_LinkAddress], _arg_dnses: &'a [alloc::string::String], _arg_pduSessionId: i32, _arg_sliceInfo: Option<&'a crate::mangled::_7_android_8_hardware_5_radio_4_data_9_SliceInfo>, _arg_matchAllRuleAllowed: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setupDataCall(_arg_serial, _arg_accessNetwork, _arg_dataProfileInfo, _arg_roamingAllowed, _arg_reason, _arg_addresses, _arg_dnses, _arg_pduSessionId, _arg_sliceInfo, _arg_matchAllRuleAllowed) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setupDataCall, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setupDataCall(_arg_serial, _arg_accessNetwork, _arg_dataProfileInfo, _arg_roamingAllowed, _arg_reason, _arg_addresses, _arg_dnses, _arg_pduSessionId, _arg_sliceInfo, _arg_matchAllRuleAllowed, _aidl_reply)
      }
    )
  }
  fn r#startHandover<'a, >(&'a self, _arg_serial: i32, _arg_callId: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_startHandover(_arg_serial, _arg_callId) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#startHandover, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_startHandover(_arg_serial, _arg_callId, _aidl_reply)
      }
    )
  }
  fn r#startKeepalive<'a, >(&'a self, _arg_serial: i32, _arg_keepalive: &'a crate::mangled::_7_android_8_hardware_5_radio_4_data_16_KeepaliveRequest) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_startKeepalive(_arg_serial, _arg_keepalive) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#startKeepalive, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_startKeepalive(_arg_serial, _arg_keepalive, _aidl_reply)
      }
    )
  }
  fn r#stopKeepalive<'a, >(&'a self, _arg_serial: i32, _arg_sessionHandle: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_stopKeepalive(_arg_serial, _arg_sessionHandle) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#stopKeepalive, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_stopKeepalive(_arg_serial, _arg_sessionHandle, _aidl_reply)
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
impl IRadioData for binder::binder_impl::Binder<BnRadioData> {
  fn r#allocatePduSessionId<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#allocatePduSessionId(_arg_serial) }
  fn r#cancelHandover<'a, >(&'a self, _arg_serial: i32, _arg_callId: i32) -> binder::Result<()> { self.0.r#cancelHandover(_arg_serial, _arg_callId) }
  fn r#deactivateDataCall<'a, >(&'a self, _arg_serial: i32, _arg_cid: i32, _arg_reason: crate::mangled::_7_android_8_hardware_5_radio_4_data_17_DataRequestReason) -> binder::Result<()> { self.0.r#deactivateDataCall(_arg_serial, _arg_cid, _arg_reason) }
  fn r#getDataCallList<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#getDataCallList(_arg_serial) }
  fn r#getSlicingConfig<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#getSlicingConfig(_arg_serial) }
  fn r#releasePduSessionId<'a, >(&'a self, _arg_serial: i32, _arg_id: i32) -> binder::Result<()> { self.0.r#releasePduSessionId(_arg_serial, _arg_id) }
  fn r#responseAcknowledgement<'a, >(&'a self) -> binder::Result<()> { self.0.r#responseAcknowledgement() }
  fn r#setDataAllowed<'a, >(&'a self, _arg_serial: i32, _arg_allow: bool) -> binder::Result<()> { self.0.r#setDataAllowed(_arg_serial, _arg_allow) }
  fn r#setDataProfile<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_profiles: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_4_data_15_DataProfileInfo]) -> binder::Result<()> { self.0.r#setDataProfile(_arg_serial, _arg_profiles) }
  fn r#setDataThrottling<'a, >(&'a self, _arg_serial: i32, _arg_dataThrottlingAction: crate::mangled::_7_android_8_hardware_5_radio_4_data_20_DataThrottlingAction, _arg_completionDurationMillis: i64) -> binder::Result<()> { self.0.r#setDataThrottling(_arg_serial, _arg_dataThrottlingAction, _arg_completionDurationMillis) }
  fn r#setInitialAttachApn<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_dataProfileInfo: Option<&'l1 crate::mangled::_7_android_8_hardware_5_radio_4_data_15_DataProfileInfo>) -> binder::Result<()> { self.0.r#setInitialAttachApn(_arg_serial, _arg_dataProfileInfo) }
  fn r#setResponseFunctions<'a, 'l1, 'l2, >(&'a self, _arg_radioDataResponse: &'l1 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_4_data_18_IRadioDataResponse>, _arg_radioDataIndication: &'l2 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_4_data_20_IRadioDataIndication>) -> binder::Result<()> { self.0.r#setResponseFunctions(_arg_radioDataResponse, _arg_radioDataIndication) }
  fn r#setupDataCall<'a, 'l1, 'l2, 'l3, 'l4, >(&'a self, _arg_serial: i32, _arg_accessNetwork: crate::mangled::_7_android_8_hardware_5_radio_13_AccessNetwork, _arg_dataProfileInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_4_data_15_DataProfileInfo, _arg_roamingAllowed: bool, _arg_reason: crate::mangled::_7_android_8_hardware_5_radio_4_data_17_DataRequestReason, _arg_addresses: &'l2 [crate::mangled::_7_android_8_hardware_5_radio_4_data_11_LinkAddress], _arg_dnses: &'l3 [alloc::string::String], _arg_pduSessionId: i32, _arg_sliceInfo: Option<&'l4 crate::mangled::_7_android_8_hardware_5_radio_4_data_9_SliceInfo>, _arg_matchAllRuleAllowed: bool) -> binder::Result<()> { self.0.r#setupDataCall(_arg_serial, _arg_accessNetwork, _arg_dataProfileInfo, _arg_roamingAllowed, _arg_reason, _arg_addresses, _arg_dnses, _arg_pduSessionId, _arg_sliceInfo, _arg_matchAllRuleAllowed) }
  fn r#startHandover<'a, >(&'a self, _arg_serial: i32, _arg_callId: i32) -> binder::Result<()> { self.0.r#startHandover(_arg_serial, _arg_callId) }
  fn r#startKeepalive<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_keepalive: &'l1 crate::mangled::_7_android_8_hardware_5_radio_4_data_16_KeepaliveRequest) -> binder::Result<()> { self.0.r#startKeepalive(_arg_serial, _arg_keepalive) }
  fn r#stopKeepalive<'a, >(&'a self, _arg_serial: i32, _arg_sessionHandle: i32) -> binder::Result<()> { self.0.r#stopKeepalive(_arg_serial, _arg_sessionHandle) }
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> { self.0.r#getInterfaceVersion() }
}
fn on_transact(_aidl_service: &dyn IRadioData, _aidl_code: binder::binder_impl::TransactionCode, _aidl_data: &binder::binder_impl::BorrowedParcel<'_>, _aidl_reply: &mut binder::binder_impl::BorrowedParcel<'_>) -> core::result::Result<(), binder::StatusCode> {
  match _aidl_code {
    transactions::r#allocatePduSessionId => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#allocatePduSessionId(_arg_serial);
      Ok(())
    }
    transactions::r#cancelHandover => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_callId: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#cancelHandover(_arg_serial, _arg_callId);
      Ok(())
    }
    transactions::r#deactivateDataCall => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_cid: i32 = _aidl_data.read()?;
      let _arg_reason: crate::mangled::_7_android_8_hardware_5_radio_4_data_17_DataRequestReason = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#deactivateDataCall(_arg_serial, _arg_cid, _arg_reason);
      Ok(())
    }
    transactions::r#getDataCallList => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getDataCallList(_arg_serial);
      Ok(())
    }
    transactions::r#getSlicingConfig => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getSlicingConfig(_arg_serial);
      Ok(())
    }
    transactions::r#releasePduSessionId => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_id: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#releasePduSessionId(_arg_serial, _arg_id);
      Ok(())
    }
    transactions::r#responseAcknowledgement => {
      let _aidl_return = _aidl_service.r#responseAcknowledgement();
      Ok(())
    }
    transactions::r#setDataAllowed => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_allow: bool = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setDataAllowed(_arg_serial, _arg_allow);
      Ok(())
    }
    transactions::r#setDataProfile => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_profiles: alloc::vec::Vec<crate::mangled::_7_android_8_hardware_5_radio_4_data_15_DataProfileInfo> = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setDataProfile(_arg_serial, &_arg_profiles);
      Ok(())
    }
    transactions::r#setDataThrottling => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_dataThrottlingAction: crate::mangled::_7_android_8_hardware_5_radio_4_data_20_DataThrottlingAction = _aidl_data.read()?;
      let _arg_completionDurationMillis: i64 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setDataThrottling(_arg_serial, _arg_dataThrottlingAction, _arg_completionDurationMillis);
      Ok(())
    }
    transactions::r#setInitialAttachApn => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_dataProfileInfo: Option<crate::mangled::_7_android_8_hardware_5_radio_4_data_15_DataProfileInfo> = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setInitialAttachApn(_arg_serial, _arg_dataProfileInfo.as_ref());
      Ok(())
    }
    transactions::r#setResponseFunctions => {
      let _arg_radioDataResponse: binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_4_data_18_IRadioDataResponse> = _aidl_data.read()?;
      let _arg_radioDataIndication: binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_4_data_20_IRadioDataIndication> = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setResponseFunctions(&_arg_radioDataResponse, &_arg_radioDataIndication);
      Ok(())
    }
    transactions::r#setupDataCall => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_accessNetwork: crate::mangled::_7_android_8_hardware_5_radio_13_AccessNetwork = _aidl_data.read()?;
      let _arg_dataProfileInfo: crate::mangled::_7_android_8_hardware_5_radio_4_data_15_DataProfileInfo = _aidl_data.read()?;
      let _arg_roamingAllowed: bool = _aidl_data.read()?;
      let _arg_reason: crate::mangled::_7_android_8_hardware_5_radio_4_data_17_DataRequestReason = _aidl_data.read()?;
      let _arg_addresses: alloc::vec::Vec<crate::mangled::_7_android_8_hardware_5_radio_4_data_11_LinkAddress> = _aidl_data.read()?;
      let _arg_dnses: alloc::vec::Vec<alloc::string::String> = _aidl_data.read()?;
      let _arg_pduSessionId: i32 = _aidl_data.read()?;
      let _arg_sliceInfo: Option<crate::mangled::_7_android_8_hardware_5_radio_4_data_9_SliceInfo> = _aidl_data.read()?;
      let _arg_matchAllRuleAllowed: bool = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setupDataCall(_arg_serial, _arg_accessNetwork, &_arg_dataProfileInfo, _arg_roamingAllowed, _arg_reason, &_arg_addresses, &_arg_dnses, _arg_pduSessionId, _arg_sliceInfo.as_ref(), _arg_matchAllRuleAllowed);
      Ok(())
    }
    transactions::r#startHandover => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_callId: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#startHandover(_arg_serial, _arg_callId);
      Ok(())
    }
    transactions::r#startKeepalive => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_keepalive: crate::mangled::_7_android_8_hardware_5_radio_4_data_16_KeepaliveRequest = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#startKeepalive(_arg_serial, &_arg_keepalive);
      Ok(())
    }
    transactions::r#stopKeepalive => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_sessionHandle: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#stopKeepalive(_arg_serial, _arg_sessionHandle);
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
 pub use super::r#IRadioData as _7_android_8_hardware_5_radio_4_data_10_IRadioData;
}
