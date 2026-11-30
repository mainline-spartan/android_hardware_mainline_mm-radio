/*
 * This file is auto-generated.  DO NOT MODIFY.
 * Using: /home/vlw/project/mainline/out/host/linux-x86/bin/aidl --lang=rust --structured --stability=vintf --version=3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio/3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.config/3 -o /tmp/aidl_v3_android_hardware_radio_sim /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/AppStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CardPowerState.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CardStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/Carrier.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CarrierInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CarrierRestrictions.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CdmaSubscriptionSource.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IccIo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IccIoResult.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/ImsiEncryptionInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSim.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSimIndication.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSimResponse.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PbReceivedStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PersoSubstate.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PhonebookCapacity.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PhonebookRecordInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PinState.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/Plmn.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SelectUiccSub.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SessionInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimApdu.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimLockMultiSimPolicy.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimRefreshResult.aidl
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
  IRadioSimIndication["android.hardware.radio.sim.IRadioSimIndication"] {
    native: BnRadioSimIndication(on_transact),
    proxy: BpRadioSimIndication {
      cached_version: core::sync::atomic::AtomicI32 = core::sync::atomic::AtomicI32::new(-1)
    },
    async: IRadioSimIndicationAsync(try_into_local_async),
    stability: binder::binder_impl::Stability::Vintf,
  }
}
pub trait IRadioSimIndication: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.sim.IRadioSimIndication" }
  fn r#carrierInfoForImsiEncryption<'a, >(&'a self, _arg_info: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()>;
  fn r#cdmaSubscriptionSourceChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cdmaSource: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource) -> binder::Result<()>;
  fn r#simPhonebookChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()>;
  fn r#simPhonebookRecordsReceived<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_status: crate::mangled::_7_android_8_hardware_5_radio_3_sim_16_PbReceivedStatus, _arg_records: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_PhonebookRecordInfo]) -> binder::Result<()>;
  fn r#simRefresh<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_refreshResult: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_16_SimRefreshResult) -> binder::Result<()>;
  fn r#simStatusChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()>;
  fn r#stkEventNotify<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cmd: &'l1 str) -> binder::Result<()>;
  fn r#stkProactiveCommand<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cmd: &'l1 str) -> binder::Result<()>;
  fn r#stkSessionEnd<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()>;
  fn r#subscriptionStatusChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_activate: bool) -> binder::Result<()>;
  fn r#uiccApplicationsEnablementChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_enabled: bool) -> binder::Result<()>;
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> {
    Ok(VERSION)
  }
  fn try_as_async_server<'a>(&'a self) -> Option<&'a (dyn IRadioSimIndicationAsyncServer + Send + Sync)> {
    None
  }
}
pub trait IRadioSimIndicationAsync<P>: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.sim.IRadioSimIndication" }
  fn r#carrierInfoForImsiEncryption<'a, >(&'a self, _arg_info: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#cdmaSubscriptionSourceChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cdmaSource: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#simPhonebookChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#simPhonebookRecordsReceived<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_status: crate::mangled::_7_android_8_hardware_5_radio_3_sim_16_PbReceivedStatus, _arg_records: &'a [crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_PhonebookRecordInfo]) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#simRefresh<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_refreshResult: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_16_SimRefreshResult) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#simStatusChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#stkEventNotify<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cmd: &'a str) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#stkProactiveCommand<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cmd: &'a str) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#stkSessionEnd<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#subscriptionStatusChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_activate: bool) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#uiccApplicationsEnablementChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_enabled: bool) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::BoxFuture<'a, binder::Result<i32>> {
    Box::pin(async move { Ok(VERSION) })
  }
}
#[::async_trait::async_trait]
pub trait IRadioSimIndicationAsyncServer: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.sim.IRadioSimIndication" }
  async fn r#carrierInfoForImsiEncryption<'a, >(&'a self, _arg_info: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()>;
  async fn r#cdmaSubscriptionSourceChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cdmaSource: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource) -> binder::Result<()>;
  async fn r#simPhonebookChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()>;
  async fn r#simPhonebookRecordsReceived<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_status: crate::mangled::_7_android_8_hardware_5_radio_3_sim_16_PbReceivedStatus, _arg_records: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_PhonebookRecordInfo]) -> binder::Result<()>;
  async fn r#simRefresh<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_refreshResult: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_16_SimRefreshResult) -> binder::Result<()>;
  async fn r#simStatusChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()>;
  async fn r#stkEventNotify<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cmd: &'l1 str) -> binder::Result<()>;
  async fn r#stkProactiveCommand<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cmd: &'l1 str) -> binder::Result<()>;
  async fn r#stkSessionEnd<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()>;
  async fn r#subscriptionStatusChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_activate: bool) -> binder::Result<()>;
  async fn r#uiccApplicationsEnablementChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_enabled: bool) -> binder::Result<()>;
}
impl BnRadioSimIndication {
  /// Create a new async binder service.
  pub fn new_async_binder<T, R>(inner: T, rt: R, features: binder::BinderFeatures) -> binder::Strong<dyn IRadioSimIndication>
  where
    T: IRadioSimIndicationAsyncServer + binder::Interface + Send + Sync + 'static,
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
    impl<T, R> IRadioSimIndication for Wrapper<T, R>
    where
      T: IRadioSimIndicationAsyncServer + Send + Sync + 'static,
      R: binder::binder_impl::BinderAsyncRuntime + Send + Sync + 'static,
    {
      fn r#carrierInfoForImsiEncryption<'a, >(&'a self, _arg_info: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#carrierInfoForImsiEncryption(_arg_info))
      }
      fn r#cdmaSubscriptionSourceChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cdmaSource: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#cdmaSubscriptionSourceChanged(_arg_type, _arg_cdmaSource))
      }
      fn r#simPhonebookChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#simPhonebookChanged(_arg_type))
      }
      fn r#simPhonebookRecordsReceived<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_status: crate::mangled::_7_android_8_hardware_5_radio_3_sim_16_PbReceivedStatus, _arg_records: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_PhonebookRecordInfo]) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#simPhonebookRecordsReceived(_arg_type, _arg_status, _arg_records))
      }
      fn r#simRefresh<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_refreshResult: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_16_SimRefreshResult) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#simRefresh(_arg_type, _arg_refreshResult))
      }
      fn r#simStatusChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#simStatusChanged(_arg_type))
      }
      fn r#stkEventNotify<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cmd: &'l1 str) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#stkEventNotify(_arg_type, _arg_cmd))
      }
      fn r#stkProactiveCommand<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cmd: &'l1 str) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#stkProactiveCommand(_arg_type, _arg_cmd))
      }
      fn r#stkSessionEnd<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#stkSessionEnd(_arg_type))
      }
      fn r#subscriptionStatusChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_activate: bool) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#subscriptionStatusChanged(_arg_type, _arg_activate))
      }
      fn r#uiccApplicationsEnablementChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_enabled: bool) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#uiccApplicationsEnablementChanged(_arg_type, _arg_enabled))
      }
      fn try_as_async_server(&self) -> Option<&(dyn IRadioSimIndicationAsyncServer + Send + Sync)> {
        Some(&self._inner)
      }
    }
    let wrapped = Wrapper { _inner: inner, _rt: rt };
    Self::new_binder(wrapped, features)
  }
  pub fn try_into_local_async<P: binder::BinderAsyncPool + 'static>(_native: binder::binder_impl::Binder<Self>) -> Option<binder::Strong<dyn IRadioSimIndicationAsync<P>>> {
    struct Wrapper {
      _native: binder::binder_impl::Binder<BnRadioSimIndication>
    }
    impl binder::Interface for Wrapper {}
    impl<P: binder::BinderAsyncPool> IRadioSimIndicationAsync<P> for Wrapper {
      fn r#carrierInfoForImsiEncryption<'a, >(&'a self, _arg_info: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#carrierInfoForImsiEncryption(_arg_info))
      }
      fn r#cdmaSubscriptionSourceChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cdmaSource: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#cdmaSubscriptionSourceChanged(_arg_type, _arg_cdmaSource))
      }
      fn r#simPhonebookChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#simPhonebookChanged(_arg_type))
      }
      fn r#simPhonebookRecordsReceived<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_status: crate::mangled::_7_android_8_hardware_5_radio_3_sim_16_PbReceivedStatus, _arg_records: &'a [crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_PhonebookRecordInfo]) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#simPhonebookRecordsReceived(_arg_type, _arg_status, _arg_records))
      }
      fn r#simRefresh<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_refreshResult: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_16_SimRefreshResult) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#simRefresh(_arg_type, _arg_refreshResult))
      }
      fn r#simStatusChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#simStatusChanged(_arg_type))
      }
      fn r#stkEventNotify<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cmd: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#stkEventNotify(_arg_type, _arg_cmd))
      }
      fn r#stkProactiveCommand<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cmd: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#stkProactiveCommand(_arg_type, _arg_cmd))
      }
      fn r#stkSessionEnd<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#stkSessionEnd(_arg_type))
      }
      fn r#subscriptionStatusChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_activate: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#subscriptionStatusChanged(_arg_type, _arg_activate))
      }
      fn r#uiccApplicationsEnablementChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_enabled: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#uiccApplicationsEnablementChanged(_arg_type, _arg_enabled))
      }
    }
    if _native.try_as_async_server().is_some() {
      Some(binder::Strong::new(Box::new(Wrapper { _native }) as Box<dyn IRadioSimIndicationAsync<P>>))
    } else {
      None
    }
  }
}
pub mod transactions {
  pub const r#carrierInfoForImsiEncryption: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 0;
  pub const r#cdmaSubscriptionSourceChanged: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 1;
  pub const r#simPhonebookChanged: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 2;
  pub const r#simPhonebookRecordsReceived: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 3;
  pub const r#simRefresh: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 4;
  pub const r#simStatusChanged: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 5;
  pub const r#stkEventNotify: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 6;
  pub const r#stkProactiveCommand: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 7;
  pub const r#stkSessionEnd: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 8;
  pub const r#subscriptionStatusChanged: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 9;
  pub const r#uiccApplicationsEnablementChanged: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 10;
  pub const r#getInterfaceVersion: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 16777214;
}
pub const VERSION: i32 = 3;
impl BpRadioSimIndication {
  fn build_parcel_carrierInfoForImsiEncryption(&self, _arg_info: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_carrierInfoForImsiEncryption(&self, _arg_info: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_cdmaSubscriptionSourceChanged(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cdmaSource: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_type)?;
    aidl_data.write(&_arg_cdmaSource)?;
    Ok(aidl_data)
  }
  fn read_response_cdmaSubscriptionSourceChanged(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cdmaSource: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_simPhonebookChanged(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_type)?;
    Ok(aidl_data)
  }
  fn read_response_simPhonebookChanged(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_simPhonebookRecordsReceived(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_status: crate::mangled::_7_android_8_hardware_5_radio_3_sim_16_PbReceivedStatus, _arg_records: &[crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_PhonebookRecordInfo]) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_type)?;
    aidl_data.write(&_arg_status)?;
    aidl_data.write(_arg_records)?;
    Ok(aidl_data)
  }
  fn read_response_simPhonebookRecordsReceived(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_status: crate::mangled::_7_android_8_hardware_5_radio_3_sim_16_PbReceivedStatus, _arg_records: &[crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_PhonebookRecordInfo], _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_simRefresh(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_refreshResult: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_16_SimRefreshResult) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_type)?;
    aidl_data.write(_arg_refreshResult)?;
    Ok(aidl_data)
  }
  fn read_response_simRefresh(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_refreshResult: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_16_SimRefreshResult, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_simStatusChanged(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_type)?;
    Ok(aidl_data)
  }
  fn read_response_simStatusChanged(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_stkEventNotify(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cmd: &str) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_type)?;
    aidl_data.write(_arg_cmd)?;
    Ok(aidl_data)
  }
  fn read_response_stkEventNotify(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cmd: &str, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_stkProactiveCommand(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cmd: &str) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_type)?;
    aidl_data.write(_arg_cmd)?;
    Ok(aidl_data)
  }
  fn read_response_stkProactiveCommand(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cmd: &str, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_stkSessionEnd(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_type)?;
    Ok(aidl_data)
  }
  fn read_response_stkSessionEnd(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_subscriptionStatusChanged(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_activate: bool) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_type)?;
    aidl_data.write(&_arg_activate)?;
    Ok(aidl_data)
  }
  fn read_response_subscriptionStatusChanged(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_activate: bool, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_uiccApplicationsEnablementChanged(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_enabled: bool) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_type)?;
    aidl_data.write(&_arg_enabled)?;
    Ok(aidl_data)
  }
  fn read_response_uiccApplicationsEnablementChanged(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_enabled: bool, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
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
impl IRadioSimIndication for BpRadioSimIndication {
  fn r#carrierInfoForImsiEncryption<'a, >(&'a self, _arg_info: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_carrierInfoForImsiEncryption(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#carrierInfoForImsiEncryption, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_carrierInfoForImsiEncryption(_arg_info, _aidl_reply)
  }
  fn r#cdmaSubscriptionSourceChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cdmaSource: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_cdmaSubscriptionSourceChanged(_arg_type, _arg_cdmaSource)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#cdmaSubscriptionSourceChanged, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_cdmaSubscriptionSourceChanged(_arg_type, _arg_cdmaSource, _aidl_reply)
  }
  fn r#simPhonebookChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_simPhonebookChanged(_arg_type)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#simPhonebookChanged, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_simPhonebookChanged(_arg_type, _aidl_reply)
  }
  fn r#simPhonebookRecordsReceived<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_status: crate::mangled::_7_android_8_hardware_5_radio_3_sim_16_PbReceivedStatus, _arg_records: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_PhonebookRecordInfo]) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_simPhonebookRecordsReceived(_arg_type, _arg_status, _arg_records)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#simPhonebookRecordsReceived, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_simPhonebookRecordsReceived(_arg_type, _arg_status, _arg_records, _aidl_reply)
  }
  fn r#simRefresh<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_refreshResult: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_16_SimRefreshResult) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_simRefresh(_arg_type, _arg_refreshResult)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#simRefresh, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_simRefresh(_arg_type, _arg_refreshResult, _aidl_reply)
  }
  fn r#simStatusChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_simStatusChanged(_arg_type)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#simStatusChanged, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_simStatusChanged(_arg_type, _aidl_reply)
  }
  fn r#stkEventNotify<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cmd: &'l1 str) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_stkEventNotify(_arg_type, _arg_cmd)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#stkEventNotify, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_stkEventNotify(_arg_type, _arg_cmd, _aidl_reply)
  }
  fn r#stkProactiveCommand<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cmd: &'l1 str) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_stkProactiveCommand(_arg_type, _arg_cmd)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#stkProactiveCommand, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_stkProactiveCommand(_arg_type, _arg_cmd, _aidl_reply)
  }
  fn r#stkSessionEnd<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_stkSessionEnd(_arg_type)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#stkSessionEnd, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_stkSessionEnd(_arg_type, _aidl_reply)
  }
  fn r#subscriptionStatusChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_activate: bool) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_subscriptionStatusChanged(_arg_type, _arg_activate)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#subscriptionStatusChanged, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_subscriptionStatusChanged(_arg_type, _arg_activate, _aidl_reply)
  }
  fn r#uiccApplicationsEnablementChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_enabled: bool) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_uiccApplicationsEnablementChanged(_arg_type, _arg_enabled)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#uiccApplicationsEnablementChanged, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_uiccApplicationsEnablementChanged(_arg_type, _arg_enabled, _aidl_reply)
  }
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> {
    let _aidl_version = self.cached_version.load(core::sync::atomic::Ordering::Relaxed);
    if _aidl_version != -1 { return Ok(_aidl_version); }
    let _aidl_data = self.build_parcel_getInterfaceVersion()?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getInterfaceVersion, _aidl_data, FLAG_PRIVATE_LOCAL);
    self.read_response_getInterfaceVersion(_aidl_reply)
  }
}
impl<P: binder::BinderAsyncPool> IRadioSimIndicationAsync<P> for BpRadioSimIndication {
  fn r#carrierInfoForImsiEncryption<'a, >(&'a self, _arg_info: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_carrierInfoForImsiEncryption(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#carrierInfoForImsiEncryption, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_carrierInfoForImsiEncryption(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#cdmaSubscriptionSourceChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cdmaSource: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_cdmaSubscriptionSourceChanged(_arg_type, _arg_cdmaSource) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#cdmaSubscriptionSourceChanged, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_cdmaSubscriptionSourceChanged(_arg_type, _arg_cdmaSource, _aidl_reply)
      }
    )
  }
  fn r#simPhonebookChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_simPhonebookChanged(_arg_type) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#simPhonebookChanged, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_simPhonebookChanged(_arg_type, _aidl_reply)
      }
    )
  }
  fn r#simPhonebookRecordsReceived<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_status: crate::mangled::_7_android_8_hardware_5_radio_3_sim_16_PbReceivedStatus, _arg_records: &'a [crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_PhonebookRecordInfo]) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_simPhonebookRecordsReceived(_arg_type, _arg_status, _arg_records) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#simPhonebookRecordsReceived, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_simPhonebookRecordsReceived(_arg_type, _arg_status, _arg_records, _aidl_reply)
      }
    )
  }
  fn r#simRefresh<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_refreshResult: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_16_SimRefreshResult) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_simRefresh(_arg_type, _arg_refreshResult) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#simRefresh, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_simRefresh(_arg_type, _arg_refreshResult, _aidl_reply)
      }
    )
  }
  fn r#simStatusChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_simStatusChanged(_arg_type) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#simStatusChanged, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_simStatusChanged(_arg_type, _aidl_reply)
      }
    )
  }
  fn r#stkEventNotify<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cmd: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_stkEventNotify(_arg_type, _arg_cmd) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#stkEventNotify, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_stkEventNotify(_arg_type, _arg_cmd, _aidl_reply)
      }
    )
  }
  fn r#stkProactiveCommand<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cmd: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_stkProactiveCommand(_arg_type, _arg_cmd) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#stkProactiveCommand, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_stkProactiveCommand(_arg_type, _arg_cmd, _aidl_reply)
      }
    )
  }
  fn r#stkSessionEnd<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_stkSessionEnd(_arg_type) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#stkSessionEnd, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_stkSessionEnd(_arg_type, _aidl_reply)
      }
    )
  }
  fn r#subscriptionStatusChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_activate: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_subscriptionStatusChanged(_arg_type, _arg_activate) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#subscriptionStatusChanged, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_subscriptionStatusChanged(_arg_type, _arg_activate, _aidl_reply)
      }
    )
  }
  fn r#uiccApplicationsEnablementChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_enabled: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_uiccApplicationsEnablementChanged(_arg_type, _arg_enabled) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#uiccApplicationsEnablementChanged, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_uiccApplicationsEnablementChanged(_arg_type, _arg_enabled, _aidl_reply)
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
impl IRadioSimIndication for binder::binder_impl::Binder<BnRadioSimIndication> {
  fn r#carrierInfoForImsiEncryption<'a, >(&'a self, _arg_info: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()> { self.0.r#carrierInfoForImsiEncryption(_arg_info) }
  fn r#cdmaSubscriptionSourceChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cdmaSource: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource) -> binder::Result<()> { self.0.r#cdmaSubscriptionSourceChanged(_arg_type, _arg_cdmaSource) }
  fn r#simPhonebookChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()> { self.0.r#simPhonebookChanged(_arg_type) }
  fn r#simPhonebookRecordsReceived<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_status: crate::mangled::_7_android_8_hardware_5_radio_3_sim_16_PbReceivedStatus, _arg_records: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_PhonebookRecordInfo]) -> binder::Result<()> { self.0.r#simPhonebookRecordsReceived(_arg_type, _arg_status, _arg_records) }
  fn r#simRefresh<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_refreshResult: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_16_SimRefreshResult) -> binder::Result<()> { self.0.r#simRefresh(_arg_type, _arg_refreshResult) }
  fn r#simStatusChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()> { self.0.r#simStatusChanged(_arg_type) }
  fn r#stkEventNotify<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cmd: &'l1 str) -> binder::Result<()> { self.0.r#stkEventNotify(_arg_type, _arg_cmd) }
  fn r#stkProactiveCommand<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cmd: &'l1 str) -> binder::Result<()> { self.0.r#stkProactiveCommand(_arg_type, _arg_cmd) }
  fn r#stkSessionEnd<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()> { self.0.r#stkSessionEnd(_arg_type) }
  fn r#subscriptionStatusChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_activate: bool) -> binder::Result<()> { self.0.r#subscriptionStatusChanged(_arg_type, _arg_activate) }
  fn r#uiccApplicationsEnablementChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_enabled: bool) -> binder::Result<()> { self.0.r#uiccApplicationsEnablementChanged(_arg_type, _arg_enabled) }
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> { self.0.r#getInterfaceVersion() }
}
fn on_transact(_aidl_service: &dyn IRadioSimIndication, _aidl_code: binder::binder_impl::TransactionCode, _aidl_data: &binder::binder_impl::BorrowedParcel<'_>, _aidl_reply: &mut binder::binder_impl::BorrowedParcel<'_>) -> core::result::Result<(), binder::StatusCode> {
  match _aidl_code {
    transactions::r#carrierInfoForImsiEncryption => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#carrierInfoForImsiEncryption(_arg_info);
      Ok(())
    }
    transactions::r#cdmaSubscriptionSourceChanged => {
      let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
      let _arg_cdmaSource: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#cdmaSubscriptionSourceChanged(_arg_type, _arg_cdmaSource);
      Ok(())
    }
    transactions::r#simPhonebookChanged => {
      let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#simPhonebookChanged(_arg_type);
      Ok(())
    }
    transactions::r#simPhonebookRecordsReceived => {
      let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
      let _arg_status: crate::mangled::_7_android_8_hardware_5_radio_3_sim_16_PbReceivedStatus = _aidl_data.read()?;
      let _arg_records: alloc::vec::Vec<crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_PhonebookRecordInfo> = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#simPhonebookRecordsReceived(_arg_type, _arg_status, &_arg_records);
      Ok(())
    }
    transactions::r#simRefresh => {
      let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
      let _arg_refreshResult: crate::mangled::_7_android_8_hardware_5_radio_3_sim_16_SimRefreshResult = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#simRefresh(_arg_type, &_arg_refreshResult);
      Ok(())
    }
    transactions::r#simStatusChanged => {
      let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#simStatusChanged(_arg_type);
      Ok(())
    }
    transactions::r#stkEventNotify => {
      let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
      let _arg_cmd: alloc::string::String = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#stkEventNotify(_arg_type, &_arg_cmd);
      Ok(())
    }
    transactions::r#stkProactiveCommand => {
      let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
      let _arg_cmd: alloc::string::String = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#stkProactiveCommand(_arg_type, &_arg_cmd);
      Ok(())
    }
    transactions::r#stkSessionEnd => {
      let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#stkSessionEnd(_arg_type);
      Ok(())
    }
    transactions::r#subscriptionStatusChanged => {
      let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
      let _arg_activate: bool = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#subscriptionStatusChanged(_arg_type, _arg_activate);
      Ok(())
    }
    transactions::r#uiccApplicationsEnablementChanged => {
      let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
      let _arg_enabled: bool = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#uiccApplicationsEnablementChanged(_arg_type, _arg_enabled);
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
 pub use super::r#IRadioSimIndication as _7_android_8_hardware_5_radio_3_sim_19_IRadioSimIndication;
}
