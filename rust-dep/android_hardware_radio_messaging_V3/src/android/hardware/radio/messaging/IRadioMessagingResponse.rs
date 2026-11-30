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
  IRadioMessagingResponse["android.hardware.radio.messaging.IRadioMessagingResponse"] {
    native: BnRadioMessagingResponse(on_transact),
    proxy: BpRadioMessagingResponse {
      cached_version: core::sync::atomic::AtomicI32 = core::sync::atomic::AtomicI32::new(-1)
    },
    async: IRadioMessagingResponseAsync(try_into_local_async),
    stability: binder::binder_impl::Stability::Vintf,
  }
}
pub trait IRadioMessagingResponse: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.messaging.IRadioMessagingResponse" }
  fn r#acknowledgeIncomingGsmSmsWithPduResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#acknowledgeLastIncomingCdmaSmsResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#acknowledgeLastIncomingGsmSmsResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#acknowledgeRequest<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#deleteSmsOnRuimResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#deleteSmsOnSimResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#getCdmaBroadcastConfigResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_configs: &'l2 [crate::mangled::_7_android_8_hardware_5_radio_9_messaging_26_CdmaBroadcastSmsConfigInfo]) -> binder::Result<()>;
  fn r#getGsmBroadcastConfigResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_configs: &'l2 [crate::mangled::_7_android_8_hardware_5_radio_9_messaging_25_GsmBroadcastSmsConfigInfo]) -> binder::Result<()>;
  fn r#getSmscAddressResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_smsc: &'l2 str) -> binder::Result<()>;
  fn r#reportSmsMemoryStatusResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#sendCdmaSmsExpectMoreResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_sms: &'l2 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_SendSmsResult) -> binder::Result<()>;
  fn r#sendCdmaSmsResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_sms: &'l2 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_SendSmsResult) -> binder::Result<()>;
  fn r#sendImsSmsResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_sms: &'l2 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_SendSmsResult) -> binder::Result<()>;
  fn r#sendSmsExpectMoreResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_sms: &'l2 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_SendSmsResult) -> binder::Result<()>;
  fn r#sendSmsResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_sms: &'l2 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_SendSmsResult) -> binder::Result<()>;
  fn r#setCdmaBroadcastActivationResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#setCdmaBroadcastConfigResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#setGsmBroadcastActivationResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#setGsmBroadcastConfigResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#setSmscAddressResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  fn r#writeSmsToRuimResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_index: i32) -> binder::Result<()>;
  fn r#writeSmsToSimResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_index: i32) -> binder::Result<()>;
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> {
    Ok(VERSION)
  }
  fn try_as_async_server<'a>(&'a self) -> Option<&'a (dyn IRadioMessagingResponseAsyncServer + Send + Sync)> {
    None
  }
}
pub trait IRadioMessagingResponseAsync<P>: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.messaging.IRadioMessagingResponse" }
  fn r#acknowledgeIncomingGsmSmsWithPduResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#acknowledgeLastIncomingCdmaSmsResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#acknowledgeLastIncomingGsmSmsResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#acknowledgeRequest<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#deleteSmsOnRuimResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#deleteSmsOnSimResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getCdmaBroadcastConfigResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_configs: &'a [crate::mangled::_7_android_8_hardware_5_radio_9_messaging_26_CdmaBroadcastSmsConfigInfo]) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getGsmBroadcastConfigResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_configs: &'a [crate::mangled::_7_android_8_hardware_5_radio_9_messaging_25_GsmBroadcastSmsConfigInfo]) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getSmscAddressResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_smsc: &'a str) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#reportSmsMemoryStatusResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#sendCdmaSmsExpectMoreResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_sms: &'a crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_SendSmsResult) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#sendCdmaSmsResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_sms: &'a crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_SendSmsResult) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#sendImsSmsResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_sms: &'a crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_SendSmsResult) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#sendSmsExpectMoreResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_sms: &'a crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_SendSmsResult) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#sendSmsResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_sms: &'a crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_SendSmsResult) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setCdmaBroadcastActivationResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setCdmaBroadcastConfigResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setGsmBroadcastActivationResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setGsmBroadcastConfigResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setSmscAddressResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#writeSmsToRuimResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_index: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#writeSmsToSimResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_index: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::BoxFuture<'a, binder::Result<i32>> {
    Box::pin(async move { Ok(VERSION) })
  }
}
#[::async_trait::async_trait]
pub trait IRadioMessagingResponseAsyncServer: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.messaging.IRadioMessagingResponse" }
  async fn r#acknowledgeIncomingGsmSmsWithPduResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#acknowledgeLastIncomingCdmaSmsResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#acknowledgeLastIncomingGsmSmsResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#acknowledgeRequest<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#deleteSmsOnRuimResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#deleteSmsOnSimResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#getCdmaBroadcastConfigResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_configs: &'l2 [crate::mangled::_7_android_8_hardware_5_radio_9_messaging_26_CdmaBroadcastSmsConfigInfo]) -> binder::Result<()>;
  async fn r#getGsmBroadcastConfigResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_configs: &'l2 [crate::mangled::_7_android_8_hardware_5_radio_9_messaging_25_GsmBroadcastSmsConfigInfo]) -> binder::Result<()>;
  async fn r#getSmscAddressResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_smsc: &'l2 str) -> binder::Result<()>;
  async fn r#reportSmsMemoryStatusResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#sendCdmaSmsExpectMoreResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_sms: &'l2 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_SendSmsResult) -> binder::Result<()>;
  async fn r#sendCdmaSmsResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_sms: &'l2 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_SendSmsResult) -> binder::Result<()>;
  async fn r#sendImsSmsResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_sms: &'l2 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_SendSmsResult) -> binder::Result<()>;
  async fn r#sendSmsExpectMoreResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_sms: &'l2 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_SendSmsResult) -> binder::Result<()>;
  async fn r#sendSmsResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_sms: &'l2 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_SendSmsResult) -> binder::Result<()>;
  async fn r#setCdmaBroadcastActivationResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#setCdmaBroadcastConfigResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#setGsmBroadcastActivationResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#setGsmBroadcastConfigResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#setSmscAddressResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
  async fn r#writeSmsToRuimResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_index: i32) -> binder::Result<()>;
  async fn r#writeSmsToSimResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_index: i32) -> binder::Result<()>;
}
impl BnRadioMessagingResponse {
  /// Create a new async binder service.
  pub fn new_async_binder<T, R>(inner: T, rt: R, features: binder::BinderFeatures) -> binder::Strong<dyn IRadioMessagingResponse>
  where
    T: IRadioMessagingResponseAsyncServer + binder::Interface + Send + Sync + 'static,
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
    impl<T, R> IRadioMessagingResponse for Wrapper<T, R>
    where
      T: IRadioMessagingResponseAsyncServer + Send + Sync + 'static,
      R: binder::binder_impl::BinderAsyncRuntime + Send + Sync + 'static,
    {
      fn r#acknowledgeIncomingGsmSmsWithPduResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#acknowledgeIncomingGsmSmsWithPduResponse(_arg_info))
      }
      fn r#acknowledgeLastIncomingCdmaSmsResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#acknowledgeLastIncomingCdmaSmsResponse(_arg_info))
      }
      fn r#acknowledgeLastIncomingGsmSmsResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#acknowledgeLastIncomingGsmSmsResponse(_arg_info))
      }
      fn r#acknowledgeRequest<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#acknowledgeRequest(_arg_serial))
      }
      fn r#deleteSmsOnRuimResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#deleteSmsOnRuimResponse(_arg_info))
      }
      fn r#deleteSmsOnSimResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#deleteSmsOnSimResponse(_arg_info))
      }
      fn r#getCdmaBroadcastConfigResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_configs: &'l2 [crate::mangled::_7_android_8_hardware_5_radio_9_messaging_26_CdmaBroadcastSmsConfigInfo]) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getCdmaBroadcastConfigResponse(_arg_info, _arg_configs))
      }
      fn r#getGsmBroadcastConfigResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_configs: &'l2 [crate::mangled::_7_android_8_hardware_5_radio_9_messaging_25_GsmBroadcastSmsConfigInfo]) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getGsmBroadcastConfigResponse(_arg_info, _arg_configs))
      }
      fn r#getSmscAddressResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_smsc: &'l2 str) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getSmscAddressResponse(_arg_info, _arg_smsc))
      }
      fn r#reportSmsMemoryStatusResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#reportSmsMemoryStatusResponse(_arg_info))
      }
      fn r#sendCdmaSmsExpectMoreResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_sms: &'l2 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_SendSmsResult) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#sendCdmaSmsExpectMoreResponse(_arg_info, _arg_sms))
      }
      fn r#sendCdmaSmsResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_sms: &'l2 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_SendSmsResult) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#sendCdmaSmsResponse(_arg_info, _arg_sms))
      }
      fn r#sendImsSmsResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_sms: &'l2 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_SendSmsResult) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#sendImsSmsResponse(_arg_info, _arg_sms))
      }
      fn r#sendSmsExpectMoreResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_sms: &'l2 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_SendSmsResult) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#sendSmsExpectMoreResponse(_arg_info, _arg_sms))
      }
      fn r#sendSmsResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_sms: &'l2 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_SendSmsResult) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#sendSmsResponse(_arg_info, _arg_sms))
      }
      fn r#setCdmaBroadcastActivationResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setCdmaBroadcastActivationResponse(_arg_info))
      }
      fn r#setCdmaBroadcastConfigResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setCdmaBroadcastConfigResponse(_arg_info))
      }
      fn r#setGsmBroadcastActivationResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setGsmBroadcastActivationResponse(_arg_info))
      }
      fn r#setGsmBroadcastConfigResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setGsmBroadcastConfigResponse(_arg_info))
      }
      fn r#setSmscAddressResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setSmscAddressResponse(_arg_info))
      }
      fn r#writeSmsToRuimResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_index: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#writeSmsToRuimResponse(_arg_info, _arg_index))
      }
      fn r#writeSmsToSimResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_index: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#writeSmsToSimResponse(_arg_info, _arg_index))
      }
      fn try_as_async_server(&self) -> Option<&(dyn IRadioMessagingResponseAsyncServer + Send + Sync)> {
        Some(&self._inner)
      }
    }
    let wrapped = Wrapper { _inner: inner, _rt: rt };
    Self::new_binder(wrapped, features)
  }
  pub fn try_into_local_async<P: binder::BinderAsyncPool + 'static>(_native: binder::binder_impl::Binder<Self>) -> Option<binder::Strong<dyn IRadioMessagingResponseAsync<P>>> {
    struct Wrapper {
      _native: binder::binder_impl::Binder<BnRadioMessagingResponse>
    }
    impl binder::Interface for Wrapper {}
    impl<P: binder::BinderAsyncPool> IRadioMessagingResponseAsync<P> for Wrapper {
      fn r#acknowledgeIncomingGsmSmsWithPduResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#acknowledgeIncomingGsmSmsWithPduResponse(_arg_info))
      }
      fn r#acknowledgeLastIncomingCdmaSmsResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#acknowledgeLastIncomingCdmaSmsResponse(_arg_info))
      }
      fn r#acknowledgeLastIncomingGsmSmsResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#acknowledgeLastIncomingGsmSmsResponse(_arg_info))
      }
      fn r#acknowledgeRequest<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#acknowledgeRequest(_arg_serial))
      }
      fn r#deleteSmsOnRuimResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#deleteSmsOnRuimResponse(_arg_info))
      }
      fn r#deleteSmsOnSimResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#deleteSmsOnSimResponse(_arg_info))
      }
      fn r#getCdmaBroadcastConfigResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_configs: &'a [crate::mangled::_7_android_8_hardware_5_radio_9_messaging_26_CdmaBroadcastSmsConfigInfo]) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getCdmaBroadcastConfigResponse(_arg_info, _arg_configs))
      }
      fn r#getGsmBroadcastConfigResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_configs: &'a [crate::mangled::_7_android_8_hardware_5_radio_9_messaging_25_GsmBroadcastSmsConfigInfo]) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getGsmBroadcastConfigResponse(_arg_info, _arg_configs))
      }
      fn r#getSmscAddressResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_smsc: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getSmscAddressResponse(_arg_info, _arg_smsc))
      }
      fn r#reportSmsMemoryStatusResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#reportSmsMemoryStatusResponse(_arg_info))
      }
      fn r#sendCdmaSmsExpectMoreResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_sms: &'a crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_SendSmsResult) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#sendCdmaSmsExpectMoreResponse(_arg_info, _arg_sms))
      }
      fn r#sendCdmaSmsResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_sms: &'a crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_SendSmsResult) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#sendCdmaSmsResponse(_arg_info, _arg_sms))
      }
      fn r#sendImsSmsResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_sms: &'a crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_SendSmsResult) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#sendImsSmsResponse(_arg_info, _arg_sms))
      }
      fn r#sendSmsExpectMoreResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_sms: &'a crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_SendSmsResult) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#sendSmsExpectMoreResponse(_arg_info, _arg_sms))
      }
      fn r#sendSmsResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_sms: &'a crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_SendSmsResult) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#sendSmsResponse(_arg_info, _arg_sms))
      }
      fn r#setCdmaBroadcastActivationResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setCdmaBroadcastActivationResponse(_arg_info))
      }
      fn r#setCdmaBroadcastConfigResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setCdmaBroadcastConfigResponse(_arg_info))
      }
      fn r#setGsmBroadcastActivationResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setGsmBroadcastActivationResponse(_arg_info))
      }
      fn r#setGsmBroadcastConfigResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setGsmBroadcastConfigResponse(_arg_info))
      }
      fn r#setSmscAddressResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setSmscAddressResponse(_arg_info))
      }
      fn r#writeSmsToRuimResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_index: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#writeSmsToRuimResponse(_arg_info, _arg_index))
      }
      fn r#writeSmsToSimResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_index: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#writeSmsToSimResponse(_arg_info, _arg_index))
      }
    }
    if _native.try_as_async_server().is_some() {
      Some(binder::Strong::new(Box::new(Wrapper { _native }) as Box<dyn IRadioMessagingResponseAsync<P>>))
    } else {
      None
    }
  }
}
pub mod transactions {
  pub const r#acknowledgeIncomingGsmSmsWithPduResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 0;
  pub const r#acknowledgeLastIncomingCdmaSmsResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 1;
  pub const r#acknowledgeLastIncomingGsmSmsResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 2;
  pub const r#acknowledgeRequest: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 3;
  pub const r#deleteSmsOnRuimResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 4;
  pub const r#deleteSmsOnSimResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 5;
  pub const r#getCdmaBroadcastConfigResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 6;
  pub const r#getGsmBroadcastConfigResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 7;
  pub const r#getSmscAddressResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 8;
  pub const r#reportSmsMemoryStatusResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 9;
  pub const r#sendCdmaSmsExpectMoreResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 10;
  pub const r#sendCdmaSmsResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 11;
  pub const r#sendImsSmsResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 12;
  pub const r#sendSmsExpectMoreResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 13;
  pub const r#sendSmsResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 14;
  pub const r#setCdmaBroadcastActivationResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 15;
  pub const r#setCdmaBroadcastConfigResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 16;
  pub const r#setGsmBroadcastActivationResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 17;
  pub const r#setGsmBroadcastConfigResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 18;
  pub const r#setSmscAddressResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 19;
  pub const r#writeSmsToRuimResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 20;
  pub const r#writeSmsToSimResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 21;
  pub const r#getInterfaceVersion: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 16777214;
}
pub const VERSION: i32 = 3;
impl BpRadioMessagingResponse {
  fn build_parcel_acknowledgeIncomingGsmSmsWithPduResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_acknowledgeIncomingGsmSmsWithPduResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_acknowledgeLastIncomingCdmaSmsResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_acknowledgeLastIncomingCdmaSmsResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_acknowledgeLastIncomingGsmSmsResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_acknowledgeLastIncomingGsmSmsResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_acknowledgeRequest(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_acknowledgeRequest(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_deleteSmsOnRuimResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_deleteSmsOnRuimResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_deleteSmsOnSimResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_deleteSmsOnSimResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getCdmaBroadcastConfigResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_configs: &[crate::mangled::_7_android_8_hardware_5_radio_9_messaging_26_CdmaBroadcastSmsConfigInfo]) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(_arg_configs)?;
    Ok(aidl_data)
  }
  fn read_response_getCdmaBroadcastConfigResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_configs: &[crate::mangled::_7_android_8_hardware_5_radio_9_messaging_26_CdmaBroadcastSmsConfigInfo], _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getGsmBroadcastConfigResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_configs: &[crate::mangled::_7_android_8_hardware_5_radio_9_messaging_25_GsmBroadcastSmsConfigInfo]) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(_arg_configs)?;
    Ok(aidl_data)
  }
  fn read_response_getGsmBroadcastConfigResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_configs: &[crate::mangled::_7_android_8_hardware_5_radio_9_messaging_25_GsmBroadcastSmsConfigInfo], _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getSmscAddressResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_smsc: &str) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(_arg_smsc)?;
    Ok(aidl_data)
  }
  fn read_response_getSmscAddressResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_smsc: &str, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_reportSmsMemoryStatusResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_reportSmsMemoryStatusResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_sendCdmaSmsExpectMoreResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_sms: &crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_SendSmsResult) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(_arg_sms)?;
    Ok(aidl_data)
  }
  fn read_response_sendCdmaSmsExpectMoreResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_sms: &crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_SendSmsResult, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_sendCdmaSmsResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_sms: &crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_SendSmsResult) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(_arg_sms)?;
    Ok(aidl_data)
  }
  fn read_response_sendCdmaSmsResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_sms: &crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_SendSmsResult, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_sendImsSmsResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_sms: &crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_SendSmsResult) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(_arg_sms)?;
    Ok(aidl_data)
  }
  fn read_response_sendImsSmsResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_sms: &crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_SendSmsResult, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_sendSmsExpectMoreResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_sms: &crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_SendSmsResult) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(_arg_sms)?;
    Ok(aidl_data)
  }
  fn read_response_sendSmsExpectMoreResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_sms: &crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_SendSmsResult, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_sendSmsResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_sms: &crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_SendSmsResult) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(_arg_sms)?;
    Ok(aidl_data)
  }
  fn read_response_sendSmsResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_sms: &crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_SendSmsResult, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setCdmaBroadcastActivationResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_setCdmaBroadcastActivationResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setCdmaBroadcastConfigResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_setCdmaBroadcastConfigResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setGsmBroadcastActivationResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_setGsmBroadcastActivationResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setGsmBroadcastConfigResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_setGsmBroadcastConfigResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setSmscAddressResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    Ok(aidl_data)
  }
  fn read_response_setSmscAddressResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_writeSmsToRuimResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_index: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(&_arg_index)?;
    Ok(aidl_data)
  }
  fn read_response_writeSmsToRuimResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_index: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_writeSmsToSimResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_index: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_info)?;
    aidl_data.write(&_arg_index)?;
    Ok(aidl_data)
  }
  fn read_response_writeSmsToSimResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_index: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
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
impl IRadioMessagingResponse for BpRadioMessagingResponse {
  fn r#acknowledgeIncomingGsmSmsWithPduResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_acknowledgeIncomingGsmSmsWithPduResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#acknowledgeIncomingGsmSmsWithPduResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_acknowledgeIncomingGsmSmsWithPduResponse(_arg_info, _aidl_reply)
  }
  fn r#acknowledgeLastIncomingCdmaSmsResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_acknowledgeLastIncomingCdmaSmsResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#acknowledgeLastIncomingCdmaSmsResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_acknowledgeLastIncomingCdmaSmsResponse(_arg_info, _aidl_reply)
  }
  fn r#acknowledgeLastIncomingGsmSmsResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_acknowledgeLastIncomingGsmSmsResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#acknowledgeLastIncomingGsmSmsResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_acknowledgeLastIncomingGsmSmsResponse(_arg_info, _aidl_reply)
  }
  fn r#acknowledgeRequest<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_acknowledgeRequest(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#acknowledgeRequest, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_acknowledgeRequest(_arg_serial, _aidl_reply)
  }
  fn r#deleteSmsOnRuimResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_deleteSmsOnRuimResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#deleteSmsOnRuimResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_deleteSmsOnRuimResponse(_arg_info, _aidl_reply)
  }
  fn r#deleteSmsOnSimResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_deleteSmsOnSimResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#deleteSmsOnSimResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_deleteSmsOnSimResponse(_arg_info, _aidl_reply)
  }
  fn r#getCdmaBroadcastConfigResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_configs: &'l2 [crate::mangled::_7_android_8_hardware_5_radio_9_messaging_26_CdmaBroadcastSmsConfigInfo]) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getCdmaBroadcastConfigResponse(_arg_info, _arg_configs)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getCdmaBroadcastConfigResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getCdmaBroadcastConfigResponse(_arg_info, _arg_configs, _aidl_reply)
  }
  fn r#getGsmBroadcastConfigResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_configs: &'l2 [crate::mangled::_7_android_8_hardware_5_radio_9_messaging_25_GsmBroadcastSmsConfigInfo]) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getGsmBroadcastConfigResponse(_arg_info, _arg_configs)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getGsmBroadcastConfigResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getGsmBroadcastConfigResponse(_arg_info, _arg_configs, _aidl_reply)
  }
  fn r#getSmscAddressResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_smsc: &'l2 str) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getSmscAddressResponse(_arg_info, _arg_smsc)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getSmscAddressResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getSmscAddressResponse(_arg_info, _arg_smsc, _aidl_reply)
  }
  fn r#reportSmsMemoryStatusResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_reportSmsMemoryStatusResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#reportSmsMemoryStatusResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_reportSmsMemoryStatusResponse(_arg_info, _aidl_reply)
  }
  fn r#sendCdmaSmsExpectMoreResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_sms: &'l2 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_SendSmsResult) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_sendCdmaSmsExpectMoreResponse(_arg_info, _arg_sms)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#sendCdmaSmsExpectMoreResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_sendCdmaSmsExpectMoreResponse(_arg_info, _arg_sms, _aidl_reply)
  }
  fn r#sendCdmaSmsResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_sms: &'l2 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_SendSmsResult) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_sendCdmaSmsResponse(_arg_info, _arg_sms)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#sendCdmaSmsResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_sendCdmaSmsResponse(_arg_info, _arg_sms, _aidl_reply)
  }
  fn r#sendImsSmsResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_sms: &'l2 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_SendSmsResult) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_sendImsSmsResponse(_arg_info, _arg_sms)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#sendImsSmsResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_sendImsSmsResponse(_arg_info, _arg_sms, _aidl_reply)
  }
  fn r#sendSmsExpectMoreResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_sms: &'l2 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_SendSmsResult) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_sendSmsExpectMoreResponse(_arg_info, _arg_sms)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#sendSmsExpectMoreResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_sendSmsExpectMoreResponse(_arg_info, _arg_sms, _aidl_reply)
  }
  fn r#sendSmsResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_sms: &'l2 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_SendSmsResult) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_sendSmsResponse(_arg_info, _arg_sms)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#sendSmsResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_sendSmsResponse(_arg_info, _arg_sms, _aidl_reply)
  }
  fn r#setCdmaBroadcastActivationResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setCdmaBroadcastActivationResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setCdmaBroadcastActivationResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setCdmaBroadcastActivationResponse(_arg_info, _aidl_reply)
  }
  fn r#setCdmaBroadcastConfigResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setCdmaBroadcastConfigResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setCdmaBroadcastConfigResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setCdmaBroadcastConfigResponse(_arg_info, _aidl_reply)
  }
  fn r#setGsmBroadcastActivationResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setGsmBroadcastActivationResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setGsmBroadcastActivationResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setGsmBroadcastActivationResponse(_arg_info, _aidl_reply)
  }
  fn r#setGsmBroadcastConfigResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setGsmBroadcastConfigResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setGsmBroadcastConfigResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setGsmBroadcastConfigResponse(_arg_info, _aidl_reply)
  }
  fn r#setSmscAddressResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setSmscAddressResponse(_arg_info)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setSmscAddressResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setSmscAddressResponse(_arg_info, _aidl_reply)
  }
  fn r#writeSmsToRuimResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_index: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_writeSmsToRuimResponse(_arg_info, _arg_index)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#writeSmsToRuimResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_writeSmsToRuimResponse(_arg_info, _arg_index, _aidl_reply)
  }
  fn r#writeSmsToSimResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_index: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_writeSmsToSimResponse(_arg_info, _arg_index)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#writeSmsToSimResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_writeSmsToSimResponse(_arg_info, _arg_index, _aidl_reply)
  }
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> {
    let _aidl_version = self.cached_version.load(core::sync::atomic::Ordering::Relaxed);
    if _aidl_version != -1 { return Ok(_aidl_version); }
    let _aidl_data = self.build_parcel_getInterfaceVersion()?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getInterfaceVersion, _aidl_data, FLAG_PRIVATE_LOCAL);
    self.read_response_getInterfaceVersion(_aidl_reply)
  }
}
impl<P: binder::BinderAsyncPool> IRadioMessagingResponseAsync<P> for BpRadioMessagingResponse {
  fn r#acknowledgeIncomingGsmSmsWithPduResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_acknowledgeIncomingGsmSmsWithPduResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#acknowledgeIncomingGsmSmsWithPduResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_acknowledgeIncomingGsmSmsWithPduResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#acknowledgeLastIncomingCdmaSmsResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_acknowledgeLastIncomingCdmaSmsResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#acknowledgeLastIncomingCdmaSmsResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_acknowledgeLastIncomingCdmaSmsResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#acknowledgeLastIncomingGsmSmsResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_acknowledgeLastIncomingGsmSmsResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#acknowledgeLastIncomingGsmSmsResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_acknowledgeLastIncomingGsmSmsResponse(_arg_info, _aidl_reply)
      }
    )
  }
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
  fn r#deleteSmsOnRuimResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_deleteSmsOnRuimResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#deleteSmsOnRuimResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_deleteSmsOnRuimResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#deleteSmsOnSimResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_deleteSmsOnSimResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#deleteSmsOnSimResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_deleteSmsOnSimResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#getCdmaBroadcastConfigResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_configs: &'a [crate::mangled::_7_android_8_hardware_5_radio_9_messaging_26_CdmaBroadcastSmsConfigInfo]) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getCdmaBroadcastConfigResponse(_arg_info, _arg_configs) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getCdmaBroadcastConfigResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getCdmaBroadcastConfigResponse(_arg_info, _arg_configs, _aidl_reply)
      }
    )
  }
  fn r#getGsmBroadcastConfigResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_configs: &'a [crate::mangled::_7_android_8_hardware_5_radio_9_messaging_25_GsmBroadcastSmsConfigInfo]) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getGsmBroadcastConfigResponse(_arg_info, _arg_configs) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getGsmBroadcastConfigResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getGsmBroadcastConfigResponse(_arg_info, _arg_configs, _aidl_reply)
      }
    )
  }
  fn r#getSmscAddressResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_smsc: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getSmscAddressResponse(_arg_info, _arg_smsc) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getSmscAddressResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getSmscAddressResponse(_arg_info, _arg_smsc, _aidl_reply)
      }
    )
  }
  fn r#reportSmsMemoryStatusResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_reportSmsMemoryStatusResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#reportSmsMemoryStatusResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_reportSmsMemoryStatusResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#sendCdmaSmsExpectMoreResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_sms: &'a crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_SendSmsResult) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_sendCdmaSmsExpectMoreResponse(_arg_info, _arg_sms) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#sendCdmaSmsExpectMoreResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_sendCdmaSmsExpectMoreResponse(_arg_info, _arg_sms, _aidl_reply)
      }
    )
  }
  fn r#sendCdmaSmsResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_sms: &'a crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_SendSmsResult) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_sendCdmaSmsResponse(_arg_info, _arg_sms) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#sendCdmaSmsResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_sendCdmaSmsResponse(_arg_info, _arg_sms, _aidl_reply)
      }
    )
  }
  fn r#sendImsSmsResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_sms: &'a crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_SendSmsResult) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_sendImsSmsResponse(_arg_info, _arg_sms) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#sendImsSmsResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_sendImsSmsResponse(_arg_info, _arg_sms, _aidl_reply)
      }
    )
  }
  fn r#sendSmsExpectMoreResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_sms: &'a crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_SendSmsResult) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_sendSmsExpectMoreResponse(_arg_info, _arg_sms) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#sendSmsExpectMoreResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_sendSmsExpectMoreResponse(_arg_info, _arg_sms, _aidl_reply)
      }
    )
  }
  fn r#sendSmsResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_sms: &'a crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_SendSmsResult) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_sendSmsResponse(_arg_info, _arg_sms) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#sendSmsResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_sendSmsResponse(_arg_info, _arg_sms, _aidl_reply)
      }
    )
  }
  fn r#setCdmaBroadcastActivationResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setCdmaBroadcastActivationResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setCdmaBroadcastActivationResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setCdmaBroadcastActivationResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#setCdmaBroadcastConfigResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setCdmaBroadcastConfigResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setCdmaBroadcastConfigResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setCdmaBroadcastConfigResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#setGsmBroadcastActivationResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setGsmBroadcastActivationResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setGsmBroadcastActivationResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setGsmBroadcastActivationResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#setGsmBroadcastConfigResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setGsmBroadcastConfigResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setGsmBroadcastConfigResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setGsmBroadcastConfigResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#setSmscAddressResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setSmscAddressResponse(_arg_info) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setSmscAddressResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setSmscAddressResponse(_arg_info, _aidl_reply)
      }
    )
  }
  fn r#writeSmsToRuimResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_index: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_writeSmsToRuimResponse(_arg_info, _arg_index) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#writeSmsToRuimResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_writeSmsToRuimResponse(_arg_info, _arg_index, _aidl_reply)
      }
    )
  }
  fn r#writeSmsToSimResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_index: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_writeSmsToSimResponse(_arg_info, _arg_index) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#writeSmsToSimResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_writeSmsToSimResponse(_arg_info, _arg_index, _aidl_reply)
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
impl IRadioMessagingResponse for binder::binder_impl::Binder<BnRadioMessagingResponse> {
  fn r#acknowledgeIncomingGsmSmsWithPduResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#acknowledgeIncomingGsmSmsWithPduResponse(_arg_info) }
  fn r#acknowledgeLastIncomingCdmaSmsResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#acknowledgeLastIncomingCdmaSmsResponse(_arg_info) }
  fn r#acknowledgeLastIncomingGsmSmsResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#acknowledgeLastIncomingGsmSmsResponse(_arg_info) }
  fn r#acknowledgeRequest<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#acknowledgeRequest(_arg_serial) }
  fn r#deleteSmsOnRuimResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#deleteSmsOnRuimResponse(_arg_info) }
  fn r#deleteSmsOnSimResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#deleteSmsOnSimResponse(_arg_info) }
  fn r#getCdmaBroadcastConfigResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_configs: &'l2 [crate::mangled::_7_android_8_hardware_5_radio_9_messaging_26_CdmaBroadcastSmsConfigInfo]) -> binder::Result<()> { self.0.r#getCdmaBroadcastConfigResponse(_arg_info, _arg_configs) }
  fn r#getGsmBroadcastConfigResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_configs: &'l2 [crate::mangled::_7_android_8_hardware_5_radio_9_messaging_25_GsmBroadcastSmsConfigInfo]) -> binder::Result<()> { self.0.r#getGsmBroadcastConfigResponse(_arg_info, _arg_configs) }
  fn r#getSmscAddressResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_smsc: &'l2 str) -> binder::Result<()> { self.0.r#getSmscAddressResponse(_arg_info, _arg_smsc) }
  fn r#reportSmsMemoryStatusResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#reportSmsMemoryStatusResponse(_arg_info) }
  fn r#sendCdmaSmsExpectMoreResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_sms: &'l2 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_SendSmsResult) -> binder::Result<()> { self.0.r#sendCdmaSmsExpectMoreResponse(_arg_info, _arg_sms) }
  fn r#sendCdmaSmsResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_sms: &'l2 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_SendSmsResult) -> binder::Result<()> { self.0.r#sendCdmaSmsResponse(_arg_info, _arg_sms) }
  fn r#sendImsSmsResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_sms: &'l2 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_SendSmsResult) -> binder::Result<()> { self.0.r#sendImsSmsResponse(_arg_info, _arg_sms) }
  fn r#sendSmsExpectMoreResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_sms: &'l2 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_SendSmsResult) -> binder::Result<()> { self.0.r#sendSmsExpectMoreResponse(_arg_info, _arg_sms) }
  fn r#sendSmsResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_sms: &'l2 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_SendSmsResult) -> binder::Result<()> { self.0.r#sendSmsResponse(_arg_info, _arg_sms) }
  fn r#setCdmaBroadcastActivationResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#setCdmaBroadcastActivationResponse(_arg_info) }
  fn r#setCdmaBroadcastConfigResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#setCdmaBroadcastConfigResponse(_arg_info) }
  fn r#setGsmBroadcastActivationResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#setGsmBroadcastActivationResponse(_arg_info) }
  fn r#setGsmBroadcastConfigResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#setGsmBroadcastConfigResponse(_arg_info) }
  fn r#setSmscAddressResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#setSmscAddressResponse(_arg_info) }
  fn r#writeSmsToRuimResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_index: i32) -> binder::Result<()> { self.0.r#writeSmsToRuimResponse(_arg_info, _arg_index) }
  fn r#writeSmsToSimResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_index: i32) -> binder::Result<()> { self.0.r#writeSmsToSimResponse(_arg_info, _arg_index) }
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> { self.0.r#getInterfaceVersion() }
}
fn on_transact(_aidl_service: &dyn IRadioMessagingResponse, _aidl_code: binder::binder_impl::TransactionCode, _aidl_data: &binder::binder_impl::BorrowedParcel<'_>, _aidl_reply: &mut binder::binder_impl::BorrowedParcel<'_>) -> core::result::Result<(), binder::StatusCode> {
  match _aidl_code {
    transactions::r#acknowledgeIncomingGsmSmsWithPduResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#acknowledgeIncomingGsmSmsWithPduResponse(&_arg_info);
      Ok(())
    }
    transactions::r#acknowledgeLastIncomingCdmaSmsResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#acknowledgeLastIncomingCdmaSmsResponse(&_arg_info);
      Ok(())
    }
    transactions::r#acknowledgeLastIncomingGsmSmsResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#acknowledgeLastIncomingGsmSmsResponse(&_arg_info);
      Ok(())
    }
    transactions::r#acknowledgeRequest => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#acknowledgeRequest(_arg_serial);
      Ok(())
    }
    transactions::r#deleteSmsOnRuimResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#deleteSmsOnRuimResponse(&_arg_info);
      Ok(())
    }
    transactions::r#deleteSmsOnSimResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#deleteSmsOnSimResponse(&_arg_info);
      Ok(())
    }
    transactions::r#getCdmaBroadcastConfigResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_configs: alloc::vec::Vec<crate::mangled::_7_android_8_hardware_5_radio_9_messaging_26_CdmaBroadcastSmsConfigInfo> = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getCdmaBroadcastConfigResponse(&_arg_info, &_arg_configs);
      Ok(())
    }
    transactions::r#getGsmBroadcastConfigResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_configs: alloc::vec::Vec<crate::mangled::_7_android_8_hardware_5_radio_9_messaging_25_GsmBroadcastSmsConfigInfo> = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getGsmBroadcastConfigResponse(&_arg_info, &_arg_configs);
      Ok(())
    }
    transactions::r#getSmscAddressResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_smsc: alloc::string::String = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getSmscAddressResponse(&_arg_info, &_arg_smsc);
      Ok(())
    }
    transactions::r#reportSmsMemoryStatusResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#reportSmsMemoryStatusResponse(&_arg_info);
      Ok(())
    }
    transactions::r#sendCdmaSmsExpectMoreResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_sms: crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_SendSmsResult = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#sendCdmaSmsExpectMoreResponse(&_arg_info, &_arg_sms);
      Ok(())
    }
    transactions::r#sendCdmaSmsResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_sms: crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_SendSmsResult = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#sendCdmaSmsResponse(&_arg_info, &_arg_sms);
      Ok(())
    }
    transactions::r#sendImsSmsResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_sms: crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_SendSmsResult = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#sendImsSmsResponse(&_arg_info, &_arg_sms);
      Ok(())
    }
    transactions::r#sendSmsExpectMoreResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_sms: crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_SendSmsResult = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#sendSmsExpectMoreResponse(&_arg_info, &_arg_sms);
      Ok(())
    }
    transactions::r#sendSmsResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_sms: crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_SendSmsResult = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#sendSmsResponse(&_arg_info, &_arg_sms);
      Ok(())
    }
    transactions::r#setCdmaBroadcastActivationResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setCdmaBroadcastActivationResponse(&_arg_info);
      Ok(())
    }
    transactions::r#setCdmaBroadcastConfigResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setCdmaBroadcastConfigResponse(&_arg_info);
      Ok(())
    }
    transactions::r#setGsmBroadcastActivationResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setGsmBroadcastActivationResponse(&_arg_info);
      Ok(())
    }
    transactions::r#setGsmBroadcastConfigResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setGsmBroadcastConfigResponse(&_arg_info);
      Ok(())
    }
    transactions::r#setSmscAddressResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setSmscAddressResponse(&_arg_info);
      Ok(())
    }
    transactions::r#writeSmsToRuimResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_index: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#writeSmsToRuimResponse(&_arg_info, _arg_index);
      Ok(())
    }
    transactions::r#writeSmsToSimResponse => {
      let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
      let _arg_index: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#writeSmsToSimResponse(&_arg_info, _arg_index);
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
 pub use super::r#IRadioMessagingResponse as _7_android_8_hardware_5_radio_9_messaging_23_IRadioMessagingResponse;
}
