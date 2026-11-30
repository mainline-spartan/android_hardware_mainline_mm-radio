/*
 * This file is auto-generated.  DO NOT MODIFY.
 * Using: /home/vlw/project/mainline/out/host/linux-x86/bin/aidl --lang=rust --structured --stability=vintf --version=3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.config/3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio/3 -o /tmp/aidl_v3_android_hardware_radio_config /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.config/3/android/hardware/radio/config/IRadioConfig.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.config/3/android/hardware/radio/config/IRadioConfigIndication.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.config/3/android/hardware/radio/config/IRadioConfigResponse.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.config/3/android/hardware/radio/config/MultipleEnabledProfilesMode.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.config/3/android/hardware/radio/config/PhoneCapability.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.config/3/android/hardware/radio/config/SimPortInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.config/3/android/hardware/radio/config/SimSlotStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.config/3/android/hardware/radio/config/SlotPortMapping.aidl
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
  IRadioConfig["android.hardware.radio.config.IRadioConfig"] {
    native: BnRadioConfig(on_transact),
    proxy: BpRadioConfig {
      cached_version: core::sync::atomic::AtomicI32 = core::sync::atomic::AtomicI32::new(-1)
    },
    async: IRadioConfigAsync(try_into_local_async),
    stability: binder::binder_impl::Stability::Vintf,
  }
}
pub trait IRadioConfig: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.config.IRadioConfig" }
  fn r#getHalDeviceCapabilities<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#getNumOfLiveModems<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#getPhoneCapability<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#getSimSlotsStatus<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#setNumOfLiveModems<'a, >(&'a self, _arg_serial: i32, _arg_numOfLiveModems: i8) -> binder::Result<()>;
  fn r#setPreferredDataModem<'a, >(&'a self, _arg_serial: i32, _arg_modemId: i8) -> binder::Result<()>;
  fn r#setResponseFunctions<'a, 'l1, 'l2, >(&'a self, _arg_radioConfigResponse: &'l1 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_6_config_20_IRadioConfigResponse>, _arg_radioConfigIndication: &'l2 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_6_config_22_IRadioConfigIndication>) -> binder::Result<()>;
  fn r#setSimSlotsMapping<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_slotMap: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_6_config_15_SlotPortMapping]) -> binder::Result<()>;
  fn r#getSimultaneousCallingSupport<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> {
    Ok(VERSION)
  }
  fn try_as_async_server<'a>(&'a self) -> Option<&'a (dyn IRadioConfigAsyncServer + Send + Sync)> {
    None
  }
}
pub trait IRadioConfigAsync<P>: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.config.IRadioConfig" }
  fn r#getHalDeviceCapabilities<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getNumOfLiveModems<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getPhoneCapability<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getSimSlotsStatus<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setNumOfLiveModems<'a, >(&'a self, _arg_serial: i32, _arg_numOfLiveModems: i8) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setPreferredDataModem<'a, >(&'a self, _arg_serial: i32, _arg_modemId: i8) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setResponseFunctions<'a, >(&'a self, _arg_radioConfigResponse: &'a binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_6_config_20_IRadioConfigResponse>, _arg_radioConfigIndication: &'a binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_6_config_22_IRadioConfigIndication>) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setSimSlotsMapping<'a, >(&'a self, _arg_serial: i32, _arg_slotMap: &'a [crate::mangled::_7_android_8_hardware_5_radio_6_config_15_SlotPortMapping]) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getSimultaneousCallingSupport<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::BoxFuture<'a, binder::Result<i32>> {
    Box::pin(async move { Ok(VERSION) })
  }
}
#[::async_trait::async_trait]
pub trait IRadioConfigAsyncServer: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.config.IRadioConfig" }
  async fn r#getHalDeviceCapabilities<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#getNumOfLiveModems<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#getPhoneCapability<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#getSimSlotsStatus<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#setNumOfLiveModems<'a, >(&'a self, _arg_serial: i32, _arg_numOfLiveModems: i8) -> binder::Result<()>;
  async fn r#setPreferredDataModem<'a, >(&'a self, _arg_serial: i32, _arg_modemId: i8) -> binder::Result<()>;
  async fn r#setResponseFunctions<'a, 'l1, 'l2, >(&'a self, _arg_radioConfigResponse: &'l1 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_6_config_20_IRadioConfigResponse>, _arg_radioConfigIndication: &'l2 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_6_config_22_IRadioConfigIndication>) -> binder::Result<()>;
  async fn r#setSimSlotsMapping<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_slotMap: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_6_config_15_SlotPortMapping]) -> binder::Result<()>;
  async fn r#getSimultaneousCallingSupport<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
}
impl BnRadioConfig {
  /// Create a new async binder service.
  pub fn new_async_binder<T, R>(inner: T, rt: R, features: binder::BinderFeatures) -> binder::Strong<dyn IRadioConfig>
  where
    T: IRadioConfigAsyncServer + binder::Interface + Send + Sync + 'static,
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
    impl<T, R> IRadioConfig for Wrapper<T, R>
    where
      T: IRadioConfigAsyncServer + Send + Sync + 'static,
      R: binder::binder_impl::BinderAsyncRuntime + Send + Sync + 'static,
    {
      fn r#getHalDeviceCapabilities<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getHalDeviceCapabilities(_arg_serial))
      }
      fn r#getNumOfLiveModems<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getNumOfLiveModems(_arg_serial))
      }
      fn r#getPhoneCapability<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getPhoneCapability(_arg_serial))
      }
      fn r#getSimSlotsStatus<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getSimSlotsStatus(_arg_serial))
      }
      fn r#setNumOfLiveModems<'a, >(&'a self, _arg_serial: i32, _arg_numOfLiveModems: i8) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setNumOfLiveModems(_arg_serial, _arg_numOfLiveModems))
      }
      fn r#setPreferredDataModem<'a, >(&'a self, _arg_serial: i32, _arg_modemId: i8) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setPreferredDataModem(_arg_serial, _arg_modemId))
      }
      fn r#setResponseFunctions<'a, 'l1, 'l2, >(&'a self, _arg_radioConfigResponse: &'l1 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_6_config_20_IRadioConfigResponse>, _arg_radioConfigIndication: &'l2 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_6_config_22_IRadioConfigIndication>) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setResponseFunctions(_arg_radioConfigResponse, _arg_radioConfigIndication))
      }
      fn r#setSimSlotsMapping<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_slotMap: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_6_config_15_SlotPortMapping]) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setSimSlotsMapping(_arg_serial, _arg_slotMap))
      }
      fn r#getSimultaneousCallingSupport<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getSimultaneousCallingSupport(_arg_serial))
      }
      fn try_as_async_server(&self) -> Option<&(dyn IRadioConfigAsyncServer + Send + Sync)> {
        Some(&self._inner)
      }
    }
    let wrapped = Wrapper { _inner: inner, _rt: rt };
    Self::new_binder(wrapped, features)
  }
  pub fn try_into_local_async<P: binder::BinderAsyncPool + 'static>(_native: binder::binder_impl::Binder<Self>) -> Option<binder::Strong<dyn IRadioConfigAsync<P>>> {
    struct Wrapper {
      _native: binder::binder_impl::Binder<BnRadioConfig>
    }
    impl binder::Interface for Wrapper {}
    impl<P: binder::BinderAsyncPool> IRadioConfigAsync<P> for Wrapper {
      fn r#getHalDeviceCapabilities<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getHalDeviceCapabilities(_arg_serial))
      }
      fn r#getNumOfLiveModems<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getNumOfLiveModems(_arg_serial))
      }
      fn r#getPhoneCapability<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getPhoneCapability(_arg_serial))
      }
      fn r#getSimSlotsStatus<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getSimSlotsStatus(_arg_serial))
      }
      fn r#setNumOfLiveModems<'a, >(&'a self, _arg_serial: i32, _arg_numOfLiveModems: i8) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setNumOfLiveModems(_arg_serial, _arg_numOfLiveModems))
      }
      fn r#setPreferredDataModem<'a, >(&'a self, _arg_serial: i32, _arg_modemId: i8) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setPreferredDataModem(_arg_serial, _arg_modemId))
      }
      fn r#setResponseFunctions<'a, >(&'a self, _arg_radioConfigResponse: &'a binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_6_config_20_IRadioConfigResponse>, _arg_radioConfigIndication: &'a binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_6_config_22_IRadioConfigIndication>) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setResponseFunctions(_arg_radioConfigResponse, _arg_radioConfigIndication))
      }
      fn r#setSimSlotsMapping<'a, >(&'a self, _arg_serial: i32, _arg_slotMap: &'a [crate::mangled::_7_android_8_hardware_5_radio_6_config_15_SlotPortMapping]) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setSimSlotsMapping(_arg_serial, _arg_slotMap))
      }
      fn r#getSimultaneousCallingSupport<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getSimultaneousCallingSupport(_arg_serial))
      }
    }
    if _native.try_as_async_server().is_some() {
      Some(binder::Strong::new(Box::new(Wrapper { _native }) as Box<dyn IRadioConfigAsync<P>>))
    } else {
      None
    }
  }
}
pub mod transactions {
  pub const r#getHalDeviceCapabilities: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 0;
  pub const r#getNumOfLiveModems: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 1;
  pub const r#getPhoneCapability: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 2;
  pub const r#getSimSlotsStatus: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 3;
  pub const r#setNumOfLiveModems: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 4;
  pub const r#setPreferredDataModem: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 5;
  pub const r#setResponseFunctions: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 6;
  pub const r#setSimSlotsMapping: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 7;
  pub const r#getSimultaneousCallingSupport: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 8;
  pub const r#getInterfaceVersion: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 16777214;
}
pub const VERSION: i32 = 3;
impl BpRadioConfig {
  fn build_parcel_getHalDeviceCapabilities(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_getHalDeviceCapabilities(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getNumOfLiveModems(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_getNumOfLiveModems(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getPhoneCapability(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_getPhoneCapability(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getSimSlotsStatus(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_getSimSlotsStatus(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setNumOfLiveModems(&self, _arg_serial: i32, _arg_numOfLiveModems: i8) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(&_arg_numOfLiveModems)?;
    Ok(aidl_data)
  }
  fn read_response_setNumOfLiveModems(&self, _arg_serial: i32, _arg_numOfLiveModems: i8, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setPreferredDataModem(&self, _arg_serial: i32, _arg_modemId: i8) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(&_arg_modemId)?;
    Ok(aidl_data)
  }
  fn read_response_setPreferredDataModem(&self, _arg_serial: i32, _arg_modemId: i8, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setResponseFunctions(&self, _arg_radioConfigResponse: &binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_6_config_20_IRadioConfigResponse>, _arg_radioConfigIndication: &binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_6_config_22_IRadioConfigIndication>) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_radioConfigResponse)?;
    aidl_data.write(_arg_radioConfigIndication)?;
    Ok(aidl_data)
  }
  fn read_response_setResponseFunctions(&self, _arg_radioConfigResponse: &binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_6_config_20_IRadioConfigResponse>, _arg_radioConfigIndication: &binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_6_config_22_IRadioConfigIndication>, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setSimSlotsMapping(&self, _arg_serial: i32, _arg_slotMap: &[crate::mangled::_7_android_8_hardware_5_radio_6_config_15_SlotPortMapping]) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(_arg_slotMap)?;
    Ok(aidl_data)
  }
  fn read_response_setSimSlotsMapping(&self, _arg_serial: i32, _arg_slotMap: &[crate::mangled::_7_android_8_hardware_5_radio_6_config_15_SlotPortMapping], _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getSimultaneousCallingSupport(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_getSimultaneousCallingSupport(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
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
impl IRadioConfig for BpRadioConfig {
  fn r#getHalDeviceCapabilities<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getHalDeviceCapabilities(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getHalDeviceCapabilities, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getHalDeviceCapabilities(_arg_serial, _aidl_reply)
  }
  fn r#getNumOfLiveModems<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getNumOfLiveModems(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getNumOfLiveModems, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getNumOfLiveModems(_arg_serial, _aidl_reply)
  }
  fn r#getPhoneCapability<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getPhoneCapability(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getPhoneCapability, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getPhoneCapability(_arg_serial, _aidl_reply)
  }
  fn r#getSimSlotsStatus<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getSimSlotsStatus(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getSimSlotsStatus, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getSimSlotsStatus(_arg_serial, _aidl_reply)
  }
  fn r#setNumOfLiveModems<'a, >(&'a self, _arg_serial: i32, _arg_numOfLiveModems: i8) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setNumOfLiveModems(_arg_serial, _arg_numOfLiveModems)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setNumOfLiveModems, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setNumOfLiveModems(_arg_serial, _arg_numOfLiveModems, _aidl_reply)
  }
  fn r#setPreferredDataModem<'a, >(&'a self, _arg_serial: i32, _arg_modemId: i8) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setPreferredDataModem(_arg_serial, _arg_modemId)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setPreferredDataModem, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setPreferredDataModem(_arg_serial, _arg_modemId, _aidl_reply)
  }
  fn r#setResponseFunctions<'a, 'l1, 'l2, >(&'a self, _arg_radioConfigResponse: &'l1 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_6_config_20_IRadioConfigResponse>, _arg_radioConfigIndication: &'l2 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_6_config_22_IRadioConfigIndication>) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setResponseFunctions(_arg_radioConfigResponse, _arg_radioConfigIndication)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setResponseFunctions, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setResponseFunctions(_arg_radioConfigResponse, _arg_radioConfigIndication, _aidl_reply)
  }
  fn r#setSimSlotsMapping<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_slotMap: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_6_config_15_SlotPortMapping]) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setSimSlotsMapping(_arg_serial, _arg_slotMap)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setSimSlotsMapping, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setSimSlotsMapping(_arg_serial, _arg_slotMap, _aidl_reply)
  }
  fn r#getSimultaneousCallingSupport<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getSimultaneousCallingSupport(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getSimultaneousCallingSupport, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getSimultaneousCallingSupport(_arg_serial, _aidl_reply)
  }
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> {
    let _aidl_version = self.cached_version.load(core::sync::atomic::Ordering::Relaxed);
    if _aidl_version != -1 { return Ok(_aidl_version); }
    let _aidl_data = self.build_parcel_getInterfaceVersion()?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getInterfaceVersion, _aidl_data, FLAG_PRIVATE_LOCAL);
    self.read_response_getInterfaceVersion(_aidl_reply)
  }
}
impl<P: binder::BinderAsyncPool> IRadioConfigAsync<P> for BpRadioConfig {
  fn r#getHalDeviceCapabilities<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getHalDeviceCapabilities(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getHalDeviceCapabilities, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getHalDeviceCapabilities(_arg_serial, _aidl_reply)
      }
    )
  }
  fn r#getNumOfLiveModems<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getNumOfLiveModems(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getNumOfLiveModems, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getNumOfLiveModems(_arg_serial, _aidl_reply)
      }
    )
  }
  fn r#getPhoneCapability<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getPhoneCapability(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getPhoneCapability, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getPhoneCapability(_arg_serial, _aidl_reply)
      }
    )
  }
  fn r#getSimSlotsStatus<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getSimSlotsStatus(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getSimSlotsStatus, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getSimSlotsStatus(_arg_serial, _aidl_reply)
      }
    )
  }
  fn r#setNumOfLiveModems<'a, >(&'a self, _arg_serial: i32, _arg_numOfLiveModems: i8) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setNumOfLiveModems(_arg_serial, _arg_numOfLiveModems) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setNumOfLiveModems, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setNumOfLiveModems(_arg_serial, _arg_numOfLiveModems, _aidl_reply)
      }
    )
  }
  fn r#setPreferredDataModem<'a, >(&'a self, _arg_serial: i32, _arg_modemId: i8) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setPreferredDataModem(_arg_serial, _arg_modemId) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setPreferredDataModem, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setPreferredDataModem(_arg_serial, _arg_modemId, _aidl_reply)
      }
    )
  }
  fn r#setResponseFunctions<'a, >(&'a self, _arg_radioConfigResponse: &'a binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_6_config_20_IRadioConfigResponse>, _arg_radioConfigIndication: &'a binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_6_config_22_IRadioConfigIndication>) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setResponseFunctions(_arg_radioConfigResponse, _arg_radioConfigIndication) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setResponseFunctions, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setResponseFunctions(_arg_radioConfigResponse, _arg_radioConfigIndication, _aidl_reply)
      }
    )
  }
  fn r#setSimSlotsMapping<'a, >(&'a self, _arg_serial: i32, _arg_slotMap: &'a [crate::mangled::_7_android_8_hardware_5_radio_6_config_15_SlotPortMapping]) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setSimSlotsMapping(_arg_serial, _arg_slotMap) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setSimSlotsMapping, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setSimSlotsMapping(_arg_serial, _arg_slotMap, _aidl_reply)
      }
    )
  }
  fn r#getSimultaneousCallingSupport<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getSimultaneousCallingSupport(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getSimultaneousCallingSupport, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getSimultaneousCallingSupport(_arg_serial, _aidl_reply)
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
impl IRadioConfig for binder::binder_impl::Binder<BnRadioConfig> {
  fn r#getHalDeviceCapabilities<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#getHalDeviceCapabilities(_arg_serial) }
  fn r#getNumOfLiveModems<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#getNumOfLiveModems(_arg_serial) }
  fn r#getPhoneCapability<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#getPhoneCapability(_arg_serial) }
  fn r#getSimSlotsStatus<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#getSimSlotsStatus(_arg_serial) }
  fn r#setNumOfLiveModems<'a, >(&'a self, _arg_serial: i32, _arg_numOfLiveModems: i8) -> binder::Result<()> { self.0.r#setNumOfLiveModems(_arg_serial, _arg_numOfLiveModems) }
  fn r#setPreferredDataModem<'a, >(&'a self, _arg_serial: i32, _arg_modemId: i8) -> binder::Result<()> { self.0.r#setPreferredDataModem(_arg_serial, _arg_modemId) }
  fn r#setResponseFunctions<'a, 'l1, 'l2, >(&'a self, _arg_radioConfigResponse: &'l1 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_6_config_20_IRadioConfigResponse>, _arg_radioConfigIndication: &'l2 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_6_config_22_IRadioConfigIndication>) -> binder::Result<()> { self.0.r#setResponseFunctions(_arg_radioConfigResponse, _arg_radioConfigIndication) }
  fn r#setSimSlotsMapping<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_slotMap: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_6_config_15_SlotPortMapping]) -> binder::Result<()> { self.0.r#setSimSlotsMapping(_arg_serial, _arg_slotMap) }
  fn r#getSimultaneousCallingSupport<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#getSimultaneousCallingSupport(_arg_serial) }
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> { self.0.r#getInterfaceVersion() }
}
fn on_transact(_aidl_service: &dyn IRadioConfig, _aidl_code: binder::binder_impl::TransactionCode, _aidl_data: &binder::binder_impl::BorrowedParcel<'_>, _aidl_reply: &mut binder::binder_impl::BorrowedParcel<'_>) -> core::result::Result<(), binder::StatusCode> {
  match _aidl_code {
    transactions::r#getHalDeviceCapabilities => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getHalDeviceCapabilities(_arg_serial);
      Ok(())
    }
    transactions::r#getNumOfLiveModems => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getNumOfLiveModems(_arg_serial);
      Ok(())
    }
    transactions::r#getPhoneCapability => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getPhoneCapability(_arg_serial);
      Ok(())
    }
    transactions::r#getSimSlotsStatus => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getSimSlotsStatus(_arg_serial);
      Ok(())
    }
    transactions::r#setNumOfLiveModems => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_numOfLiveModems: i8 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setNumOfLiveModems(_arg_serial, _arg_numOfLiveModems);
      Ok(())
    }
    transactions::r#setPreferredDataModem => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_modemId: i8 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setPreferredDataModem(_arg_serial, _arg_modemId);
      Ok(())
    }
    transactions::r#setResponseFunctions => {
      let _arg_radioConfigResponse: binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_6_config_20_IRadioConfigResponse> = _aidl_data.read()?;
      let _arg_radioConfigIndication: binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_6_config_22_IRadioConfigIndication> = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setResponseFunctions(&_arg_radioConfigResponse, &_arg_radioConfigIndication);
      Ok(())
    }
    transactions::r#setSimSlotsMapping => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_slotMap: alloc::vec::Vec<crate::mangled::_7_android_8_hardware_5_radio_6_config_15_SlotPortMapping> = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setSimSlotsMapping(_arg_serial, &_arg_slotMap);
      Ok(())
    }
    transactions::r#getSimultaneousCallingSupport => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getSimultaneousCallingSupport(_arg_serial);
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
 pub use super::r#IRadioConfig as _7_android_8_hardware_5_radio_6_config_12_IRadioConfig;
}
