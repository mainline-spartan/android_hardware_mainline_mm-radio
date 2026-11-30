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
  IRadioConfigIndication["android.hardware.radio.config.IRadioConfigIndication"] {
    native: BnRadioConfigIndication(on_transact),
    proxy: BpRadioConfigIndication {
      cached_version: core::sync::atomic::AtomicI32 = core::sync::atomic::AtomicI32::new(-1)
    },
    async: IRadioConfigIndicationAsync(try_into_local_async),
    stability: binder::binder_impl::Stability::Vintf,
  }
}
pub trait IRadioConfigIndication: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.config.IRadioConfigIndication" }
  fn r#simSlotsStatusChanged<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_slotStatus: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_6_config_13_SimSlotStatus]) -> binder::Result<()>;
  fn r#onSimultaneousCallingSupportChanged<'a, 'l1, >(&'a self, _arg_enabledLogicalSlots: &'l1 [i32]) -> binder::Result<()>;
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> {
    Ok(VERSION)
  }
  fn try_as_async_server<'a>(&'a self) -> Option<&'a (dyn IRadioConfigIndicationAsyncServer + Send + Sync)> {
    None
  }
}
pub trait IRadioConfigIndicationAsync<P>: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.config.IRadioConfigIndication" }
  fn r#simSlotsStatusChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_slotStatus: &'a [crate::mangled::_7_android_8_hardware_5_radio_6_config_13_SimSlotStatus]) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#onSimultaneousCallingSupportChanged<'a, >(&'a self, _arg_enabledLogicalSlots: &'a [i32]) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::BoxFuture<'a, binder::Result<i32>> {
    Box::pin(async move { Ok(VERSION) })
  }
}
#[::async_trait::async_trait]
pub trait IRadioConfigIndicationAsyncServer: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.config.IRadioConfigIndication" }
  async fn r#simSlotsStatusChanged<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_slotStatus: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_6_config_13_SimSlotStatus]) -> binder::Result<()>;
  async fn r#onSimultaneousCallingSupportChanged<'a, 'l1, >(&'a self, _arg_enabledLogicalSlots: &'l1 [i32]) -> binder::Result<()>;
}
impl BnRadioConfigIndication {
  /// Create a new async binder service.
  pub fn new_async_binder<T, R>(inner: T, rt: R, features: binder::BinderFeatures) -> binder::Strong<dyn IRadioConfigIndication>
  where
    T: IRadioConfigIndicationAsyncServer + binder::Interface + Send + Sync + 'static,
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
    impl<T, R> IRadioConfigIndication for Wrapper<T, R>
    where
      T: IRadioConfigIndicationAsyncServer + Send + Sync + 'static,
      R: binder::binder_impl::BinderAsyncRuntime + Send + Sync + 'static,
    {
      fn r#simSlotsStatusChanged<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_slotStatus: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_6_config_13_SimSlotStatus]) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#simSlotsStatusChanged(_arg_type, _arg_slotStatus))
      }
      fn r#onSimultaneousCallingSupportChanged<'a, 'l1, >(&'a self, _arg_enabledLogicalSlots: &'l1 [i32]) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#onSimultaneousCallingSupportChanged(_arg_enabledLogicalSlots))
      }
      fn try_as_async_server(&self) -> Option<&(dyn IRadioConfigIndicationAsyncServer + Send + Sync)> {
        Some(&self._inner)
      }
    }
    let wrapped = Wrapper { _inner: inner, _rt: rt };
    Self::new_binder(wrapped, features)
  }
  pub fn try_into_local_async<P: binder::BinderAsyncPool + 'static>(_native: binder::binder_impl::Binder<Self>) -> Option<binder::Strong<dyn IRadioConfigIndicationAsync<P>>> {
    struct Wrapper {
      _native: binder::binder_impl::Binder<BnRadioConfigIndication>
    }
    impl binder::Interface for Wrapper {}
    impl<P: binder::BinderAsyncPool> IRadioConfigIndicationAsync<P> for Wrapper {
      fn r#simSlotsStatusChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_slotStatus: &'a [crate::mangled::_7_android_8_hardware_5_radio_6_config_13_SimSlotStatus]) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#simSlotsStatusChanged(_arg_type, _arg_slotStatus))
      }
      fn r#onSimultaneousCallingSupportChanged<'a, >(&'a self, _arg_enabledLogicalSlots: &'a [i32]) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#onSimultaneousCallingSupportChanged(_arg_enabledLogicalSlots))
      }
    }
    if _native.try_as_async_server().is_some() {
      Some(binder::Strong::new(Box::new(Wrapper { _native }) as Box<dyn IRadioConfigIndicationAsync<P>>))
    } else {
      None
    }
  }
}
pub mod transactions {
  pub const r#simSlotsStatusChanged: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 0;
  pub const r#onSimultaneousCallingSupportChanged: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 1;
  pub const r#getInterfaceVersion: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 16777214;
}
pub const VERSION: i32 = 3;
impl BpRadioConfigIndication {
  fn build_parcel_simSlotsStatusChanged(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_slotStatus: &[crate::mangled::_7_android_8_hardware_5_radio_6_config_13_SimSlotStatus]) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_type)?;
    aidl_data.write(_arg_slotStatus)?;
    Ok(aidl_data)
  }
  fn read_response_simSlotsStatusChanged(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_slotStatus: &[crate::mangled::_7_android_8_hardware_5_radio_6_config_13_SimSlotStatus], _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_onSimultaneousCallingSupportChanged(&self, _arg_enabledLogicalSlots: &[i32]) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_enabledLogicalSlots)?;
    Ok(aidl_data)
  }
  fn read_response_onSimultaneousCallingSupportChanged(&self, _arg_enabledLogicalSlots: &[i32], _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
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
impl IRadioConfigIndication for BpRadioConfigIndication {
  fn r#simSlotsStatusChanged<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_slotStatus: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_6_config_13_SimSlotStatus]) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_simSlotsStatusChanged(_arg_type, _arg_slotStatus)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#simSlotsStatusChanged, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_simSlotsStatusChanged(_arg_type, _arg_slotStatus, _aidl_reply)
  }
  fn r#onSimultaneousCallingSupportChanged<'a, 'l1, >(&'a self, _arg_enabledLogicalSlots: &'l1 [i32]) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_onSimultaneousCallingSupportChanged(_arg_enabledLogicalSlots)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#onSimultaneousCallingSupportChanged, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_onSimultaneousCallingSupportChanged(_arg_enabledLogicalSlots, _aidl_reply)
  }
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> {
    let _aidl_version = self.cached_version.load(core::sync::atomic::Ordering::Relaxed);
    if _aidl_version != -1 { return Ok(_aidl_version); }
    let _aidl_data = self.build_parcel_getInterfaceVersion()?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getInterfaceVersion, _aidl_data, FLAG_PRIVATE_LOCAL);
    self.read_response_getInterfaceVersion(_aidl_reply)
  }
}
impl<P: binder::BinderAsyncPool> IRadioConfigIndicationAsync<P> for BpRadioConfigIndication {
  fn r#simSlotsStatusChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_slotStatus: &'a [crate::mangled::_7_android_8_hardware_5_radio_6_config_13_SimSlotStatus]) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_simSlotsStatusChanged(_arg_type, _arg_slotStatus) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#simSlotsStatusChanged, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_simSlotsStatusChanged(_arg_type, _arg_slotStatus, _aidl_reply)
      }
    )
  }
  fn r#onSimultaneousCallingSupportChanged<'a, >(&'a self, _arg_enabledLogicalSlots: &'a [i32]) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_onSimultaneousCallingSupportChanged(_arg_enabledLogicalSlots) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#onSimultaneousCallingSupportChanged, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_onSimultaneousCallingSupportChanged(_arg_enabledLogicalSlots, _aidl_reply)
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
impl IRadioConfigIndication for binder::binder_impl::Binder<BnRadioConfigIndication> {
  fn r#simSlotsStatusChanged<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_slotStatus: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_6_config_13_SimSlotStatus]) -> binder::Result<()> { self.0.r#simSlotsStatusChanged(_arg_type, _arg_slotStatus) }
  fn r#onSimultaneousCallingSupportChanged<'a, 'l1, >(&'a self, _arg_enabledLogicalSlots: &'l1 [i32]) -> binder::Result<()> { self.0.r#onSimultaneousCallingSupportChanged(_arg_enabledLogicalSlots) }
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> { self.0.r#getInterfaceVersion() }
}
fn on_transact(_aidl_service: &dyn IRadioConfigIndication, _aidl_code: binder::binder_impl::TransactionCode, _aidl_data: &binder::binder_impl::BorrowedParcel<'_>, _aidl_reply: &mut binder::binder_impl::BorrowedParcel<'_>) -> core::result::Result<(), binder::StatusCode> {
  match _aidl_code {
    transactions::r#simSlotsStatusChanged => {
      let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
      let _arg_slotStatus: alloc::vec::Vec<crate::mangled::_7_android_8_hardware_5_radio_6_config_13_SimSlotStatus> = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#simSlotsStatusChanged(_arg_type, &_arg_slotStatus);
      Ok(())
    }
    transactions::r#onSimultaneousCallingSupportChanged => {
      let _arg_enabledLogicalSlots: alloc::vec::Vec<i32> = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#onSimultaneousCallingSupportChanged(&_arg_enabledLogicalSlots);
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
 pub use super::r#IRadioConfigIndication as _7_android_8_hardware_5_radio_6_config_22_IRadioConfigIndication;
}
