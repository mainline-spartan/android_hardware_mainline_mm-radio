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
  IRadioModemIndication["android.hardware.radio.modem.IRadioModemIndication"] {
    native: BnRadioModemIndication(on_transact),
    proxy: BpRadioModemIndication {
      cached_version: core::sync::atomic::AtomicI32 = core::sync::atomic::AtomicI32::new(-1)
    },
    async: IRadioModemIndicationAsync(try_into_local_async),
    stability: binder::binder_impl::Stability::Vintf,
  }
}
pub trait IRadioModemIndication: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.modem.IRadioModemIndication" }
  fn r#hardwareConfigChanged<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_configs: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_5_modem_14_HardwareConfig]) -> binder::Result<()>;
  fn r#modemReset<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_reason: &'l1 str) -> binder::Result<()>;
  fn r#radioCapabilityIndication<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_rc: &'l1 crate::mangled::_7_android_8_hardware_5_radio_5_modem_15_RadioCapability) -> binder::Result<()>;
  fn r#radioStateChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_radioState: crate::mangled::_7_android_8_hardware_5_radio_5_modem_10_RadioState) -> binder::Result<()>;
  fn r#rilConnected<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()>;
  fn r#onImeiMappingChanged<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_imeiInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_5_modem_8_ImeiInfo) -> binder::Result<()>;
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> {
    Ok(VERSION)
  }
  fn try_as_async_server<'a>(&'a self) -> Option<&'a (dyn IRadioModemIndicationAsyncServer + Send + Sync)> {
    None
  }
}
pub trait IRadioModemIndicationAsync<P>: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.modem.IRadioModemIndication" }
  fn r#hardwareConfigChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_configs: &'a [crate::mangled::_7_android_8_hardware_5_radio_5_modem_14_HardwareConfig]) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#modemReset<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_reason: &'a str) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#radioCapabilityIndication<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_rc: &'a crate::mangled::_7_android_8_hardware_5_radio_5_modem_15_RadioCapability) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#radioStateChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_radioState: crate::mangled::_7_android_8_hardware_5_radio_5_modem_10_RadioState) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#rilConnected<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#onImeiMappingChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_imeiInfo: &'a crate::mangled::_7_android_8_hardware_5_radio_5_modem_8_ImeiInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::BoxFuture<'a, binder::Result<i32>> {
    Box::pin(async move { Ok(VERSION) })
  }
}
#[::async_trait::async_trait]
pub trait IRadioModemIndicationAsyncServer: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.modem.IRadioModemIndication" }
  async fn r#hardwareConfigChanged<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_configs: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_5_modem_14_HardwareConfig]) -> binder::Result<()>;
  async fn r#modemReset<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_reason: &'l1 str) -> binder::Result<()>;
  async fn r#radioCapabilityIndication<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_rc: &'l1 crate::mangled::_7_android_8_hardware_5_radio_5_modem_15_RadioCapability) -> binder::Result<()>;
  async fn r#radioStateChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_radioState: crate::mangled::_7_android_8_hardware_5_radio_5_modem_10_RadioState) -> binder::Result<()>;
  async fn r#rilConnected<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()>;
  async fn r#onImeiMappingChanged<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_imeiInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_5_modem_8_ImeiInfo) -> binder::Result<()>;
}
impl BnRadioModemIndication {
  /// Create a new async binder service.
  pub fn new_async_binder<T, R>(inner: T, rt: R, features: binder::BinderFeatures) -> binder::Strong<dyn IRadioModemIndication>
  where
    T: IRadioModemIndicationAsyncServer + binder::Interface + Send + Sync + 'static,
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
    impl<T, R> IRadioModemIndication for Wrapper<T, R>
    where
      T: IRadioModemIndicationAsyncServer + Send + Sync + 'static,
      R: binder::binder_impl::BinderAsyncRuntime + Send + Sync + 'static,
    {
      fn r#hardwareConfigChanged<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_configs: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_5_modem_14_HardwareConfig]) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#hardwareConfigChanged(_arg_type, _arg_configs))
      }
      fn r#modemReset<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_reason: &'l1 str) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#modemReset(_arg_type, _arg_reason))
      }
      fn r#radioCapabilityIndication<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_rc: &'l1 crate::mangled::_7_android_8_hardware_5_radio_5_modem_15_RadioCapability) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#radioCapabilityIndication(_arg_type, _arg_rc))
      }
      fn r#radioStateChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_radioState: crate::mangled::_7_android_8_hardware_5_radio_5_modem_10_RadioState) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#radioStateChanged(_arg_type, _arg_radioState))
      }
      fn r#rilConnected<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#rilConnected(_arg_type))
      }
      fn r#onImeiMappingChanged<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_imeiInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_5_modem_8_ImeiInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#onImeiMappingChanged(_arg_type, _arg_imeiInfo))
      }
      fn try_as_async_server(&self) -> Option<&(dyn IRadioModemIndicationAsyncServer + Send + Sync)> {
        Some(&self._inner)
      }
    }
    let wrapped = Wrapper { _inner: inner, _rt: rt };
    Self::new_binder(wrapped, features)
  }
  pub fn try_into_local_async<P: binder::BinderAsyncPool + 'static>(_native: binder::binder_impl::Binder<Self>) -> Option<binder::Strong<dyn IRadioModemIndicationAsync<P>>> {
    struct Wrapper {
      _native: binder::binder_impl::Binder<BnRadioModemIndication>
    }
    impl binder::Interface for Wrapper {}
    impl<P: binder::BinderAsyncPool> IRadioModemIndicationAsync<P> for Wrapper {
      fn r#hardwareConfigChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_configs: &'a [crate::mangled::_7_android_8_hardware_5_radio_5_modem_14_HardwareConfig]) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#hardwareConfigChanged(_arg_type, _arg_configs))
      }
      fn r#modemReset<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_reason: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#modemReset(_arg_type, _arg_reason))
      }
      fn r#radioCapabilityIndication<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_rc: &'a crate::mangled::_7_android_8_hardware_5_radio_5_modem_15_RadioCapability) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#radioCapabilityIndication(_arg_type, _arg_rc))
      }
      fn r#radioStateChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_radioState: crate::mangled::_7_android_8_hardware_5_radio_5_modem_10_RadioState) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#radioStateChanged(_arg_type, _arg_radioState))
      }
      fn r#rilConnected<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#rilConnected(_arg_type))
      }
      fn r#onImeiMappingChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_imeiInfo: &'a crate::mangled::_7_android_8_hardware_5_radio_5_modem_8_ImeiInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#onImeiMappingChanged(_arg_type, _arg_imeiInfo))
      }
    }
    if _native.try_as_async_server().is_some() {
      Some(binder::Strong::new(Box::new(Wrapper { _native }) as Box<dyn IRadioModemIndicationAsync<P>>))
    } else {
      None
    }
  }
}
pub mod transactions {
  pub const r#hardwareConfigChanged: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 0;
  pub const r#modemReset: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 1;
  pub const r#radioCapabilityIndication: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 2;
  pub const r#radioStateChanged: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 3;
  pub const r#rilConnected: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 4;
  pub const r#onImeiMappingChanged: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 5;
  pub const r#getInterfaceVersion: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 16777214;
}
pub const VERSION: i32 = 3;
impl BpRadioModemIndication {
  fn build_parcel_hardwareConfigChanged(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_configs: &[crate::mangled::_7_android_8_hardware_5_radio_5_modem_14_HardwareConfig]) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_type)?;
    aidl_data.write(_arg_configs)?;
    Ok(aidl_data)
  }
  fn read_response_hardwareConfigChanged(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_configs: &[crate::mangled::_7_android_8_hardware_5_radio_5_modem_14_HardwareConfig], _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_modemReset(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_reason: &str) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_type)?;
    aidl_data.write(_arg_reason)?;
    Ok(aidl_data)
  }
  fn read_response_modemReset(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_reason: &str, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_radioCapabilityIndication(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_rc: &crate::mangled::_7_android_8_hardware_5_radio_5_modem_15_RadioCapability) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_type)?;
    aidl_data.write(_arg_rc)?;
    Ok(aidl_data)
  }
  fn read_response_radioCapabilityIndication(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_rc: &crate::mangled::_7_android_8_hardware_5_radio_5_modem_15_RadioCapability, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_radioStateChanged(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_radioState: crate::mangled::_7_android_8_hardware_5_radio_5_modem_10_RadioState) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_type)?;
    aidl_data.write(&_arg_radioState)?;
    Ok(aidl_data)
  }
  fn read_response_radioStateChanged(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_radioState: crate::mangled::_7_android_8_hardware_5_radio_5_modem_10_RadioState, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_rilConnected(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_type)?;
    Ok(aidl_data)
  }
  fn read_response_rilConnected(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_onImeiMappingChanged(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_imeiInfo: &crate::mangled::_7_android_8_hardware_5_radio_5_modem_8_ImeiInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_type)?;
    aidl_data.write(_arg_imeiInfo)?;
    Ok(aidl_data)
  }
  fn read_response_onImeiMappingChanged(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_imeiInfo: &crate::mangled::_7_android_8_hardware_5_radio_5_modem_8_ImeiInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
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
impl IRadioModemIndication for BpRadioModemIndication {
  fn r#hardwareConfigChanged<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_configs: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_5_modem_14_HardwareConfig]) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_hardwareConfigChanged(_arg_type, _arg_configs)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#hardwareConfigChanged, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_hardwareConfigChanged(_arg_type, _arg_configs, _aidl_reply)
  }
  fn r#modemReset<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_reason: &'l1 str) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_modemReset(_arg_type, _arg_reason)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#modemReset, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_modemReset(_arg_type, _arg_reason, _aidl_reply)
  }
  fn r#radioCapabilityIndication<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_rc: &'l1 crate::mangled::_7_android_8_hardware_5_radio_5_modem_15_RadioCapability) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_radioCapabilityIndication(_arg_type, _arg_rc)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#radioCapabilityIndication, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_radioCapabilityIndication(_arg_type, _arg_rc, _aidl_reply)
  }
  fn r#radioStateChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_radioState: crate::mangled::_7_android_8_hardware_5_radio_5_modem_10_RadioState) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_radioStateChanged(_arg_type, _arg_radioState)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#radioStateChanged, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_radioStateChanged(_arg_type, _arg_radioState, _aidl_reply)
  }
  fn r#rilConnected<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_rilConnected(_arg_type)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#rilConnected, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_rilConnected(_arg_type, _aidl_reply)
  }
  fn r#onImeiMappingChanged<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_imeiInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_5_modem_8_ImeiInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_onImeiMappingChanged(_arg_type, _arg_imeiInfo)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#onImeiMappingChanged, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_onImeiMappingChanged(_arg_type, _arg_imeiInfo, _aidl_reply)
  }
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> {
    let _aidl_version = self.cached_version.load(core::sync::atomic::Ordering::Relaxed);
    if _aidl_version != -1 { return Ok(_aidl_version); }
    let _aidl_data = self.build_parcel_getInterfaceVersion()?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getInterfaceVersion, _aidl_data, FLAG_PRIVATE_LOCAL);
    self.read_response_getInterfaceVersion(_aidl_reply)
  }
}
impl<P: binder::BinderAsyncPool> IRadioModemIndicationAsync<P> for BpRadioModemIndication {
  fn r#hardwareConfigChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_configs: &'a [crate::mangled::_7_android_8_hardware_5_radio_5_modem_14_HardwareConfig]) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_hardwareConfigChanged(_arg_type, _arg_configs) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#hardwareConfigChanged, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_hardwareConfigChanged(_arg_type, _arg_configs, _aidl_reply)
      }
    )
  }
  fn r#modemReset<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_reason: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_modemReset(_arg_type, _arg_reason) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#modemReset, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_modemReset(_arg_type, _arg_reason, _aidl_reply)
      }
    )
  }
  fn r#radioCapabilityIndication<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_rc: &'a crate::mangled::_7_android_8_hardware_5_radio_5_modem_15_RadioCapability) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_radioCapabilityIndication(_arg_type, _arg_rc) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#radioCapabilityIndication, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_radioCapabilityIndication(_arg_type, _arg_rc, _aidl_reply)
      }
    )
  }
  fn r#radioStateChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_radioState: crate::mangled::_7_android_8_hardware_5_radio_5_modem_10_RadioState) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_radioStateChanged(_arg_type, _arg_radioState) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#radioStateChanged, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_radioStateChanged(_arg_type, _arg_radioState, _aidl_reply)
      }
    )
  }
  fn r#rilConnected<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_rilConnected(_arg_type) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#rilConnected, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_rilConnected(_arg_type, _aidl_reply)
      }
    )
  }
  fn r#onImeiMappingChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_imeiInfo: &'a crate::mangled::_7_android_8_hardware_5_radio_5_modem_8_ImeiInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_onImeiMappingChanged(_arg_type, _arg_imeiInfo) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#onImeiMappingChanged, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_onImeiMappingChanged(_arg_type, _arg_imeiInfo, _aidl_reply)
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
impl IRadioModemIndication for binder::binder_impl::Binder<BnRadioModemIndication> {
  fn r#hardwareConfigChanged<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_configs: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_5_modem_14_HardwareConfig]) -> binder::Result<()> { self.0.r#hardwareConfigChanged(_arg_type, _arg_configs) }
  fn r#modemReset<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_reason: &'l1 str) -> binder::Result<()> { self.0.r#modemReset(_arg_type, _arg_reason) }
  fn r#radioCapabilityIndication<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_rc: &'l1 crate::mangled::_7_android_8_hardware_5_radio_5_modem_15_RadioCapability) -> binder::Result<()> { self.0.r#radioCapabilityIndication(_arg_type, _arg_rc) }
  fn r#radioStateChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_radioState: crate::mangled::_7_android_8_hardware_5_radio_5_modem_10_RadioState) -> binder::Result<()> { self.0.r#radioStateChanged(_arg_type, _arg_radioState) }
  fn r#rilConnected<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()> { self.0.r#rilConnected(_arg_type) }
  fn r#onImeiMappingChanged<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_imeiInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_5_modem_8_ImeiInfo) -> binder::Result<()> { self.0.r#onImeiMappingChanged(_arg_type, _arg_imeiInfo) }
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> { self.0.r#getInterfaceVersion() }
}
fn on_transact(_aidl_service: &dyn IRadioModemIndication, _aidl_code: binder::binder_impl::TransactionCode, _aidl_data: &binder::binder_impl::BorrowedParcel<'_>, _aidl_reply: &mut binder::binder_impl::BorrowedParcel<'_>) -> core::result::Result<(), binder::StatusCode> {
  match _aidl_code {
    transactions::r#hardwareConfigChanged => {
      let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
      let _arg_configs: alloc::vec::Vec<crate::mangled::_7_android_8_hardware_5_radio_5_modem_14_HardwareConfig> = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#hardwareConfigChanged(_arg_type, &_arg_configs);
      Ok(())
    }
    transactions::r#modemReset => {
      let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
      let _arg_reason: alloc::string::String = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#modemReset(_arg_type, &_arg_reason);
      Ok(())
    }
    transactions::r#radioCapabilityIndication => {
      let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
      let _arg_rc: crate::mangled::_7_android_8_hardware_5_radio_5_modem_15_RadioCapability = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#radioCapabilityIndication(_arg_type, &_arg_rc);
      Ok(())
    }
    transactions::r#radioStateChanged => {
      let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
      let _arg_radioState: crate::mangled::_7_android_8_hardware_5_radio_5_modem_10_RadioState = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#radioStateChanged(_arg_type, _arg_radioState);
      Ok(())
    }
    transactions::r#rilConnected => {
      let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#rilConnected(_arg_type);
      Ok(())
    }
    transactions::r#onImeiMappingChanged => {
      let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
      let _arg_imeiInfo: crate::mangled::_7_android_8_hardware_5_radio_5_modem_8_ImeiInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#onImeiMappingChanged(_arg_type, &_arg_imeiInfo);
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
 pub use super::r#IRadioModemIndication as _7_android_8_hardware_5_radio_5_modem_21_IRadioModemIndication;
}
