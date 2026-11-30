#![cfg_attr(not(feature = "std"), no_std)]
#![allow(non_snake_case)]
#![allow(missing_docs)]
extern crate alloc;
#[deprecated(note = "Please access via libbinder_rs binder::")]
pub use binder;
pub mod aidl {
  pub mod android {
    pub mod hardware {
      pub mod radio {
        pub mod config {
          pub mod IRadioConfigIndication {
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
          }
          pub mod IRadioConfigResponse {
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
          }
          pub mod IRadioConfig {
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
          }
          pub mod MultipleEnabledProfilesMode {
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
            use binder::declare_binder_enum;
            declare_binder_enum! {
              #[repr(align(4))]
              r#MultipleEnabledProfilesMode : [i32; 4] {
                r#NONE = 0,
                r#MEP_A1 = 1,
                r#MEP_A2 = 2,
                r#MEP_B = 3,
              }
            }
            pub(crate) mod mangled {
             pub use super::r#MultipleEnabledProfilesMode as _7_android_8_hardware_5_radio_6_config_27_MultipleEnabledProfilesMode;
            }
          }
          pub mod PhoneCapability {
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
            use alloc::boxed::Box;
            #[derive(Debug, Clone)]
            pub struct r#PhoneCapability {
              pub r#maxActiveData: i8,
              pub r#maxActiveInternetData: i8,
              pub r#isInternetLingeringSupported: bool,
              pub r#logicalModemIds: alloc::vec::Vec<u8>,
              pub r#maxActiveVoice: i8,
            }
            pub const r#UNKNOWN: i8 = -1;
            impl Default for r#PhoneCapability {
              fn default() -> Self {
                Self {
                  r#maxActiveData: 0,
                  r#maxActiveInternetData: 0,
                  r#isInternetLingeringSupported: false,
                  r#logicalModemIds: Default::default(),
                  r#maxActiveVoice: -1,
                }
              }
            }
            impl binder::Parcelable for r#PhoneCapability {
              fn write_to_parcel(&self, parcel: &mut binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
                parcel.sized_write(|subparcel| {
                  subparcel.write(&self.r#maxActiveData)?;
                  subparcel.write(&self.r#maxActiveInternetData)?;
                  subparcel.write(&self.r#isInternetLingeringSupported)?;
                  subparcel.write(&self.r#logicalModemIds)?;
                  subparcel.write(&self.r#maxActiveVoice)?;
                  Ok(())
                })
              }
              fn read_from_parcel(&mut self, parcel: &binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
                parcel.sized_read(|subparcel| {
                  if subparcel.has_more_data() {
                    self.r#maxActiveData = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#maxActiveInternetData = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#isInternetLingeringSupported = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#logicalModemIds = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#maxActiveVoice = subparcel.read()?;
                  }
                  Ok(())
                })
              }
            }
            binder::impl_serialize_for_parcelable!(r#PhoneCapability);
            binder::impl_deserialize_for_parcelable!(r#PhoneCapability);
            impl binder::binder_impl::ParcelableMetadata for r#PhoneCapability {
              fn get_descriptor() -> &'static str { "android.hardware.radio.config.PhoneCapability" }
              fn get_stability(&self) -> binder::binder_impl::Stability { binder::binder_impl::Stability::Vintf }
            }
            pub(crate) mod mangled {
             pub use super::r#PhoneCapability as _7_android_8_hardware_5_radio_6_config_15_PhoneCapability;
            }
          }
          pub mod SimPortInfo {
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
            use alloc::boxed::Box;
            #[derive(Debug, Clone)]
            pub struct r#SimPortInfo {
              pub r#iccId: alloc::string::String,
              pub r#logicalSlotId: i32,
              pub r#portActive: bool,
            }
            impl Default for r#SimPortInfo {
              fn default() -> Self {
                Self {
                  r#iccId: Default::default(),
                  r#logicalSlotId: 0,
                  r#portActive: false,
                }
              }
            }
            impl binder::Parcelable for r#SimPortInfo {
              fn write_to_parcel(&self, parcel: &mut binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
                parcel.sized_write(|subparcel| {
                  subparcel.write(&self.r#iccId)?;
                  subparcel.write(&self.r#logicalSlotId)?;
                  subparcel.write(&self.r#portActive)?;
                  Ok(())
                })
              }
              fn read_from_parcel(&mut self, parcel: &binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
                parcel.sized_read(|subparcel| {
                  if subparcel.has_more_data() {
                    self.r#iccId = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#logicalSlotId = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#portActive = subparcel.read()?;
                  }
                  Ok(())
                })
              }
            }
            binder::impl_serialize_for_parcelable!(r#SimPortInfo);
            binder::impl_deserialize_for_parcelable!(r#SimPortInfo);
            impl binder::binder_impl::ParcelableMetadata for r#SimPortInfo {
              fn get_descriptor() -> &'static str { "android.hardware.radio.config.SimPortInfo" }
              fn get_stability(&self) -> binder::binder_impl::Stability { binder::binder_impl::Stability::Vintf }
            }
            pub(crate) mod mangled {
             pub use super::r#SimPortInfo as _7_android_8_hardware_5_radio_6_config_11_SimPortInfo;
            }
          }
          pub mod SimSlotStatus {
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
            use alloc::boxed::Box;
            #[derive(Debug, Clone)]
            pub struct r#SimSlotStatus {
              pub r#cardState: i32,
              pub r#atr: alloc::string::String,
              pub r#eid: alloc::string::String,
              pub r#portInfo: alloc::vec::Vec<crate::mangled::_7_android_8_hardware_5_radio_6_config_11_SimPortInfo>,
              pub r#supportedMepMode: crate::mangled::_7_android_8_hardware_5_radio_6_config_27_MultipleEnabledProfilesMode,
            }
            impl Default for r#SimSlotStatus {
              fn default() -> Self {
                Self {
                  r#cardState: 0,
                  r#atr: Default::default(),
                  r#eid: Default::default(),
                  r#portInfo: Default::default(),
                  r#supportedMepMode: crate::mangled::_7_android_8_hardware_5_radio_6_config_27_MultipleEnabledProfilesMode::NONE,
                }
              }
            }
            impl binder::Parcelable for r#SimSlotStatus {
              fn write_to_parcel(&self, parcel: &mut binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
                parcel.sized_write(|subparcel| {
                  subparcel.write(&self.r#cardState)?;
                  subparcel.write(&self.r#atr)?;
                  subparcel.write(&self.r#eid)?;
                  subparcel.write(&self.r#portInfo)?;
                  subparcel.write(&self.r#supportedMepMode)?;
                  Ok(())
                })
              }
              fn read_from_parcel(&mut self, parcel: &binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
                parcel.sized_read(|subparcel| {
                  if subparcel.has_more_data() {
                    self.r#cardState = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#atr = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#eid = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#portInfo = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#supportedMepMode = subparcel.read()?;
                  }
                  Ok(())
                })
              }
            }
            binder::impl_serialize_for_parcelable!(r#SimSlotStatus);
            binder::impl_deserialize_for_parcelable!(r#SimSlotStatus);
            impl binder::binder_impl::ParcelableMetadata for r#SimSlotStatus {
              fn get_descriptor() -> &'static str { "android.hardware.radio.config.SimSlotStatus" }
              fn get_stability(&self) -> binder::binder_impl::Stability { binder::binder_impl::Stability::Vintf }
            }
            pub(crate) mod mangled {
             pub use super::r#SimSlotStatus as _7_android_8_hardware_5_radio_6_config_13_SimSlotStatus;
            }
          }
          pub mod SlotPortMapping {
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
            use alloc::boxed::Box;
            #[derive(Debug, Clone)]
            pub struct r#SlotPortMapping {
              pub r#physicalSlotId: i32,
              pub r#portId: i32,
            }
            impl Default for r#SlotPortMapping {
              fn default() -> Self {
                Self {
                  r#physicalSlotId: 0,
                  r#portId: 0,
                }
              }
            }
            impl binder::Parcelable for r#SlotPortMapping {
              fn write_to_parcel(&self, parcel: &mut binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
                parcel.sized_write(|subparcel| {
                  subparcel.write(&self.r#physicalSlotId)?;
                  subparcel.write(&self.r#portId)?;
                  Ok(())
                })
              }
              fn read_from_parcel(&mut self, parcel: &binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
                parcel.sized_read(|subparcel| {
                  if subparcel.has_more_data() {
                    self.r#physicalSlotId = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#portId = subparcel.read()?;
                  }
                  Ok(())
                })
              }
            }
            binder::impl_serialize_for_parcelable!(r#SlotPortMapping);
            binder::impl_deserialize_for_parcelable!(r#SlotPortMapping);
            impl binder::binder_impl::ParcelableMetadata for r#SlotPortMapping {
              fn get_descriptor() -> &'static str { "android.hardware.radio.config.SlotPortMapping" }
              fn get_stability(&self) -> binder::binder_impl::Stability { binder::binder_impl::Stability::Vintf }
            }
            pub(crate) mod mangled {
             pub use super::r#SlotPortMapping as _7_android_8_hardware_5_radio_6_config_15_SlotPortMapping;
            }
          }
        }
      }
    }
  }
}
pub mod mangled {
  pub use android_hardware_radio::mangled::*;
  pub use super::aidl::android::hardware::radio::config::IRadioConfigIndication::mangled::*;
  pub use super::aidl::android::hardware::radio::config::IRadioConfigResponse::mangled::*;
  pub use super::aidl::android::hardware::radio::config::IRadioConfig::mangled::*;
  pub use super::aidl::android::hardware::radio::config::MultipleEnabledProfilesMode::mangled::*;
  pub use super::aidl::android::hardware::radio::config::PhoneCapability::mangled::*;
  pub use super::aidl::android::hardware::radio::config::SimPortInfo::mangled::*;
  pub use super::aidl::android::hardware::radio::config::SimSlotStatus::mangled::*;
  pub use super::aidl::android::hardware::radio::config::SlotPortMapping::mangled::*;
}
