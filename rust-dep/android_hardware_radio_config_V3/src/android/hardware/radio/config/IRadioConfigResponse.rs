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
  IRadioConfigResponse["android.hardware.radio.config.IRadioConfigResponse"] {
    native: BnRadioConfigResponse(on_transact),
    proxy: BpRadioConfigResponse {
      cached_version: core::sync::atomic::AtomicI32 = core::sync::atomic::AtomicI32::new(-1)
    },
    async: IRadioConfigResponseAsync(try_into_local_async),
    stability: binder::binder_impl::Stability::Vintf,
  }
}
pub trait IRadioConfigResponse: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.config.IRadioConfigResponse" }
  fn r#getHalDeviceCapabilitiesResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_modemReducedFeatureSet1: bool) -> binder::Result<()>;
  fn r#getNumOfLiveModemsResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_numOfLiveModems: i8) -> binder::Result<()>;
  fn r#getPhoneCapabilityResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_phoneCapability: &'l2 crate::mangled::_7_android_8_hardware_5_radio_6_config_15_PhoneCapability) -> binder::Result<()>;
  fn r#getSimSlotsStatusResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_slotStatus: &'l2 [crate::mangled::_7_android_8_hardware_5_radio_6_config_13_SimSlotStatus]) -> binder::Result<()>;
  fn r#setNumOfLiveModemsResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#setPreferredDataModemResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#setSimSlotsMappingResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#getSimultaneousCallingSupportResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enabledLogicalSlots: &'l2 [i32]) -> binder::Result<()>;
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> {
    Ok(VERSION)
  }
  fn try_as_async_server<'a>(&'a self) -> Option<&'a (dyn IRadioConfigResponseAsyncServer + Send + Sync)> {
    None
  }
}
pub trait IRadioConfigResponseAsync<P>: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.config.IRadioConfigResponse" }
  fn r#getHalDeviceCapabilitiesResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_modemReducedFeatureSet1: bool) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getNumOfLiveModemsResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_numOfLiveModems: i8) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getPhoneCapabilityResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_phoneCapability: &'a crate::mangled::_7_android_8_hardware_5_radio_6_config_15_PhoneCapability) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getSimSlotsStatusResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_slotStatus: &'a [crate::mangled::_7_android_8_hardware_5_radio_6_config_13_SimSlotStatus]) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setNumOfLiveModemsResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setPreferredDataModemResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setSimSlotsMappingResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getSimultaneousCallingSupportResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enabledLogicalSlots: &'a [i32]) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::BoxFuture<'a, binder::Result<i32>> {
    Box::pin(async move { Ok(VERSION) })
  }
}
#[::async_trait::async_trait]
pub trait IRadioConfigResponseAsyncServer: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.config.IRadioConfigResponse" }
  async fn r#getHalDeviceCapabilitiesResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_modemReducedFeatureSet1: bool) -> binder::Result<()>;
  async fn r#getNumOfLiveModemsResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_numOfLiveModems: i8) -> binder::Result<()>;
  async fn r#getPhoneCapabilityResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_phoneCapability: &'l2 crate::mangled::_7_android_8_hardware_5_radio_6_config_15_PhoneCapability) -> binder::Result<()>;
  async fn r#getSimSlotsStatusResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_slotStatus: &'l2 [crate::mangled::_7_android_8_hardware_5_radio_6_config_13_SimSlotStatus]) -> binder::Result<()>;
  async fn r#setNumOfLiveModemsResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#setPreferredDataModemResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#setSimSlotsMappingResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#getSimultaneousCallingSupportResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enabledLogicalSlots: &'l2 [i32]) -> binder::Result<()>;
}
impl BnRadioConfigResponse {
  /// Create a new async binder service.
  pub fn new_async_binder<T, R>(inner: T, rt: R, features: binder::BinderFeatures) -> binder::Strong<dyn IRadioConfigResponse>
  where
    T: IRadioConfigResponseAsyncServer + binder::Interface + Send + Sync + 'static,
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
    impl<T, R> IRadioConfigResponse for Wrapper<T, R>
    where
      T: IRadioConfigResponseAsyncServer + Send + Sync + 'static,
      R: binder::binder_impl::BinderAsyncRuntime + Send + Sync + 'static,
    {
      fn r#getHalDeviceCapabilitiesResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_modemReducedFeatureSet1: bool) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getHalDeviceCapabilitiesResponse(_arg_info, _arg_modemReducedFeatureSet1))
      }
      fn r#getNumOfLiveModemsResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_numOfLiveModems: i8) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getNumOfLiveModemsResponse(_arg_info, _arg_numOfLiveModems))
      }
      fn r#getPhoneCapabilityResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_phoneCapability: &'l2 crate::mangled::_7_android_8_hardware_5_radio_6_config_15_PhoneCapability) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getPhoneCapabilityResponse(_arg_info, _arg_phoneCapability))
      }
      fn r#getSimSlotsStatusResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_slotStatus: &'l2 [crate::mangled::_7_android_8_hardware_5_radio_6_config_13_SimSlotStatus]) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getSimSlotsStatusResponse(_arg_info, _arg_slotStatus))
      }
      fn r#setNumOfLiveModemsResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setNumOfLiveModemsResponse(_arg_info))
      }
      fn r#setPreferredDataModemResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setPreferredDataModemResponse(_arg_info))
      }
      fn r#setSimSlotsMappingResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setSimSlotsMappingResponse(_arg_info))
      }
      fn r#getSimultaneousCallingSupportResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enabledLogicalSlots: &'l2 [i32]) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getSimultaneousCallingSupportResponse(_arg_info, _arg_enabledLogicalSlots))
      }
      fn try_as_async_server(&self) -> Option<&(dyn IRadioConfigResponseAsyncServer + Send + Sync)> {
        Some(&self._inner)
      }
    }
    let wrapped = Wrapper { _inner: inner, _rt: rt };
    Self::new_binder(wrapped, features)
  }
  pub fn try_into_local_async<P: binder::BinderAsyncPool + 'static>(_native: binder::binder_impl::Binder<Self>) -> Option<binder::Strong<dyn IRadioConfigResponseAsync<P>>> {
    struct Wrapper {
      _native: binder::binder_impl::Binder<BnRadioConfigResponse>
    }
    impl binder::Interface for Wrapper {}
    impl<P: binder::BinderAsyncPool> IRadioConfigResponseAsync<P> for Wrapper {
      fn r#getHalDeviceCapabilitiesResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_modemReducedFeatureSet1: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getHalDeviceCapabilitiesResponse(_arg_info, _arg_modemReducedFeatureSet1))
      }
      fn r#getNumOfLiveModemsResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_numOfLiveModems: i8) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getNumOfLiveModemsResponse(_arg_info, _arg_numOfLiveModems))
      }
      fn r#getPhoneCapabilityResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_phoneCapability: &'a crate::mangled::_7_android_8_hardware_5_radio_6_config_15_PhoneCapability) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getPhoneCapabilityResponse(_arg_info, _arg_phoneCapability))
      }
      fn r#getSimSlotsStatusResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_slotStatus: &'a [crate::mangled::_7_android_8_hardware_5_radio_6_config_13_SimSlotStatus]) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getSimSlotsStatusResponse(_arg_info, _arg_slotStatus))
      }
      fn r#setNumOfLiveModemsResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setNumOfLiveModemsResponse(_arg_info))
      }
      fn r#setPreferredDataModemResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setPreferredDataModemResponse(_arg_info))
      }
      fn r#setSimSlotsMappingResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setSimSlotsMappingResponse(_arg_info))
      }
      fn r#getSimultaneousCallingSupportResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enabledLogicalSlots: &'a [i32]) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getSimultaneousCallingSupportResponse(_arg_info, _arg_enabledLogicalSlots))
      }
    }
    if _native.try_as_async_server().is_some() {
      Some(binder::Strong::new(Box::new(Wrapper { _native }) as Box<dyn IRadioConfigResponseAsync<P>>))
    } else {
      None
    }
  }
}
pub mod transactions {
  pub const r#getHalDeviceCapabilitiesResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 0;
  pub const r#getNumOfLiveModemsResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 1;
  pub const r#getPhoneCapabilityResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 2;
  pub const r#getSimSlotsStatusResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 3;
  pub const r#setNumOfLiveModemsResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 4;
  pub const r#setPreferredDataModemResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 5;
  pub const r#setSimSlotsMappingResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 6;
  pub const r#getSimultaneousCallingSupportResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 7;
  pub const r#getInterfaceVersion: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 16777214;
}
pub const VERSION: i32 = 3;
impl BpRadioConfigResponse {
  fn build_parcel_getHalDeviceCapabilitiesResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_modemReducedFeatureSet1: bool) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(&_arg_modemReducedFeatureSet1)?;
    Ok(aidl_data)
  }
  fn read_response_getHalDeviceCapabilitiesResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_modemReducedFeatureSet1: bool, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getNumOfLiveModemsResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_numOfLiveModems: i8) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(&_arg_numOfLiveModems)?;
    Ok(aidl_data)
  }
  fn read_response_getNumOfLiveModemsResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_numOfLiveModems: i8, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getPhoneCapabilityResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_phoneCapability: &crate::mangled::_7_android_8_hardware_5_radio_6_config_15_PhoneCapability) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(_arg_phoneCapability)?;
    Ok(aidl_data)
  }
  fn read_response_getPhoneCapabilityResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_phoneCapability: &crate::mangled::_7_android_8_hardware_5_radio_6_config_15_PhoneCapability, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getSimSlotsStatusResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_slotStatus: &[crate::mangled::_7_android_8_hardware_5_radio_6_config_13_SimSlotStatus]) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(_arg_slotStatus)?;
    Ok(aidl_data)
  }
  fn read_response_getSimSlotsStatusResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_slotStatus: &[crate::mangled::_7_android_8_hardware_5_radio_6_config_13_SimSlotStatus], _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setNumOfLiveModemsResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_setNumOfLiveModemsResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setPreferredDataModemResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_setPreferredDataModemResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setSimSlotsMappingResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_setSimSlotsMappingResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getSimultaneousCallingSupportResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enabledLogicalSlots: &[i32]) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(_arg_enabledLogicalSlots)?;
    Ok(aidl_data)
  }
  fn read_response_getSimultaneousCallingSupportResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enabledLogicalSlots: &[i32], _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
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
impl IRadioConfigResponse for BpRadioConfigResponse {
  fn r#getHalDeviceCapabilitiesResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_modemReducedFeatureSet1: bool) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getHalDeviceCapabilitiesResponse(_arg_info, _arg_modemReducedFeatureSet1)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getHalDeviceCapabilitiesResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getHalDeviceCapabilitiesResponse(_arg_info, _arg_modemReducedFeatureSet1, _aidl_reply)
  }
  fn r#getNumOfLiveModemsResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_numOfLiveModems: i8) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getNumOfLiveModemsResponse(_arg_info, _arg_numOfLiveModems)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getNumOfLiveModemsResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getNumOfLiveModemsResponse(_arg_info, _arg_numOfLiveModems, _aidl_reply)
  }
  fn r#getPhoneCapabilityResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_phoneCapability: &'l2 crate::mangled::_7_android_8_hardware_5_radio_6_config_15_PhoneCapability) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getPhoneCapabilityResponse(_arg_info, _arg_phoneCapability)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getPhoneCapabilityResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getPhoneCapabilityResponse(_arg_info, _arg_phoneCapability, _aidl_reply)
  }
  fn r#getSimSlotsStatusResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_slotStatus: &'l2 [crate::mangled::_7_android_8_hardware_5_radio_6_config_13_SimSlotStatus]) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getSimSlotsStatusResponse(_arg_info, _arg_slotStatus)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getSimSlotsStatusResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getSimSlotsStatusResponse(_arg_info, _arg_slotStatus, _aidl_reply)
  }
  fn r#setNumOfLiveModemsResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setNumOfLiveModemsResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setNumOfLiveModemsResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setNumOfLiveModemsResponse(_arg_info, _aidl_reply)
  }
  fn r#setPreferredDataModemResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setPreferredDataModemResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setPreferredDataModemResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setPreferredDataModemResponse(_arg_info, _aidl_reply)
  }
  fn r#setSimSlotsMappingResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setSimSlotsMappingResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setSimSlotsMappingResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setSimSlotsMappingResponse(_arg_info, _aidl_reply)
  }
  fn r#getSimultaneousCallingSupportResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enabledLogicalSlots: &'l2 [i32]) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getSimultaneousCallingSupportResponse(_arg_info, _arg_enabledLogicalSlots)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getSimultaneousCallingSupportResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getSimultaneousCallingSupportResponse(_arg_info, _arg_enabledLogicalSlots, _aidl_reply)
  }
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> {
    let _aidl_version = self.cached_version.load(core::sync::atomic::Ordering::Relaxed);
    if _aidl_version != -1 { return Ok(_aidl_version); }
    let _aidl_data = self.build_parcel_getInterfaceVersion()?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getInterfaceVersion, _aidl_data, FLAG_PRIVATE_LOCAL);
    self.read_response_getInterfaceVersion(_aidl_reply)
  }
}
impl<P: binder::BinderAsyncPool> IRadioConfigResponseAsync<P> for BpRadioConfigResponse {
  fn r#getHalDeviceCapabilitiesResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_modemReducedFeatureSet1: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getHalDeviceCapabilitiesResponse(_arg_info, _arg_modemReducedFeatureSet1) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getHalDeviceCapabilitiesResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getHalDeviceCapabilitiesResponse(_arg_info, _arg_modemReducedFeatureSet1, _aidl_reply)
      }
    )
  }
  fn r#getNumOfLiveModemsResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_numOfLiveModems: i8) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getNumOfLiveModemsResponse(_arg_info, _arg_numOfLiveModems) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getNumOfLiveModemsResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getNumOfLiveModemsResponse(_arg_info, _arg_numOfLiveModems, _aidl_reply)
      }
    )
  }
  fn r#getPhoneCapabilityResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_phoneCapability: &'a crate::mangled::_7_android_8_hardware_5_radio_6_config_15_PhoneCapability) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getPhoneCapabilityResponse(_arg_info, _arg_phoneCapability) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getPhoneCapabilityResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getPhoneCapabilityResponse(_arg_info, _arg_phoneCapability, _aidl_reply)
      }
    )
  }
  fn r#getSimSlotsStatusResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_slotStatus: &'a [crate::mangled::_7_android_8_hardware_5_radio_6_config_13_SimSlotStatus]) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getSimSlotsStatusResponse(_arg_info, _arg_slotStatus) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getSimSlotsStatusResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getSimSlotsStatusResponse(_arg_info, _arg_slotStatus, _aidl_reply)
      }
    )
  }
  fn r#setNumOfLiveModemsResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setNumOfLiveModemsResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setNumOfLiveModemsResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setNumOfLiveModemsResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#setPreferredDataModemResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setPreferredDataModemResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setPreferredDataModemResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setPreferredDataModemResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#setSimSlotsMappingResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setSimSlotsMappingResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setSimSlotsMappingResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setSimSlotsMappingResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#getSimultaneousCallingSupportResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enabledLogicalSlots: &'a [i32]) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getSimultaneousCallingSupportResponse(_arg_info, _arg_enabledLogicalSlots) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getSimultaneousCallingSupportResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getSimultaneousCallingSupportResponse(_arg_info, _arg_enabledLogicalSlots, _aidl_reply)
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
impl IRadioConfigResponse for binder::binder_impl::Binder<BnRadioConfigResponse> {
  fn r#getHalDeviceCapabilitiesResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_modemReducedFeatureSet1: bool) -> binder::Result<()> { self.0.r#getHalDeviceCapabilitiesResponse(_arg_info, _arg_modemReducedFeatureSet1) }
  fn r#getNumOfLiveModemsResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_numOfLiveModems: i8) -> binder::Result<()> { self.0.r#getNumOfLiveModemsResponse(_arg_info, _arg_numOfLiveModems) }
  fn r#getPhoneCapabilityResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_phoneCapability: &'l2 crate::mangled::_7_android_8_hardware_5_radio_6_config_15_PhoneCapability) -> binder::Result<()> { self.0.r#getPhoneCapabilityResponse(_arg_info, _arg_phoneCapability) }
  fn r#getSimSlotsStatusResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_slotStatus: &'l2 [crate::mangled::_7_android_8_hardware_5_radio_6_config_13_SimSlotStatus]) -> binder::Result<()> { self.0.r#getSimSlotsStatusResponse(_arg_info, _arg_slotStatus) }
  fn r#setNumOfLiveModemsResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#setNumOfLiveModemsResponse(_arg_info) }
  fn r#setPreferredDataModemResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#setPreferredDataModemResponse(_arg_info) }
  fn r#setSimSlotsMappingResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#setSimSlotsMappingResponse(_arg_info) }
  fn r#getSimultaneousCallingSupportResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enabledLogicalSlots: &'l2 [i32]) -> binder::Result<()> { self.0.r#getSimultaneousCallingSupportResponse(_arg_info, _arg_enabledLogicalSlots) }
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> { self.0.r#getInterfaceVersion() }
}
fn on_transact(_aidl_service: &dyn IRadioConfigResponse, _aidl_code: binder::binder_impl::TransactionCode, _aidl_data: &binder::binder_impl::BorrowedParcel<'_>, _aidl_reply: &mut binder::binder_impl::BorrowedParcel<'_>) -> core::result::Result<(), binder::StatusCode> {
  match _aidl_code {
    transactions::r#getHalDeviceCapabilitiesResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_modemReducedFeatureSet1: bool = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getHalDeviceCapabilitiesResponse(&_arg_info, _arg_modemReducedFeatureSet1);
      Ok(())
    }
    transactions::r#getNumOfLiveModemsResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_numOfLiveModems: i8 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getNumOfLiveModemsResponse(&_arg_info, _arg_numOfLiveModems);
      Ok(())
    }
    transactions::r#getPhoneCapabilityResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_phoneCapability: crate::mangled::_7_android_8_hardware_5_radio_6_config_15_PhoneCapability = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getPhoneCapabilityResponse(&_arg_info, &_arg_phoneCapability);
      Ok(())
    }
    transactions::r#getSimSlotsStatusResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_slotStatus: alloc::vec::Vec<crate::mangled::_7_android_8_hardware_5_radio_6_config_13_SimSlotStatus> = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getSimSlotsStatusResponse(&_arg_info, &_arg_slotStatus);
      Ok(())
    }
    transactions::r#setNumOfLiveModemsResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setNumOfLiveModemsResponse(&_arg_info);
      Ok(())
    }
    transactions::r#setPreferredDataModemResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setPreferredDataModemResponse(&_arg_info);
      Ok(())
    }
    transactions::r#setSimSlotsMappingResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setSimSlotsMappingResponse(&_arg_info);
      Ok(())
    }
    transactions::r#getSimultaneousCallingSupportResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_enabledLogicalSlots: alloc::vec::Vec<i32> = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getSimultaneousCallingSupportResponse(&_arg_info, &_arg_enabledLogicalSlots);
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
 pub use super::r#IRadioConfigResponse as _7_android_8_hardware_5_radio_6_config_20_IRadioConfigResponse;
}
