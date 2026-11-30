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
  IRadioModem["android.hardware.radio.modem.IRadioModem"] {
    native: BnRadioModem(on_transact),
    proxy: BpRadioModem {
      cached_version: core::sync::atomic::AtomicI32 = core::sync::atomic::AtomicI32::new(-1)
    },
    async: IRadioModemAsync(try_into_local_async),
    stability: binder::binder_impl::Stability::Vintf,
  }
}
pub trait IRadioModem: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.modem.IRadioModem" }
  fn r#enableModem<'a, >(&'a self, _arg_serial: i32, _arg_on: bool) -> binder::Result<()>;
  fn r#getBasebandVersion<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  #[deprecated = "use getImei(int serial)"]
  fn r#getDeviceIdentity<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#getHardwareConfig<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#getModemActivityInfo<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#getModemStackStatus<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#getRadioCapability<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  #[deprecated = "NV APIs are deprecated starting from Android U."]
  fn r#nvReadItem<'a, >(&'a self, _arg_serial: i32, _arg_itemId: crate::mangled::_7_android_8_hardware_5_radio_5_modem_6_NvItem) -> binder::Result<()>;
  fn r#nvResetConfig<'a, >(&'a self, _arg_serial: i32, _arg_resetType: crate::mangled::_7_android_8_hardware_5_radio_5_modem_11_ResetNvType) -> binder::Result<()>;
  #[deprecated = "NV APIs are deprecated starting from Android U."]
  fn r#nvWriteCdmaPrl<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_prl: &'l1 [u8]) -> binder::Result<()>;
  #[deprecated = "NV APIs are deprecated starting from Android U."]
  fn r#nvWriteItem<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_item: &'l1 crate::mangled::_7_android_8_hardware_5_radio_5_modem_11_NvWriteItem) -> binder::Result<()>;
  fn r#requestShutdown<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#responseAcknowledgement<'a, >(&'a self) -> binder::Result<()>;
  fn r#sendDeviceState<'a, >(&'a self, _arg_serial: i32, _arg_deviceStateType: crate::mangled::_7_android_8_hardware_5_radio_5_modem_15_DeviceStateType, _arg_state: bool) -> binder::Result<()>;
  fn r#setRadioCapability<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_rc: &'l1 crate::mangled::_7_android_8_hardware_5_radio_5_modem_15_RadioCapability) -> binder::Result<()>;
  fn r#setRadioPower<'a, >(&'a self, _arg_serial: i32, _arg_powerOn: bool, _arg_forEmergencyCall: bool, _arg_preferredForEmergencyCall: bool) -> binder::Result<()>;
  fn r#setResponseFunctions<'a, 'l1, 'l2, >(&'a self, _arg_radioModemResponse: &'l1 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_5_modem_19_IRadioModemResponse>, _arg_radioModemIndication: &'l2 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_5_modem_21_IRadioModemIndication>) -> binder::Result<()>;
  fn r#getImei<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> {
    Ok(VERSION)
  }
  fn try_as_async_server<'a>(&'a self) -> Option<&'a (dyn IRadioModemAsyncServer + Send + Sync)> {
    None
  }
}
pub trait IRadioModemAsync<P>: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.modem.IRadioModem" }
  fn r#enableModem<'a, >(&'a self, _arg_serial: i32, _arg_on: bool) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getBasebandVersion<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  #[deprecated = "use getImei(int serial)"]
  fn r#getDeviceIdentity<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getHardwareConfig<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getModemActivityInfo<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getModemStackStatus<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getRadioCapability<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  #[deprecated = "NV APIs are deprecated starting from Android U."]
  fn r#nvReadItem<'a, >(&'a self, _arg_serial: i32, _arg_itemId: crate::mangled::_7_android_8_hardware_5_radio_5_modem_6_NvItem) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#nvResetConfig<'a, >(&'a self, _arg_serial: i32, _arg_resetType: crate::mangled::_7_android_8_hardware_5_radio_5_modem_11_ResetNvType) -> binder::BoxFuture<'a, binder::Result<()>>;
  #[deprecated = "NV APIs are deprecated starting from Android U."]
  fn r#nvWriteCdmaPrl<'a, >(&'a self, _arg_serial: i32, _arg_prl: &'a [u8]) -> binder::BoxFuture<'a, binder::Result<()>>;
  #[deprecated = "NV APIs are deprecated starting from Android U."]
  fn r#nvWriteItem<'a, >(&'a self, _arg_serial: i32, _arg_item: &'a crate::mangled::_7_android_8_hardware_5_radio_5_modem_11_NvWriteItem) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#requestShutdown<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#responseAcknowledgement<'a, >(&'a self) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#sendDeviceState<'a, >(&'a self, _arg_serial: i32, _arg_deviceStateType: crate::mangled::_7_android_8_hardware_5_radio_5_modem_15_DeviceStateType, _arg_state: bool) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setRadioCapability<'a, >(&'a self, _arg_serial: i32, _arg_rc: &'a crate::mangled::_7_android_8_hardware_5_radio_5_modem_15_RadioCapability) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setRadioPower<'a, >(&'a self, _arg_serial: i32, _arg_powerOn: bool, _arg_forEmergencyCall: bool, _arg_preferredForEmergencyCall: bool) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setResponseFunctions<'a, >(&'a self, _arg_radioModemResponse: &'a binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_5_modem_19_IRadioModemResponse>, _arg_radioModemIndication: &'a binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_5_modem_21_IRadioModemIndication>) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getImei<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::BoxFuture<'a, binder::Result<i32>> {
    Box::pin(async move { Ok(VERSION) })
  }
}
#[::async_trait::async_trait]
pub trait IRadioModemAsyncServer: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.modem.IRadioModem" }
  async fn r#enableModem<'a, >(&'a self, _arg_serial: i32, _arg_on: bool) -> binder::Result<()>;
  async fn r#getBasebandVersion<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  #[deprecated = "use getImei(int serial)"]
  async fn r#getDeviceIdentity<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#getHardwareConfig<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#getModemActivityInfo<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#getModemStackStatus<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#getRadioCapability<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  #[deprecated = "NV APIs are deprecated starting from Android U."]
  async fn r#nvReadItem<'a, >(&'a self, _arg_serial: i32, _arg_itemId: crate::mangled::_7_android_8_hardware_5_radio_5_modem_6_NvItem) -> binder::Result<()>;
  async fn r#nvResetConfig<'a, >(&'a self, _arg_serial: i32, _arg_resetType: crate::mangled::_7_android_8_hardware_5_radio_5_modem_11_ResetNvType) -> binder::Result<()>;
  #[deprecated = "NV APIs are deprecated starting from Android U."]
  async fn r#nvWriteCdmaPrl<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_prl: &'l1 [u8]) -> binder::Result<()>;
  #[deprecated = "NV APIs are deprecated starting from Android U."]
  async fn r#nvWriteItem<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_item: &'l1 crate::mangled::_7_android_8_hardware_5_radio_5_modem_11_NvWriteItem) -> binder::Result<()>;
  async fn r#requestShutdown<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#responseAcknowledgement<'a, >(&'a self) -> binder::Result<()>;
  async fn r#sendDeviceState<'a, >(&'a self, _arg_serial: i32, _arg_deviceStateType: crate::mangled::_7_android_8_hardware_5_radio_5_modem_15_DeviceStateType, _arg_state: bool) -> binder::Result<()>;
  async fn r#setRadioCapability<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_rc: &'l1 crate::mangled::_7_android_8_hardware_5_radio_5_modem_15_RadioCapability) -> binder::Result<()>;
  async fn r#setRadioPower<'a, >(&'a self, _arg_serial: i32, _arg_powerOn: bool, _arg_forEmergencyCall: bool, _arg_preferredForEmergencyCall: bool) -> binder::Result<()>;
  async fn r#setResponseFunctions<'a, 'l1, 'l2, >(&'a self, _arg_radioModemResponse: &'l1 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_5_modem_19_IRadioModemResponse>, _arg_radioModemIndication: &'l2 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_5_modem_21_IRadioModemIndication>) -> binder::Result<()>;
  async fn r#getImei<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
}
impl BnRadioModem {
  /// Create a new async binder service.
  pub fn new_async_binder<T, R>(inner: T, rt: R, features: binder::BinderFeatures) -> binder::Strong<dyn IRadioModem>
  where
    T: IRadioModemAsyncServer + binder::Interface + Send + Sync + 'static,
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
    impl<T, R> IRadioModem for Wrapper<T, R>
    where
      T: IRadioModemAsyncServer + Send + Sync + 'static,
      R: binder::binder_impl::BinderAsyncRuntime + Send + Sync + 'static,
    {
      fn r#enableModem<'a, >(&'a self, _arg_serial: i32, _arg_on: bool) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#enableModem(_arg_serial, _arg_on))
      }
      fn r#getBasebandVersion<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getBasebandVersion(_arg_serial))
      }
      fn r#getDeviceIdentity<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getDeviceIdentity(_arg_serial))
      }
      fn r#getHardwareConfig<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getHardwareConfig(_arg_serial))
      }
      fn r#getModemActivityInfo<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getModemActivityInfo(_arg_serial))
      }
      fn r#getModemStackStatus<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getModemStackStatus(_arg_serial))
      }
      fn r#getRadioCapability<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getRadioCapability(_arg_serial))
      }
      fn r#nvReadItem<'a, >(&'a self, _arg_serial: i32, _arg_itemId: crate::mangled::_7_android_8_hardware_5_radio_5_modem_6_NvItem) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#nvReadItem(_arg_serial, _arg_itemId))
      }
      fn r#nvResetConfig<'a, >(&'a self, _arg_serial: i32, _arg_resetType: crate::mangled::_7_android_8_hardware_5_radio_5_modem_11_ResetNvType) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#nvResetConfig(_arg_serial, _arg_resetType))
      }
      fn r#nvWriteCdmaPrl<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_prl: &'l1 [u8]) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#nvWriteCdmaPrl(_arg_serial, _arg_prl))
      }
      fn r#nvWriteItem<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_item: &'l1 crate::mangled::_7_android_8_hardware_5_radio_5_modem_11_NvWriteItem) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#nvWriteItem(_arg_serial, _arg_item))
      }
      fn r#requestShutdown<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#requestShutdown(_arg_serial))
      }
      fn r#responseAcknowledgement<'a, >(&'a self) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#responseAcknowledgement())
      }
      fn r#sendDeviceState<'a, >(&'a self, _arg_serial: i32, _arg_deviceStateType: crate::mangled::_7_android_8_hardware_5_radio_5_modem_15_DeviceStateType, _arg_state: bool) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#sendDeviceState(_arg_serial, _arg_deviceStateType, _arg_state))
      }
      fn r#setRadioCapability<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_rc: &'l1 crate::mangled::_7_android_8_hardware_5_radio_5_modem_15_RadioCapability) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setRadioCapability(_arg_serial, _arg_rc))
      }
      fn r#setRadioPower<'a, >(&'a self, _arg_serial: i32, _arg_powerOn: bool, _arg_forEmergencyCall: bool, _arg_preferredForEmergencyCall: bool) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setRadioPower(_arg_serial, _arg_powerOn, _arg_forEmergencyCall, _arg_preferredForEmergencyCall))
      }
      fn r#setResponseFunctions<'a, 'l1, 'l2, >(&'a self, _arg_radioModemResponse: &'l1 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_5_modem_19_IRadioModemResponse>, _arg_radioModemIndication: &'l2 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_5_modem_21_IRadioModemIndication>) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setResponseFunctions(_arg_radioModemResponse, _arg_radioModemIndication))
      }
      fn r#getImei<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getImei(_arg_serial))
      }
      fn try_as_async_server(&self) -> Option<&(dyn IRadioModemAsyncServer + Send + Sync)> {
        Some(&self._inner)
      }
    }
    let wrapped = Wrapper { _inner: inner, _rt: rt };
    Self::new_binder(wrapped, features)
  }
  pub fn try_into_local_async<P: binder::BinderAsyncPool + 'static>(_native: binder::binder_impl::Binder<Self>) -> Option<binder::Strong<dyn IRadioModemAsync<P>>> {
    struct Wrapper {
      _native: binder::binder_impl::Binder<BnRadioModem>
    }
    impl binder::Interface for Wrapper {}
    impl<P: binder::BinderAsyncPool> IRadioModemAsync<P> for Wrapper {
      fn r#enableModem<'a, >(&'a self, _arg_serial: i32, _arg_on: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#enableModem(_arg_serial, _arg_on))
      }
      fn r#getBasebandVersion<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getBasebandVersion(_arg_serial))
      }
      fn r#getDeviceIdentity<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getDeviceIdentity(_arg_serial))
      }
      fn r#getHardwareConfig<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getHardwareConfig(_arg_serial))
      }
      fn r#getModemActivityInfo<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getModemActivityInfo(_arg_serial))
      }
      fn r#getModemStackStatus<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getModemStackStatus(_arg_serial))
      }
      fn r#getRadioCapability<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getRadioCapability(_arg_serial))
      }
      fn r#nvReadItem<'a, >(&'a self, _arg_serial: i32, _arg_itemId: crate::mangled::_7_android_8_hardware_5_radio_5_modem_6_NvItem) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#nvReadItem(_arg_serial, _arg_itemId))
      }
      fn r#nvResetConfig<'a, >(&'a self, _arg_serial: i32, _arg_resetType: crate::mangled::_7_android_8_hardware_5_radio_5_modem_11_ResetNvType) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#nvResetConfig(_arg_serial, _arg_resetType))
      }
      fn r#nvWriteCdmaPrl<'a, >(&'a self, _arg_serial: i32, _arg_prl: &'a [u8]) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#nvWriteCdmaPrl(_arg_serial, _arg_prl))
      }
      fn r#nvWriteItem<'a, >(&'a self, _arg_serial: i32, _arg_item: &'a crate::mangled::_7_android_8_hardware_5_radio_5_modem_11_NvWriteItem) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#nvWriteItem(_arg_serial, _arg_item))
      }
      fn r#requestShutdown<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#requestShutdown(_arg_serial))
      }
      fn r#responseAcknowledgement<'a, >(&'a self) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#responseAcknowledgement())
      }
      fn r#sendDeviceState<'a, >(&'a self, _arg_serial: i32, _arg_deviceStateType: crate::mangled::_7_android_8_hardware_5_radio_5_modem_15_DeviceStateType, _arg_state: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#sendDeviceState(_arg_serial, _arg_deviceStateType, _arg_state))
      }
      fn r#setRadioCapability<'a, >(&'a self, _arg_serial: i32, _arg_rc: &'a crate::mangled::_7_android_8_hardware_5_radio_5_modem_15_RadioCapability) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setRadioCapability(_arg_serial, _arg_rc))
      }
      fn r#setRadioPower<'a, >(&'a self, _arg_serial: i32, _arg_powerOn: bool, _arg_forEmergencyCall: bool, _arg_preferredForEmergencyCall: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setRadioPower(_arg_serial, _arg_powerOn, _arg_forEmergencyCall, _arg_preferredForEmergencyCall))
      }
      fn r#setResponseFunctions<'a, >(&'a self, _arg_radioModemResponse: &'a binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_5_modem_19_IRadioModemResponse>, _arg_radioModemIndication: &'a binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_5_modem_21_IRadioModemIndication>) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setResponseFunctions(_arg_radioModemResponse, _arg_radioModemIndication))
      }
      fn r#getImei<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getImei(_arg_serial))
      }
    }
    if _native.try_as_async_server().is_some() {
      Some(binder::Strong::new(Box::new(Wrapper { _native }) as Box<dyn IRadioModemAsync<P>>))
    } else {
      None
    }
  }
}
pub mod transactions {
  pub const r#enableModem: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 0;
  pub const r#getBasebandVersion: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 1;
  pub const r#getDeviceIdentity: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 2;
  pub const r#getHardwareConfig: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 3;
  pub const r#getModemActivityInfo: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 4;
  pub const r#getModemStackStatus: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 5;
  pub const r#getRadioCapability: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 6;
  pub const r#nvReadItem: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 7;
  pub const r#nvResetConfig: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 8;
  pub const r#nvWriteCdmaPrl: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 9;
  pub const r#nvWriteItem: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 10;
  pub const r#requestShutdown: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 11;
  pub const r#responseAcknowledgement: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 12;
  pub const r#sendDeviceState: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 13;
  pub const r#setRadioCapability: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 14;
  pub const r#setRadioPower: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 15;
  pub const r#setResponseFunctions: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 16;
  pub const r#getImei: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 17;
  pub const r#getInterfaceVersion: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 16777214;
}
pub const VERSION: i32 = 3;
impl BpRadioModem {
  fn build_parcel_enableModem(&self, _arg_serial: i32, _arg_on: bool) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(&_arg_on)?;
    Ok(aidl_data)
  }
  fn read_response_enableModem(&self, _arg_serial: i32, _arg_on: bool, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getBasebandVersion(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_getBasebandVersion(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getDeviceIdentity(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_getDeviceIdentity(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getHardwareConfig(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_getHardwareConfig(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getModemActivityInfo(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_getModemActivityInfo(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getModemStackStatus(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_getModemStackStatus(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getRadioCapability(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_getRadioCapability(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_nvReadItem(&self, _arg_serial: i32, _arg_itemId: crate::mangled::_7_android_8_hardware_5_radio_5_modem_6_NvItem) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(&_arg_itemId)?;
    Ok(aidl_data)
  }
  fn read_response_nvReadItem(&self, _arg_serial: i32, _arg_itemId: crate::mangled::_7_android_8_hardware_5_radio_5_modem_6_NvItem, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_nvResetConfig(&self, _arg_serial: i32, _arg_resetType: crate::mangled::_7_android_8_hardware_5_radio_5_modem_11_ResetNvType) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(&_arg_resetType)?;
    Ok(aidl_data)
  }
  fn read_response_nvResetConfig(&self, _arg_serial: i32, _arg_resetType: crate::mangled::_7_android_8_hardware_5_radio_5_modem_11_ResetNvType, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_nvWriteCdmaPrl(&self, _arg_serial: i32, _arg_prl: &[u8]) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(_arg_prl)?;
    Ok(aidl_data)
  }
  fn read_response_nvWriteCdmaPrl(&self, _arg_serial: i32, _arg_prl: &[u8], _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_nvWriteItem(&self, _arg_serial: i32, _arg_item: &crate::mangled::_7_android_8_hardware_5_radio_5_modem_11_NvWriteItem) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(_arg_item)?;
    Ok(aidl_data)
  }
  fn read_response_nvWriteItem(&self, _arg_serial: i32, _arg_item: &crate::mangled::_7_android_8_hardware_5_radio_5_modem_11_NvWriteItem, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_requestShutdown(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_requestShutdown(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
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
  fn build_parcel_sendDeviceState(&self, _arg_serial: i32, _arg_deviceStateType: crate::mangled::_7_android_8_hardware_5_radio_5_modem_15_DeviceStateType, _arg_state: bool) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(&_arg_deviceStateType)?;
    aidl_data.write(&_arg_state)?;
    Ok(aidl_data)
  }
  fn read_response_sendDeviceState(&self, _arg_serial: i32, _arg_deviceStateType: crate::mangled::_7_android_8_hardware_5_radio_5_modem_15_DeviceStateType, _arg_state: bool, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setRadioCapability(&self, _arg_serial: i32, _arg_rc: &crate::mangled::_7_android_8_hardware_5_radio_5_modem_15_RadioCapability) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(_arg_rc)?;
    Ok(aidl_data)
  }
  fn read_response_setRadioCapability(&self, _arg_serial: i32, _arg_rc: &crate::mangled::_7_android_8_hardware_5_radio_5_modem_15_RadioCapability, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setRadioPower(&self, _arg_serial: i32, _arg_powerOn: bool, _arg_forEmergencyCall: bool, _arg_preferredForEmergencyCall: bool) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(&_arg_powerOn)?;
    aidl_data.write(&_arg_forEmergencyCall)?;
    aidl_data.write(&_arg_preferredForEmergencyCall)?;
    Ok(aidl_data)
  }
  fn read_response_setRadioPower(&self, _arg_serial: i32, _arg_powerOn: bool, _arg_forEmergencyCall: bool, _arg_preferredForEmergencyCall: bool, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setResponseFunctions(&self, _arg_radioModemResponse: &binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_5_modem_19_IRadioModemResponse>, _arg_radioModemIndication: &binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_5_modem_21_IRadioModemIndication>) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_radioModemResponse)?;
    aidl_data.write(_arg_radioModemIndication)?;
    Ok(aidl_data)
  }
  fn read_response_setResponseFunctions(&self, _arg_radioModemResponse: &binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_5_modem_19_IRadioModemResponse>, _arg_radioModemIndication: &binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_5_modem_21_IRadioModemIndication>, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getImei(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_getImei(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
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
impl IRadioModem for BpRadioModem {
  fn r#enableModem<'a, >(&'a self, _arg_serial: i32, _arg_on: bool) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_enableModem(_arg_serial, _arg_on)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#enableModem, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_enableModem(_arg_serial, _arg_on, _aidl_reply)
  }
  fn r#getBasebandVersion<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getBasebandVersion(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getBasebandVersion, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getBasebandVersion(_arg_serial, _aidl_reply)
  }
  fn r#getDeviceIdentity<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getDeviceIdentity(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getDeviceIdentity, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getDeviceIdentity(_arg_serial, _aidl_reply)
  }
  fn r#getHardwareConfig<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getHardwareConfig(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getHardwareConfig, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getHardwareConfig(_arg_serial, _aidl_reply)
  }
  fn r#getModemActivityInfo<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getModemActivityInfo(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getModemActivityInfo, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getModemActivityInfo(_arg_serial, _aidl_reply)
  }
  fn r#getModemStackStatus<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getModemStackStatus(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getModemStackStatus, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getModemStackStatus(_arg_serial, _aidl_reply)
  }
  fn r#getRadioCapability<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getRadioCapability(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getRadioCapability, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getRadioCapability(_arg_serial, _aidl_reply)
  }
  fn r#nvReadItem<'a, >(&'a self, _arg_serial: i32, _arg_itemId: crate::mangled::_7_android_8_hardware_5_radio_5_modem_6_NvItem) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_nvReadItem(_arg_serial, _arg_itemId)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#nvReadItem, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_nvReadItem(_arg_serial, _arg_itemId, _aidl_reply)
  }
  fn r#nvResetConfig<'a, >(&'a self, _arg_serial: i32, _arg_resetType: crate::mangled::_7_android_8_hardware_5_radio_5_modem_11_ResetNvType) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_nvResetConfig(_arg_serial, _arg_resetType)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#nvResetConfig, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_nvResetConfig(_arg_serial, _arg_resetType, _aidl_reply)
  }
  fn r#nvWriteCdmaPrl<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_prl: &'l1 [u8]) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_nvWriteCdmaPrl(_arg_serial, _arg_prl)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#nvWriteCdmaPrl, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_nvWriteCdmaPrl(_arg_serial, _arg_prl, _aidl_reply)
  }
  fn r#nvWriteItem<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_item: &'l1 crate::mangled::_7_android_8_hardware_5_radio_5_modem_11_NvWriteItem) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_nvWriteItem(_arg_serial, _arg_item)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#nvWriteItem, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_nvWriteItem(_arg_serial, _arg_item, _aidl_reply)
  }
  fn r#requestShutdown<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_requestShutdown(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#requestShutdown, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_requestShutdown(_arg_serial, _aidl_reply)
  }
  fn r#responseAcknowledgement<'a, >(&'a self) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_responseAcknowledgement()?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#responseAcknowledgement, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_responseAcknowledgement(_aidl_reply)
  }
  fn r#sendDeviceState<'a, >(&'a self, _arg_serial: i32, _arg_deviceStateType: crate::mangled::_7_android_8_hardware_5_radio_5_modem_15_DeviceStateType, _arg_state: bool) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_sendDeviceState(_arg_serial, _arg_deviceStateType, _arg_state)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#sendDeviceState, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_sendDeviceState(_arg_serial, _arg_deviceStateType, _arg_state, _aidl_reply)
  }
  fn r#setRadioCapability<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_rc: &'l1 crate::mangled::_7_android_8_hardware_5_radio_5_modem_15_RadioCapability) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setRadioCapability(_arg_serial, _arg_rc)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setRadioCapability, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setRadioCapability(_arg_serial, _arg_rc, _aidl_reply)
  }
  fn r#setRadioPower<'a, >(&'a self, _arg_serial: i32, _arg_powerOn: bool, _arg_forEmergencyCall: bool, _arg_preferredForEmergencyCall: bool) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setRadioPower(_arg_serial, _arg_powerOn, _arg_forEmergencyCall, _arg_preferredForEmergencyCall)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setRadioPower, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setRadioPower(_arg_serial, _arg_powerOn, _arg_forEmergencyCall, _arg_preferredForEmergencyCall, _aidl_reply)
  }
  fn r#setResponseFunctions<'a, 'l1, 'l2, >(&'a self, _arg_radioModemResponse: &'l1 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_5_modem_19_IRadioModemResponse>, _arg_radioModemIndication: &'l2 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_5_modem_21_IRadioModemIndication>) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setResponseFunctions(_arg_radioModemResponse, _arg_radioModemIndication)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setResponseFunctions, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setResponseFunctions(_arg_radioModemResponse, _arg_radioModemIndication, _aidl_reply)
  }
  fn r#getImei<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getImei(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getImei, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getImei(_arg_serial, _aidl_reply)
  }
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> {
    let _aidl_version = self.cached_version.load(core::sync::atomic::Ordering::Relaxed);
    if _aidl_version != -1 { return Ok(_aidl_version); }
    let _aidl_data = self.build_parcel_getInterfaceVersion()?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getInterfaceVersion, _aidl_data, FLAG_PRIVATE_LOCAL);
    self.read_response_getInterfaceVersion(_aidl_reply)
  }
}
impl<P: binder::BinderAsyncPool> IRadioModemAsync<P> for BpRadioModem {
  fn r#enableModem<'a, >(&'a self, _arg_serial: i32, _arg_on: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_enableModem(_arg_serial, _arg_on) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#enableModem, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_enableModem(_arg_serial, _arg_on, _aidl_reply)
      }
    )
  }
  fn r#getBasebandVersion<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getBasebandVersion(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getBasebandVersion, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getBasebandVersion(_arg_serial, _aidl_reply)
      }
    )
  }
  fn r#getDeviceIdentity<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getDeviceIdentity(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getDeviceIdentity, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getDeviceIdentity(_arg_serial, _aidl_reply)
      }
    )
  }
  fn r#getHardwareConfig<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getHardwareConfig(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getHardwareConfig, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getHardwareConfig(_arg_serial, _aidl_reply)
      }
    )
  }
  fn r#getModemActivityInfo<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getModemActivityInfo(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getModemActivityInfo, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getModemActivityInfo(_arg_serial, _aidl_reply)
      }
    )
  }
  fn r#getModemStackStatus<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getModemStackStatus(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getModemStackStatus, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getModemStackStatus(_arg_serial, _aidl_reply)
      }
    )
  }
  fn r#getRadioCapability<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getRadioCapability(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getRadioCapability, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getRadioCapability(_arg_serial, _aidl_reply)
      }
    )
  }
  fn r#nvReadItem<'a, >(&'a self, _arg_serial: i32, _arg_itemId: crate::mangled::_7_android_8_hardware_5_radio_5_modem_6_NvItem) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_nvReadItem(_arg_serial, _arg_itemId) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#nvReadItem, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_nvReadItem(_arg_serial, _arg_itemId, _aidl_reply)
      }
    )
  }
  fn r#nvResetConfig<'a, >(&'a self, _arg_serial: i32, _arg_resetType: crate::mangled::_7_android_8_hardware_5_radio_5_modem_11_ResetNvType) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_nvResetConfig(_arg_serial, _arg_resetType) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#nvResetConfig, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_nvResetConfig(_arg_serial, _arg_resetType, _aidl_reply)
      }
    )
  }
  fn r#nvWriteCdmaPrl<'a, >(&'a self, _arg_serial: i32, _arg_prl: &'a [u8]) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_nvWriteCdmaPrl(_arg_serial, _arg_prl) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#nvWriteCdmaPrl, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_nvWriteCdmaPrl(_arg_serial, _arg_prl, _aidl_reply)
      }
    )
  }
  fn r#nvWriteItem<'a, >(&'a self, _arg_serial: i32, _arg_item: &'a crate::mangled::_7_android_8_hardware_5_radio_5_modem_11_NvWriteItem) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_nvWriteItem(_arg_serial, _arg_item) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#nvWriteItem, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_nvWriteItem(_arg_serial, _arg_item, _aidl_reply)
      }
    )
  }
  fn r#requestShutdown<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_requestShutdown(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#requestShutdown, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_requestShutdown(_arg_serial, _aidl_reply)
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
  fn r#sendDeviceState<'a, >(&'a self, _arg_serial: i32, _arg_deviceStateType: crate::mangled::_7_android_8_hardware_5_radio_5_modem_15_DeviceStateType, _arg_state: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_sendDeviceState(_arg_serial, _arg_deviceStateType, _arg_state) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#sendDeviceState, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_sendDeviceState(_arg_serial, _arg_deviceStateType, _arg_state, _aidl_reply)
      }
    )
  }
  fn r#setRadioCapability<'a, >(&'a self, _arg_serial: i32, _arg_rc: &'a crate::mangled::_7_android_8_hardware_5_radio_5_modem_15_RadioCapability) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setRadioCapability(_arg_serial, _arg_rc) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setRadioCapability, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setRadioCapability(_arg_serial, _arg_rc, _aidl_reply)
      }
    )
  }
  fn r#setRadioPower<'a, >(&'a self, _arg_serial: i32, _arg_powerOn: bool, _arg_forEmergencyCall: bool, _arg_preferredForEmergencyCall: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setRadioPower(_arg_serial, _arg_powerOn, _arg_forEmergencyCall, _arg_preferredForEmergencyCall) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setRadioPower, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setRadioPower(_arg_serial, _arg_powerOn, _arg_forEmergencyCall, _arg_preferredForEmergencyCall, _aidl_reply)
      }
    )
  }
  fn r#setResponseFunctions<'a, >(&'a self, _arg_radioModemResponse: &'a binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_5_modem_19_IRadioModemResponse>, _arg_radioModemIndication: &'a binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_5_modem_21_IRadioModemIndication>) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setResponseFunctions(_arg_radioModemResponse, _arg_radioModemIndication) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setResponseFunctions, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setResponseFunctions(_arg_radioModemResponse, _arg_radioModemIndication, _aidl_reply)
      }
    )
  }
  fn r#getImei<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getImei(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getImei, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getImei(_arg_serial, _aidl_reply)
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
impl IRadioModem for binder::binder_impl::Binder<BnRadioModem> {
  fn r#enableModem<'a, >(&'a self, _arg_serial: i32, _arg_on: bool) -> binder::Result<()> { self.0.r#enableModem(_arg_serial, _arg_on) }
  fn r#getBasebandVersion<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#getBasebandVersion(_arg_serial) }
  fn r#getDeviceIdentity<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#getDeviceIdentity(_arg_serial) }
  fn r#getHardwareConfig<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#getHardwareConfig(_arg_serial) }
  fn r#getModemActivityInfo<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#getModemActivityInfo(_arg_serial) }
  fn r#getModemStackStatus<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#getModemStackStatus(_arg_serial) }
  fn r#getRadioCapability<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#getRadioCapability(_arg_serial) }
  fn r#nvReadItem<'a, >(&'a self, _arg_serial: i32, _arg_itemId: crate::mangled::_7_android_8_hardware_5_radio_5_modem_6_NvItem) -> binder::Result<()> { self.0.r#nvReadItem(_arg_serial, _arg_itemId) }
  fn r#nvResetConfig<'a, >(&'a self, _arg_serial: i32, _arg_resetType: crate::mangled::_7_android_8_hardware_5_radio_5_modem_11_ResetNvType) -> binder::Result<()> { self.0.r#nvResetConfig(_arg_serial, _arg_resetType) }
  fn r#nvWriteCdmaPrl<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_prl: &'l1 [u8]) -> binder::Result<()> { self.0.r#nvWriteCdmaPrl(_arg_serial, _arg_prl) }
  fn r#nvWriteItem<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_item: &'l1 crate::mangled::_7_android_8_hardware_5_radio_5_modem_11_NvWriteItem) -> binder::Result<()> { self.0.r#nvWriteItem(_arg_serial, _arg_item) }
  fn r#requestShutdown<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#requestShutdown(_arg_serial) }
  fn r#responseAcknowledgement<'a, >(&'a self) -> binder::Result<()> { self.0.r#responseAcknowledgement() }
  fn r#sendDeviceState<'a, >(&'a self, _arg_serial: i32, _arg_deviceStateType: crate::mangled::_7_android_8_hardware_5_radio_5_modem_15_DeviceStateType, _arg_state: bool) -> binder::Result<()> { self.0.r#sendDeviceState(_arg_serial, _arg_deviceStateType, _arg_state) }
  fn r#setRadioCapability<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_rc: &'l1 crate::mangled::_7_android_8_hardware_5_radio_5_modem_15_RadioCapability) -> binder::Result<()> { self.0.r#setRadioCapability(_arg_serial, _arg_rc) }
  fn r#setRadioPower<'a, >(&'a self, _arg_serial: i32, _arg_powerOn: bool, _arg_forEmergencyCall: bool, _arg_preferredForEmergencyCall: bool) -> binder::Result<()> { self.0.r#setRadioPower(_arg_serial, _arg_powerOn, _arg_forEmergencyCall, _arg_preferredForEmergencyCall) }
  fn r#setResponseFunctions<'a, 'l1, 'l2, >(&'a self, _arg_radioModemResponse: &'l1 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_5_modem_19_IRadioModemResponse>, _arg_radioModemIndication: &'l2 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_5_modem_21_IRadioModemIndication>) -> binder::Result<()> { self.0.r#setResponseFunctions(_arg_radioModemResponse, _arg_radioModemIndication) }
  fn r#getImei<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#getImei(_arg_serial) }
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> { self.0.r#getInterfaceVersion() }
}
fn on_transact(_aidl_service: &dyn IRadioModem, _aidl_code: binder::binder_impl::TransactionCode, _aidl_data: &binder::binder_impl::BorrowedParcel<'_>, _aidl_reply: &mut binder::binder_impl::BorrowedParcel<'_>) -> core::result::Result<(), binder::StatusCode> {
  match _aidl_code {
    transactions::r#enableModem => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_on: bool = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#enableModem(_arg_serial, _arg_on);
      Ok(())
    }
    transactions::r#getBasebandVersion => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getBasebandVersion(_arg_serial);
      Ok(())
    }
    transactions::r#getDeviceIdentity => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getDeviceIdentity(_arg_serial);
      Ok(())
    }
    transactions::r#getHardwareConfig => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getHardwareConfig(_arg_serial);
      Ok(())
    }
    transactions::r#getModemActivityInfo => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getModemActivityInfo(_arg_serial);
      Ok(())
    }
    transactions::r#getModemStackStatus => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getModemStackStatus(_arg_serial);
      Ok(())
    }
    transactions::r#getRadioCapability => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getRadioCapability(_arg_serial);
      Ok(())
    }
    transactions::r#nvReadItem => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_itemId: crate::mangled::_7_android_8_hardware_5_radio_5_modem_6_NvItem = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#nvReadItem(_arg_serial, _arg_itemId);
      Ok(())
    }
    transactions::r#nvResetConfig => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_resetType: crate::mangled::_7_android_8_hardware_5_radio_5_modem_11_ResetNvType = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#nvResetConfig(_arg_serial, _arg_resetType);
      Ok(())
    }
    transactions::r#nvWriteCdmaPrl => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_prl: alloc::vec::Vec<u8> = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#nvWriteCdmaPrl(_arg_serial, &_arg_prl);
      Ok(())
    }
    transactions::r#nvWriteItem => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_item: crate::mangled::_7_android_8_hardware_5_radio_5_modem_11_NvWriteItem = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#nvWriteItem(_arg_serial, &_arg_item);
      Ok(())
    }
    transactions::r#requestShutdown => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#requestShutdown(_arg_serial);
      Ok(())
    }
    transactions::r#responseAcknowledgement => {
      let _aidl_return = _aidl_service.r#responseAcknowledgement();
      Ok(())
    }
    transactions::r#sendDeviceState => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_deviceStateType: crate::mangled::_7_android_8_hardware_5_radio_5_modem_15_DeviceStateType = _aidl_data.read()?;
      let _arg_state: bool = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#sendDeviceState(_arg_serial, _arg_deviceStateType, _arg_state);
      Ok(())
    }
    transactions::r#setRadioCapability => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_rc: crate::mangled::_7_android_8_hardware_5_radio_5_modem_15_RadioCapability = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setRadioCapability(_arg_serial, &_arg_rc);
      Ok(())
    }
    transactions::r#setRadioPower => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_powerOn: bool = _aidl_data.read()?;
      let _arg_forEmergencyCall: bool = _aidl_data.read()?;
      let _arg_preferredForEmergencyCall: bool = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setRadioPower(_arg_serial, _arg_powerOn, _arg_forEmergencyCall, _arg_preferredForEmergencyCall);
      Ok(())
    }
    transactions::r#setResponseFunctions => {
      let _arg_radioModemResponse: binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_5_modem_19_IRadioModemResponse> = _aidl_data.read()?;
      let _arg_radioModemIndication: binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_5_modem_21_IRadioModemIndication> = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setResponseFunctions(&_arg_radioModemResponse, &_arg_radioModemIndication);
      Ok(())
    }
    transactions::r#getImei => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getImei(_arg_serial);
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
 pub use super::r#IRadioModem as _7_android_8_hardware_5_radio_5_modem_11_IRadioModem;
}
