/*
 * This file is auto-generated.  DO NOT MODIFY.
 * Using: /home/vlw/project/mainline/out/host/linux-x86/bin/aidl --lang=rust --structured --stability=vintf --version=3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.messaging/3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio/3 -o /tmp/aidl_v3_android_hardware_radio_messaging /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.messaging/3/android/hardware/radio/messaging/CdmaBroadcastSmsConfigInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.messaging/3/android/hardware/radio/messaging/CdmaSmsAck.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.messaging/3/android/hardware/radio/messaging/CdmaSmsAddress.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.messaging/3/android/hardware/radio/messaging/CdmaSmsMessage.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.messaging/3/android/hardware/radio/messaging/CdmaSmsSubaddress.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.messaging/3/android/hardware/radio/messaging/CdmaSmsWriteArgs.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.messaging/3/android/hardware/radio/messaging/GsmBroadcastSmsConfigInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.messaging/3/android/hardware/radio/messaging/GsmSmsMessage.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.messaging/3/android/hardware/radio/messaging/ImsSmsMessage.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.messaging/3/android/hardware/radio/messaging/IRadioMessaging.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.messaging/3/android/hardware/radio/messaging/IRadioMessagingIndication.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.messaging/3/android/hardware/radio/messaging/IRadioMessagingResponse.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.messaging/3/android/hardware/radio/messaging/SendSmsResult.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.messaging/3/android/hardware/radio/messaging/SmsAcknowledgeFailCause.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.messaging/3/android/hardware/radio/messaging/SmsWriteArgs.aidl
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
  IRadioMessagingIndication["android.hardware.radio.messaging.IRadioMessagingIndication"] {
    native: BnRadioMessagingIndication(on_transact),
    proxy: BpRadioMessagingIndication {
      cached_version: core::sync::atomic::AtomicI32 = core::sync::atomic::AtomicI32::new(-1)
    },
    async: IRadioMessagingIndicationAsync(try_into_local_async),
    stability: binder::binder_impl::Stability::Vintf,
  }
}
pub trait IRadioMessagingIndication: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.messaging.IRadioMessagingIndication" }
  fn r#cdmaNewSms<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_msg: &'l1 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_14_CdmaSmsMessage) -> binder::Result<()>;
  fn r#cdmaRuimSmsStorageFull<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()>;
  fn r#newBroadcastSms<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_data: &'l1 [u8]) -> binder::Result<()>;
  fn r#newSms<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_pdu: &'l1 [u8]) -> binder::Result<()>;
  fn r#newSmsOnSim<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_recordNumber: i32) -> binder::Result<()>;
  fn r#newSmsStatusReport<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_pdu: &'l1 [u8]) -> binder::Result<()>;
  fn r#simSmsStorageFull<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()>;
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> {
    Ok(VERSION)
  }
  fn try_as_async_server<'a>(&'a self) -> Option<&'a (dyn IRadioMessagingIndicationAsyncServer + Send + Sync)> {
    None
  }
}
pub trait IRadioMessagingIndicationAsync<P>: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.messaging.IRadioMessagingIndication" }
  fn r#cdmaNewSms<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_msg: &'a crate::mangled::_7_android_8_hardware_5_radio_9_messaging_14_CdmaSmsMessage) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#cdmaRuimSmsStorageFull<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#newBroadcastSms<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_data: &'a [u8]) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#newSms<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_pdu: &'a [u8]) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#newSmsOnSim<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_recordNumber: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#newSmsStatusReport<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_pdu: &'a [u8]) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#simSmsStorageFull<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::BoxFuture<'a, binder::Result<i32>> {
    Box::pin(async move { Ok(VERSION) })
  }
}
#[::async_trait::async_trait]
pub trait IRadioMessagingIndicationAsyncServer: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.messaging.IRadioMessagingIndication" }
  async fn r#cdmaNewSms<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_msg: &'l1 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_14_CdmaSmsMessage) -> binder::Result<()>;
  async fn r#cdmaRuimSmsStorageFull<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()>;
  async fn r#newBroadcastSms<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_data: &'l1 [u8]) -> binder::Result<()>;
  async fn r#newSms<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_pdu: &'l1 [u8]) -> binder::Result<()>;
  async fn r#newSmsOnSim<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_recordNumber: i32) -> binder::Result<()>;
  async fn r#newSmsStatusReport<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_pdu: &'l1 [u8]) -> binder::Result<()>;
  async fn r#simSmsStorageFull<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()>;
}
impl BnRadioMessagingIndication {
  /// Create a new async binder service.
  pub fn new_async_binder<T, R>(inner: T, rt: R, features: binder::BinderFeatures) -> binder::Strong<dyn IRadioMessagingIndication>
  where
    T: IRadioMessagingIndicationAsyncServer + binder::Interface + Send + Sync + 'static,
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
    impl<T, R> IRadioMessagingIndication for Wrapper<T, R>
    where
      T: IRadioMessagingIndicationAsyncServer + Send + Sync + 'static,
      R: binder::binder_impl::BinderAsyncRuntime + Send + Sync + 'static,
    {
      fn r#cdmaNewSms<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_msg: &'l1 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_14_CdmaSmsMessage) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#cdmaNewSms(_arg_type, _arg_msg))
      }
      fn r#cdmaRuimSmsStorageFull<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#cdmaRuimSmsStorageFull(_arg_type))
      }
      fn r#newBroadcastSms<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_data: &'l1 [u8]) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#newBroadcastSms(_arg_type, _arg_data))
      }
      fn r#newSms<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_pdu: &'l1 [u8]) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#newSms(_arg_type, _arg_pdu))
      }
      fn r#newSmsOnSim<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_recordNumber: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#newSmsOnSim(_arg_type, _arg_recordNumber))
      }
      fn r#newSmsStatusReport<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_pdu: &'l1 [u8]) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#newSmsStatusReport(_arg_type, _arg_pdu))
      }
      fn r#simSmsStorageFull<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#simSmsStorageFull(_arg_type))
      }
      fn try_as_async_server(&self) -> Option<&(dyn IRadioMessagingIndicationAsyncServer + Send + Sync)> {
        Some(&self._inner)
      }
    }
    let wrapped = Wrapper { _inner: inner, _rt: rt };
    Self::new_binder(wrapped, features)
  }
  pub fn try_into_local_async<P: binder::BinderAsyncPool + 'static>(_native: binder::binder_impl::Binder<Self>) -> Option<binder::Strong<dyn IRadioMessagingIndicationAsync<P>>> {
    struct Wrapper {
      _native: binder::binder_impl::Binder<BnRadioMessagingIndication>
    }
    impl binder::Interface for Wrapper {}
    impl<P: binder::BinderAsyncPool> IRadioMessagingIndicationAsync<P> for Wrapper {
      fn r#cdmaNewSms<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_msg: &'a crate::mangled::_7_android_8_hardware_5_radio_9_messaging_14_CdmaSmsMessage) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#cdmaNewSms(_arg_type, _arg_msg))
      }
      fn r#cdmaRuimSmsStorageFull<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#cdmaRuimSmsStorageFull(_arg_type))
      }
      fn r#newBroadcastSms<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_data: &'a [u8]) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#newBroadcastSms(_arg_type, _arg_data))
      }
      fn r#newSms<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_pdu: &'a [u8]) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#newSms(_arg_type, _arg_pdu))
      }
      fn r#newSmsOnSim<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_recordNumber: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#newSmsOnSim(_arg_type, _arg_recordNumber))
      }
      fn r#newSmsStatusReport<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_pdu: &'a [u8]) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#newSmsStatusReport(_arg_type, _arg_pdu))
      }
      fn r#simSmsStorageFull<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#simSmsStorageFull(_arg_type))
      }
    }
    if _native.try_as_async_server().is_some() {
      Some(binder::Strong::new(Box::new(Wrapper { _native }) as Box<dyn IRadioMessagingIndicationAsync<P>>))
    } else {
      None
    }
  }
}
pub mod transactions {
  pub const r#cdmaNewSms: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 0;
  pub const r#cdmaRuimSmsStorageFull: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 1;
  pub const r#newBroadcastSms: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 2;
  pub const r#newSms: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 3;
  pub const r#newSmsOnSim: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 4;
  pub const r#newSmsStatusReport: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 5;
  pub const r#simSmsStorageFull: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 6;
  pub const r#getInterfaceVersion: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 16777214;
}
pub const VERSION: i32 = 3;
impl BpRadioMessagingIndication {
  fn build_parcel_cdmaNewSms(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_msg: &crate::mangled::_7_android_8_hardware_5_radio_9_messaging_14_CdmaSmsMessage) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_type)?;
    aidl_data.write(_arg_msg)?;
    Ok(aidl_data)
  }
  fn read_response_cdmaNewSms(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_msg: &crate::mangled::_7_android_8_hardware_5_radio_9_messaging_14_CdmaSmsMessage, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_cdmaRuimSmsStorageFull(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_type)?;
    Ok(aidl_data)
  }
  fn read_response_cdmaRuimSmsStorageFull(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_newBroadcastSms(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_data: &[u8]) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_type)?;
    aidl_data.write(_arg_data)?;
    Ok(aidl_data)
  }
  fn read_response_newBroadcastSms(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_data: &[u8], _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_newSms(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_pdu: &[u8]) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_type)?;
    aidl_data.write(_arg_pdu)?;
    Ok(aidl_data)
  }
  fn read_response_newSms(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_pdu: &[u8], _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_newSmsOnSim(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_recordNumber: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_type)?;
    aidl_data.write(&_arg_recordNumber)?;
    Ok(aidl_data)
  }
  fn read_response_newSmsOnSim(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_recordNumber: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_newSmsStatusReport(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_pdu: &[u8]) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_type)?;
    aidl_data.write(_arg_pdu)?;
    Ok(aidl_data)
  }
  fn read_response_newSmsStatusReport(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_pdu: &[u8], _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_simSmsStorageFull(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_type)?;
    Ok(aidl_data)
  }
  fn read_response_simSmsStorageFull(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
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
impl IRadioMessagingIndication for BpRadioMessagingIndication {
  fn r#cdmaNewSms<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_msg: &'l1 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_14_CdmaSmsMessage) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_cdmaNewSms(_arg_type, _arg_msg)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#cdmaNewSms, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_cdmaNewSms(_arg_type, _arg_msg, _aidl_reply)
  }
  fn r#cdmaRuimSmsStorageFull<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_cdmaRuimSmsStorageFull(_arg_type)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#cdmaRuimSmsStorageFull, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_cdmaRuimSmsStorageFull(_arg_type, _aidl_reply)
  }
  fn r#newBroadcastSms<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_data: &'l1 [u8]) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_newBroadcastSms(_arg_type, _arg_data)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#newBroadcastSms, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_newBroadcastSms(_arg_type, _arg_data, _aidl_reply)
  }
  fn r#newSms<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_pdu: &'l1 [u8]) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_newSms(_arg_type, _arg_pdu)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#newSms, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_newSms(_arg_type, _arg_pdu, _aidl_reply)
  }
  fn r#newSmsOnSim<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_recordNumber: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_newSmsOnSim(_arg_type, _arg_recordNumber)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#newSmsOnSim, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_newSmsOnSim(_arg_type, _arg_recordNumber, _aidl_reply)
  }
  fn r#newSmsStatusReport<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_pdu: &'l1 [u8]) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_newSmsStatusReport(_arg_type, _arg_pdu)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#newSmsStatusReport, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_newSmsStatusReport(_arg_type, _arg_pdu, _aidl_reply)
  }
  fn r#simSmsStorageFull<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_simSmsStorageFull(_arg_type)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#simSmsStorageFull, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_simSmsStorageFull(_arg_type, _aidl_reply)
  }
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> {
    let _aidl_version = self.cached_version.load(core::sync::atomic::Ordering::Relaxed);
    if _aidl_version != -1 { return Ok(_aidl_version); }
    let _aidl_data = self.build_parcel_getInterfaceVersion()?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getInterfaceVersion, _aidl_data, FLAG_PRIVATE_LOCAL);
    self.read_response_getInterfaceVersion(_aidl_reply)
  }
}
impl<P: binder::BinderAsyncPool> IRadioMessagingIndicationAsync<P> for BpRadioMessagingIndication {
  fn r#cdmaNewSms<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_msg: &'a crate::mangled::_7_android_8_hardware_5_radio_9_messaging_14_CdmaSmsMessage) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_cdmaNewSms(_arg_type, _arg_msg) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#cdmaNewSms, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_cdmaNewSms(_arg_type, _arg_msg, _aidl_reply)
      }
    )
  }
  fn r#cdmaRuimSmsStorageFull<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_cdmaRuimSmsStorageFull(_arg_type) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#cdmaRuimSmsStorageFull, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_cdmaRuimSmsStorageFull(_arg_type, _aidl_reply)
      }
    )
  }
  fn r#newBroadcastSms<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_data: &'a [u8]) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_newBroadcastSms(_arg_type, _arg_data) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#newBroadcastSms, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_newBroadcastSms(_arg_type, _arg_data, _aidl_reply)
      }
    )
  }
  fn r#newSms<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_pdu: &'a [u8]) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_newSms(_arg_type, _arg_pdu) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#newSms, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_newSms(_arg_type, _arg_pdu, _aidl_reply)
      }
    )
  }
  fn r#newSmsOnSim<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_recordNumber: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_newSmsOnSim(_arg_type, _arg_recordNumber) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#newSmsOnSim, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_newSmsOnSim(_arg_type, _arg_recordNumber, _aidl_reply)
      }
    )
  }
  fn r#newSmsStatusReport<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_pdu: &'a [u8]) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_newSmsStatusReport(_arg_type, _arg_pdu) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#newSmsStatusReport, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_newSmsStatusReport(_arg_type, _arg_pdu, _aidl_reply)
      }
    )
  }
  fn r#simSmsStorageFull<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_simSmsStorageFull(_arg_type) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#simSmsStorageFull, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_simSmsStorageFull(_arg_type, _aidl_reply)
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
impl IRadioMessagingIndication for binder::binder_impl::Binder<BnRadioMessagingIndication> {
  fn r#cdmaNewSms<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_msg: &'l1 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_14_CdmaSmsMessage) -> binder::Result<()> { self.0.r#cdmaNewSms(_arg_type, _arg_msg) }
  fn r#cdmaRuimSmsStorageFull<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()> { self.0.r#cdmaRuimSmsStorageFull(_arg_type) }
  fn r#newBroadcastSms<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_data: &'l1 [u8]) -> binder::Result<()> { self.0.r#newBroadcastSms(_arg_type, _arg_data) }
  fn r#newSms<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_pdu: &'l1 [u8]) -> binder::Result<()> { self.0.r#newSms(_arg_type, _arg_pdu) }
  fn r#newSmsOnSim<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_recordNumber: i32) -> binder::Result<()> { self.0.r#newSmsOnSim(_arg_type, _arg_recordNumber) }
  fn r#newSmsStatusReport<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_pdu: &'l1 [u8]) -> binder::Result<()> { self.0.r#newSmsStatusReport(_arg_type, _arg_pdu) }
  fn r#simSmsStorageFull<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()> { self.0.r#simSmsStorageFull(_arg_type) }
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> { self.0.r#getInterfaceVersion() }
}
fn on_transact(_aidl_service: &dyn IRadioMessagingIndication, _aidl_code: binder::binder_impl::TransactionCode, _aidl_data: &binder::binder_impl::BorrowedParcel<'_>, _aidl_reply: &mut binder::binder_impl::BorrowedParcel<'_>) -> core::result::Result<(), binder::StatusCode> {
  match _aidl_code {
    transactions::r#cdmaNewSms => {
      let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
      let _arg_msg: crate::mangled::_7_android_8_hardware_5_radio_9_messaging_14_CdmaSmsMessage = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#cdmaNewSms(_arg_type, &_arg_msg);
      Ok(())
    }
    transactions::r#cdmaRuimSmsStorageFull => {
      let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#cdmaRuimSmsStorageFull(_arg_type);
      Ok(())
    }
    transactions::r#newBroadcastSms => {
      let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
      let _arg_data: alloc::vec::Vec<u8> = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#newBroadcastSms(_arg_type, &_arg_data);
      Ok(())
    }
    transactions::r#newSms => {
      let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
      let _arg_pdu: alloc::vec::Vec<u8> = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#newSms(_arg_type, &_arg_pdu);
      Ok(())
    }
    transactions::r#newSmsOnSim => {
      let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
      let _arg_recordNumber: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#newSmsOnSim(_arg_type, _arg_recordNumber);
      Ok(())
    }
    transactions::r#newSmsStatusReport => {
      let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
      let _arg_pdu: alloc::vec::Vec<u8> = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#newSmsStatusReport(_arg_type, &_arg_pdu);
      Ok(())
    }
    transactions::r#simSmsStorageFull => {
      let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#simSmsStorageFull(_arg_type);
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
 pub use super::r#IRadioMessagingIndication as _7_android_8_hardware_5_radio_9_messaging_25_IRadioMessagingIndication;
}
