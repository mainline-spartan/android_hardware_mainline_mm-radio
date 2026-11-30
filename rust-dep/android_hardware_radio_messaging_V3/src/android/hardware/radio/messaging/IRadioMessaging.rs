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
  IRadioMessaging["android.hardware.radio.messaging.IRadioMessaging"] {
    native: BnRadioMessaging(on_transact),
    proxy: BpRadioMessaging {
      cached_version: core::sync::atomic::AtomicI32 = core::sync::atomic::AtomicI32::new(-1)
    },
    async: IRadioMessagingAsync(try_into_local_async),
    stability: binder::binder_impl::Stability::Vintf,
  }
}
pub trait IRadioMessaging: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.messaging.IRadioMessaging" }
  fn r#acknowledgeIncomingGsmSmsWithPdu<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_success: bool, _arg_ackPdu: &'l1 str) -> binder::Result<()>;
  fn r#acknowledgeLastIncomingCdmaSms<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_smsAck: &'l1 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_10_CdmaSmsAck) -> binder::Result<()>;
  fn r#acknowledgeLastIncomingGsmSms<'a, >(&'a self, _arg_serial: i32, _arg_success: bool, _arg_cause: crate::mangled::_7_android_8_hardware_5_radio_9_messaging_23_SmsAcknowledgeFailCause) -> binder::Result<()>;
  fn r#deleteSmsOnRuim<'a, >(&'a self, _arg_serial: i32, _arg_index: i32) -> binder::Result<()>;
  fn r#deleteSmsOnSim<'a, >(&'a self, _arg_serial: i32, _arg_index: i32) -> binder::Result<()>;
  fn r#getCdmaBroadcastConfig<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#getGsmBroadcastConfig<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#getSmscAddress<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  fn r#reportSmsMemoryStatus<'a, >(&'a self, _arg_serial: i32, _arg_available: bool) -> binder::Result<()>;
  fn r#responseAcknowledgement<'a, >(&'a self) -> binder::Result<()>;
  fn r#sendCdmaSms<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_sms: &'l1 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_14_CdmaSmsMessage) -> binder::Result<()>;
  fn r#sendCdmaSmsExpectMore<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_sms: &'l1 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_14_CdmaSmsMessage) -> binder::Result<()>;
  fn r#sendImsSms<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_message: &'l1 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_ImsSmsMessage) -> binder::Result<()>;
  fn r#sendSms<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_message: &'l1 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_GsmSmsMessage) -> binder::Result<()>;
  fn r#sendSmsExpectMore<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_message: &'l1 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_GsmSmsMessage) -> binder::Result<()>;
  fn r#setCdmaBroadcastActivation<'a, >(&'a self, _arg_serial: i32, _arg_activate: bool) -> binder::Result<()>;
  fn r#setCdmaBroadcastConfig<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_configInfo: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_9_messaging_26_CdmaBroadcastSmsConfigInfo]) -> binder::Result<()>;
  fn r#setGsmBroadcastActivation<'a, >(&'a self, _arg_serial: i32, _arg_activate: bool) -> binder::Result<()>;
  fn r#setGsmBroadcastConfig<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_configInfo: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_9_messaging_25_GsmBroadcastSmsConfigInfo]) -> binder::Result<()>;
  fn r#setResponseFunctions<'a, 'l1, 'l2, >(&'a self, _arg_radioMessagingResponse: &'l1 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_9_messaging_23_IRadioMessagingResponse>, _arg_radioMessagingIndication: &'l2 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_9_messaging_25_IRadioMessagingIndication>) -> binder::Result<()>;
  fn r#setSmscAddress<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_smsc: &'l1 str) -> binder::Result<()>;
  fn r#writeSmsToRuim<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_cdmaSms: &'l1 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_16_CdmaSmsWriteArgs) -> binder::Result<()>;
  fn r#writeSmsToSim<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_smsWriteArgs: &'l1 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_12_SmsWriteArgs) -> binder::Result<()>;
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> {
    Ok(VERSION)
  }
  fn try_as_async_server<'a>(&'a self) -> Option<&'a (dyn IRadioMessagingAsyncServer + Send + Sync)> {
    None
  }
}
pub trait IRadioMessagingAsync<P>: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.messaging.IRadioMessaging" }
  fn r#acknowledgeIncomingGsmSmsWithPdu<'a, >(&'a self, _arg_serial: i32, _arg_success: bool, _arg_ackPdu: &'a str) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#acknowledgeLastIncomingCdmaSms<'a, >(&'a self, _arg_serial: i32, _arg_smsAck: &'a crate::mangled::_7_android_8_hardware_5_radio_9_messaging_10_CdmaSmsAck) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#acknowledgeLastIncomingGsmSms<'a, >(&'a self, _arg_serial: i32, _arg_success: bool, _arg_cause: crate::mangled::_7_android_8_hardware_5_radio_9_messaging_23_SmsAcknowledgeFailCause) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#deleteSmsOnRuim<'a, >(&'a self, _arg_serial: i32, _arg_index: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#deleteSmsOnSim<'a, >(&'a self, _arg_serial: i32, _arg_index: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getCdmaBroadcastConfig<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getGsmBroadcastConfig<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getSmscAddress<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#reportSmsMemoryStatus<'a, >(&'a self, _arg_serial: i32, _arg_available: bool) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#responseAcknowledgement<'a, >(&'a self) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#sendCdmaSms<'a, >(&'a self, _arg_serial: i32, _arg_sms: &'a crate::mangled::_7_android_8_hardware_5_radio_9_messaging_14_CdmaSmsMessage) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#sendCdmaSmsExpectMore<'a, >(&'a self, _arg_serial: i32, _arg_sms: &'a crate::mangled::_7_android_8_hardware_5_radio_9_messaging_14_CdmaSmsMessage) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#sendImsSms<'a, >(&'a self, _arg_serial: i32, _arg_message: &'a crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_ImsSmsMessage) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#sendSms<'a, >(&'a self, _arg_serial: i32, _arg_message: &'a crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_GsmSmsMessage) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#sendSmsExpectMore<'a, >(&'a self, _arg_serial: i32, _arg_message: &'a crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_GsmSmsMessage) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setCdmaBroadcastActivation<'a, >(&'a self, _arg_serial: i32, _arg_activate: bool) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setCdmaBroadcastConfig<'a, >(&'a self, _arg_serial: i32, _arg_configInfo: &'a [crate::mangled::_7_android_8_hardware_5_radio_9_messaging_26_CdmaBroadcastSmsConfigInfo]) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setGsmBroadcastActivation<'a, >(&'a self, _arg_serial: i32, _arg_activate: bool) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setGsmBroadcastConfig<'a, >(&'a self, _arg_serial: i32, _arg_configInfo: &'a [crate::mangled::_7_android_8_hardware_5_radio_9_messaging_25_GsmBroadcastSmsConfigInfo]) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setResponseFunctions<'a, >(&'a self, _arg_radioMessagingResponse: &'a binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_9_messaging_23_IRadioMessagingResponse>, _arg_radioMessagingIndication: &'a binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_9_messaging_25_IRadioMessagingIndication>) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#setSmscAddress<'a, >(&'a self, _arg_serial: i32, _arg_smsc: &'a str) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#writeSmsToRuim<'a, >(&'a self, _arg_serial: i32, _arg_cdmaSms: &'a crate::mangled::_7_android_8_hardware_5_radio_9_messaging_16_CdmaSmsWriteArgs) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#writeSmsToSim<'a, >(&'a self, _arg_serial: i32, _arg_smsWriteArgs: &'a crate::mangled::_7_android_8_hardware_5_radio_9_messaging_12_SmsWriteArgs) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::BoxFuture<'a, binder::Result<i32>> {
    Box::pin(async move { Ok(VERSION) })
  }
}
#[::async_trait::async_trait]
pub trait IRadioMessagingAsyncServer: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.messaging.IRadioMessaging" }
  async fn r#acknowledgeIncomingGsmSmsWithPdu<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_success: bool, _arg_ackPdu: &'l1 str) -> binder::Result<()>;
  async fn r#acknowledgeLastIncomingCdmaSms<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_smsAck: &'l1 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_10_CdmaSmsAck) -> binder::Result<()>;
  async fn r#acknowledgeLastIncomingGsmSms<'a, >(&'a self, _arg_serial: i32, _arg_success: bool, _arg_cause: crate::mangled::_7_android_8_hardware_5_radio_9_messaging_23_SmsAcknowledgeFailCause) -> binder::Result<()>;
  async fn r#deleteSmsOnRuim<'a, >(&'a self, _arg_serial: i32, _arg_index: i32) -> binder::Result<()>;
  async fn r#deleteSmsOnSim<'a, >(&'a self, _arg_serial: i32, _arg_index: i32) -> binder::Result<()>;
  async fn r#getCdmaBroadcastConfig<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#getGsmBroadcastConfig<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#getSmscAddress<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
  async fn r#reportSmsMemoryStatus<'a, >(&'a self, _arg_serial: i32, _arg_available: bool) -> binder::Result<()>;
  async fn r#responseAcknowledgement<'a, >(&'a self) -> binder::Result<()>;
  async fn r#sendCdmaSms<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_sms: &'l1 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_14_CdmaSmsMessage) -> binder::Result<()>;
  async fn r#sendCdmaSmsExpectMore<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_sms: &'l1 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_14_CdmaSmsMessage) -> binder::Result<()>;
  async fn r#sendImsSms<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_message: &'l1 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_ImsSmsMessage) -> binder::Result<()>;
  async fn r#sendSms<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_message: &'l1 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_GsmSmsMessage) -> binder::Result<()>;
  async fn r#sendSmsExpectMore<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_message: &'l1 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_GsmSmsMessage) -> binder::Result<()>;
  async fn r#setCdmaBroadcastActivation<'a, >(&'a self, _arg_serial: i32, _arg_activate: bool) -> binder::Result<()>;
  async fn r#setCdmaBroadcastConfig<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_configInfo: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_9_messaging_26_CdmaBroadcastSmsConfigInfo]) -> binder::Result<()>;
  async fn r#setGsmBroadcastActivation<'a, >(&'a self, _arg_serial: i32, _arg_activate: bool) -> binder::Result<()>;
  async fn r#setGsmBroadcastConfig<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_configInfo: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_9_messaging_25_GsmBroadcastSmsConfigInfo]) -> binder::Result<()>;
  async fn r#setResponseFunctions<'a, 'l1, 'l2, >(&'a self, _arg_radioMessagingResponse: &'l1 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_9_messaging_23_IRadioMessagingResponse>, _arg_radioMessagingIndication: &'l2 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_9_messaging_25_IRadioMessagingIndication>) -> binder::Result<()>;
  async fn r#setSmscAddress<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_smsc: &'l1 str) -> binder::Result<()>;
  async fn r#writeSmsToRuim<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_cdmaSms: &'l1 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_16_CdmaSmsWriteArgs) -> binder::Result<()>;
  async fn r#writeSmsToSim<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_smsWriteArgs: &'l1 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_12_SmsWriteArgs) -> binder::Result<()>;
}
impl BnRadioMessaging {
  /// Create a new async binder service.
  pub fn new_async_binder<T, R>(inner: T, rt: R, features: binder::BinderFeatures) -> binder::Strong<dyn IRadioMessaging>
  where
    T: IRadioMessagingAsyncServer + binder::Interface + Send + Sync + 'static,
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
    impl<T, R> IRadioMessaging for Wrapper<T, R>
    where
      T: IRadioMessagingAsyncServer + Send + Sync + 'static,
      R: binder::binder_impl::BinderAsyncRuntime + Send + Sync + 'static,
    {
      fn r#acknowledgeIncomingGsmSmsWithPdu<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_success: bool, _arg_ackPdu: &'l1 str) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#acknowledgeIncomingGsmSmsWithPdu(_arg_serial, _arg_success, _arg_ackPdu))
      }
      fn r#acknowledgeLastIncomingCdmaSms<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_smsAck: &'l1 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_10_CdmaSmsAck) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#acknowledgeLastIncomingCdmaSms(_arg_serial, _arg_smsAck))
      }
      fn r#acknowledgeLastIncomingGsmSms<'a, >(&'a self, _arg_serial: i32, _arg_success: bool, _arg_cause: crate::mangled::_7_android_8_hardware_5_radio_9_messaging_23_SmsAcknowledgeFailCause) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#acknowledgeLastIncomingGsmSms(_arg_serial, _arg_success, _arg_cause))
      }
      fn r#deleteSmsOnRuim<'a, >(&'a self, _arg_serial: i32, _arg_index: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#deleteSmsOnRuim(_arg_serial, _arg_index))
      }
      fn r#deleteSmsOnSim<'a, >(&'a self, _arg_serial: i32, _arg_index: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#deleteSmsOnSim(_arg_serial, _arg_index))
      }
      fn r#getCdmaBroadcastConfig<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getCdmaBroadcastConfig(_arg_serial))
      }
      fn r#getGsmBroadcastConfig<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getGsmBroadcastConfig(_arg_serial))
      }
      fn r#getSmscAddress<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#getSmscAddress(_arg_serial))
      }
      fn r#reportSmsMemoryStatus<'a, >(&'a self, _arg_serial: i32, _arg_available: bool) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#reportSmsMemoryStatus(_arg_serial, _arg_available))
      }
      fn r#responseAcknowledgement<'a, >(&'a self) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#responseAcknowledgement())
      }
      fn r#sendCdmaSms<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_sms: &'l1 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_14_CdmaSmsMessage) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#sendCdmaSms(_arg_serial, _arg_sms))
      }
      fn r#sendCdmaSmsExpectMore<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_sms: &'l1 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_14_CdmaSmsMessage) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#sendCdmaSmsExpectMore(_arg_serial, _arg_sms))
      }
      fn r#sendImsSms<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_message: &'l1 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_ImsSmsMessage) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#sendImsSms(_arg_serial, _arg_message))
      }
      fn r#sendSms<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_message: &'l1 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_GsmSmsMessage) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#sendSms(_arg_serial, _arg_message))
      }
      fn r#sendSmsExpectMore<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_message: &'l1 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_GsmSmsMessage) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#sendSmsExpectMore(_arg_serial, _arg_message))
      }
      fn r#setCdmaBroadcastActivation<'a, >(&'a self, _arg_serial: i32, _arg_activate: bool) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setCdmaBroadcastActivation(_arg_serial, _arg_activate))
      }
      fn r#setCdmaBroadcastConfig<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_configInfo: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_9_messaging_26_CdmaBroadcastSmsConfigInfo]) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setCdmaBroadcastConfig(_arg_serial, _arg_configInfo))
      }
      fn r#setGsmBroadcastActivation<'a, >(&'a self, _arg_serial: i32, _arg_activate: bool) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setGsmBroadcastActivation(_arg_serial, _arg_activate))
      }
      fn r#setGsmBroadcastConfig<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_configInfo: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_9_messaging_25_GsmBroadcastSmsConfigInfo]) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setGsmBroadcastConfig(_arg_serial, _arg_configInfo))
      }
      fn r#setResponseFunctions<'a, 'l1, 'l2, >(&'a self, _arg_radioMessagingResponse: &'l1 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_9_messaging_23_IRadioMessagingResponse>, _arg_radioMessagingIndication: &'l2 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_9_messaging_25_IRadioMessagingIndication>) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setResponseFunctions(_arg_radioMessagingResponse, _arg_radioMessagingIndication))
      }
      fn r#setSmscAddress<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_smsc: &'l1 str) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#setSmscAddress(_arg_serial, _arg_smsc))
      }
      fn r#writeSmsToRuim<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_cdmaSms: &'l1 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_16_CdmaSmsWriteArgs) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#writeSmsToRuim(_arg_serial, _arg_cdmaSms))
      }
      fn r#writeSmsToSim<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_smsWriteArgs: &'l1 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_12_SmsWriteArgs) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#writeSmsToSim(_arg_serial, _arg_smsWriteArgs))
      }
      fn try_as_async_server(&self) -> Option<&(dyn IRadioMessagingAsyncServer + Send + Sync)> {
        Some(&self._inner)
      }
    }
    let wrapped = Wrapper { _inner: inner, _rt: rt };
    Self::new_binder(wrapped, features)
  }
  pub fn try_into_local_async<P: binder::BinderAsyncPool + 'static>(_native: binder::binder_impl::Binder<Self>) -> Option<binder::Strong<dyn IRadioMessagingAsync<P>>> {
    struct Wrapper {
      _native: binder::binder_impl::Binder<BnRadioMessaging>
    }
    impl binder::Interface for Wrapper {}
    impl<P: binder::BinderAsyncPool> IRadioMessagingAsync<P> for Wrapper {
      fn r#acknowledgeIncomingGsmSmsWithPdu<'a, >(&'a self, _arg_serial: i32, _arg_success: bool, _arg_ackPdu: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#acknowledgeIncomingGsmSmsWithPdu(_arg_serial, _arg_success, _arg_ackPdu))
      }
      fn r#acknowledgeLastIncomingCdmaSms<'a, >(&'a self, _arg_serial: i32, _arg_smsAck: &'a crate::mangled::_7_android_8_hardware_5_radio_9_messaging_10_CdmaSmsAck) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#acknowledgeLastIncomingCdmaSms(_arg_serial, _arg_smsAck))
      }
      fn r#acknowledgeLastIncomingGsmSms<'a, >(&'a self, _arg_serial: i32, _arg_success: bool, _arg_cause: crate::mangled::_7_android_8_hardware_5_radio_9_messaging_23_SmsAcknowledgeFailCause) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#acknowledgeLastIncomingGsmSms(_arg_serial, _arg_success, _arg_cause))
      }
      fn r#deleteSmsOnRuim<'a, >(&'a self, _arg_serial: i32, _arg_index: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#deleteSmsOnRuim(_arg_serial, _arg_index))
      }
      fn r#deleteSmsOnSim<'a, >(&'a self, _arg_serial: i32, _arg_index: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#deleteSmsOnSim(_arg_serial, _arg_index))
      }
      fn r#getCdmaBroadcastConfig<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getCdmaBroadcastConfig(_arg_serial))
      }
      fn r#getGsmBroadcastConfig<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getGsmBroadcastConfig(_arg_serial))
      }
      fn r#getSmscAddress<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#getSmscAddress(_arg_serial))
      }
      fn r#reportSmsMemoryStatus<'a, >(&'a self, _arg_serial: i32, _arg_available: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#reportSmsMemoryStatus(_arg_serial, _arg_available))
      }
      fn r#responseAcknowledgement<'a, >(&'a self) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#responseAcknowledgement())
      }
      fn r#sendCdmaSms<'a, >(&'a self, _arg_serial: i32, _arg_sms: &'a crate::mangled::_7_android_8_hardware_5_radio_9_messaging_14_CdmaSmsMessage) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#sendCdmaSms(_arg_serial, _arg_sms))
      }
      fn r#sendCdmaSmsExpectMore<'a, >(&'a self, _arg_serial: i32, _arg_sms: &'a crate::mangled::_7_android_8_hardware_5_radio_9_messaging_14_CdmaSmsMessage) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#sendCdmaSmsExpectMore(_arg_serial, _arg_sms))
      }
      fn r#sendImsSms<'a, >(&'a self, _arg_serial: i32, _arg_message: &'a crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_ImsSmsMessage) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#sendImsSms(_arg_serial, _arg_message))
      }
      fn r#sendSms<'a, >(&'a self, _arg_serial: i32, _arg_message: &'a crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_GsmSmsMessage) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#sendSms(_arg_serial, _arg_message))
      }
      fn r#sendSmsExpectMore<'a, >(&'a self, _arg_serial: i32, _arg_message: &'a crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_GsmSmsMessage) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#sendSmsExpectMore(_arg_serial, _arg_message))
      }
      fn r#setCdmaBroadcastActivation<'a, >(&'a self, _arg_serial: i32, _arg_activate: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setCdmaBroadcastActivation(_arg_serial, _arg_activate))
      }
      fn r#setCdmaBroadcastConfig<'a, >(&'a self, _arg_serial: i32, _arg_configInfo: &'a [crate::mangled::_7_android_8_hardware_5_radio_9_messaging_26_CdmaBroadcastSmsConfigInfo]) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setCdmaBroadcastConfig(_arg_serial, _arg_configInfo))
      }
      fn r#setGsmBroadcastActivation<'a, >(&'a self, _arg_serial: i32, _arg_activate: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setGsmBroadcastActivation(_arg_serial, _arg_activate))
      }
      fn r#setGsmBroadcastConfig<'a, >(&'a self, _arg_serial: i32, _arg_configInfo: &'a [crate::mangled::_7_android_8_hardware_5_radio_9_messaging_25_GsmBroadcastSmsConfigInfo]) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setGsmBroadcastConfig(_arg_serial, _arg_configInfo))
      }
      fn r#setResponseFunctions<'a, >(&'a self, _arg_radioMessagingResponse: &'a binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_9_messaging_23_IRadioMessagingResponse>, _arg_radioMessagingIndication: &'a binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_9_messaging_25_IRadioMessagingIndication>) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setResponseFunctions(_arg_radioMessagingResponse, _arg_radioMessagingIndication))
      }
      fn r#setSmscAddress<'a, >(&'a self, _arg_serial: i32, _arg_smsc: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#setSmscAddress(_arg_serial, _arg_smsc))
      }
      fn r#writeSmsToRuim<'a, >(&'a self, _arg_serial: i32, _arg_cdmaSms: &'a crate::mangled::_7_android_8_hardware_5_radio_9_messaging_16_CdmaSmsWriteArgs) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#writeSmsToRuim(_arg_serial, _arg_cdmaSms))
      }
      fn r#writeSmsToSim<'a, >(&'a self, _arg_serial: i32, _arg_smsWriteArgs: &'a crate::mangled::_7_android_8_hardware_5_radio_9_messaging_12_SmsWriteArgs) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#writeSmsToSim(_arg_serial, _arg_smsWriteArgs))
      }
    }
    if _native.try_as_async_server().is_some() {
      Some(binder::Strong::new(Box::new(Wrapper { _native }) as Box<dyn IRadioMessagingAsync<P>>))
    } else {
      None
    }
  }
}
pub mod transactions {
  pub const r#acknowledgeIncomingGsmSmsWithPdu: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 0;
  pub const r#acknowledgeLastIncomingCdmaSms: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 1;
  pub const r#acknowledgeLastIncomingGsmSms: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 2;
  pub const r#deleteSmsOnRuim: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 3;
  pub const r#deleteSmsOnSim: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 4;
  pub const r#getCdmaBroadcastConfig: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 5;
  pub const r#getGsmBroadcastConfig: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 6;
  pub const r#getSmscAddress: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 7;
  pub const r#reportSmsMemoryStatus: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 8;
  pub const r#responseAcknowledgement: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 9;
  pub const r#sendCdmaSms: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 10;
  pub const r#sendCdmaSmsExpectMore: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 11;
  pub const r#sendImsSms: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 12;
  pub const r#sendSms: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 13;
  pub const r#sendSmsExpectMore: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 14;
  pub const r#setCdmaBroadcastActivation: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 15;
  pub const r#setCdmaBroadcastConfig: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 16;
  pub const r#setGsmBroadcastActivation: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 17;
  pub const r#setGsmBroadcastConfig: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 18;
  pub const r#setResponseFunctions: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 19;
  pub const r#setSmscAddress: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 20;
  pub const r#writeSmsToRuim: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 21;
  pub const r#writeSmsToSim: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 22;
  pub const r#getInterfaceVersion: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 16777214;
}
pub const VERSION: i32 = 3;
impl BpRadioMessaging {
  fn build_parcel_acknowledgeIncomingGsmSmsWithPdu(&self, _arg_serial: i32, _arg_success: bool, _arg_ackPdu: &str) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(&_arg_success)?;
    aidl_data.write(_arg_ackPdu)?;
    Ok(aidl_data)
  }
  fn read_response_acknowledgeIncomingGsmSmsWithPdu(&self, _arg_serial: i32, _arg_success: bool, _arg_ackPdu: &str, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_acknowledgeLastIncomingCdmaSms(&self, _arg_serial: i32, _arg_smsAck: &crate::mangled::_7_android_8_hardware_5_radio_9_messaging_10_CdmaSmsAck) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(_arg_smsAck)?;
    Ok(aidl_data)
  }
  fn read_response_acknowledgeLastIncomingCdmaSms(&self, _arg_serial: i32, _arg_smsAck: &crate::mangled::_7_android_8_hardware_5_radio_9_messaging_10_CdmaSmsAck, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_acknowledgeLastIncomingGsmSms(&self, _arg_serial: i32, _arg_success: bool, _arg_cause: crate::mangled::_7_android_8_hardware_5_radio_9_messaging_23_SmsAcknowledgeFailCause) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(&_arg_success)?;
    aidl_data.write(&_arg_cause)?;
    Ok(aidl_data)
  }
  fn read_response_acknowledgeLastIncomingGsmSms(&self, _arg_serial: i32, _arg_success: bool, _arg_cause: crate::mangled::_7_android_8_hardware_5_radio_9_messaging_23_SmsAcknowledgeFailCause, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_deleteSmsOnRuim(&self, _arg_serial: i32, _arg_index: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(&_arg_index)?;
    Ok(aidl_data)
  }
  fn read_response_deleteSmsOnRuim(&self, _arg_serial: i32, _arg_index: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_deleteSmsOnSim(&self, _arg_serial: i32, _arg_index: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(&_arg_index)?;
    Ok(aidl_data)
  }
  fn read_response_deleteSmsOnSim(&self, _arg_serial: i32, _arg_index: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getCdmaBroadcastConfig(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_getCdmaBroadcastConfig(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getGsmBroadcastConfig(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_getGsmBroadcastConfig(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_getSmscAddress(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    Ok(aidl_data)
  }
  fn read_response_getSmscAddress(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_reportSmsMemoryStatus(&self, _arg_serial: i32, _arg_available: bool) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(&_arg_available)?;
    Ok(aidl_data)
  }
  fn read_response_reportSmsMemoryStatus(&self, _arg_serial: i32, _arg_available: bool, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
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
  fn build_parcel_sendCdmaSms(&self, _arg_serial: i32, _arg_sms: &crate::mangled::_7_android_8_hardware_5_radio_9_messaging_14_CdmaSmsMessage) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(_arg_sms)?;
    Ok(aidl_data)
  }
  fn read_response_sendCdmaSms(&self, _arg_serial: i32, _arg_sms: &crate::mangled::_7_android_8_hardware_5_radio_9_messaging_14_CdmaSmsMessage, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_sendCdmaSmsExpectMore(&self, _arg_serial: i32, _arg_sms: &crate::mangled::_7_android_8_hardware_5_radio_9_messaging_14_CdmaSmsMessage) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(_arg_sms)?;
    Ok(aidl_data)
  }
  fn read_response_sendCdmaSmsExpectMore(&self, _arg_serial: i32, _arg_sms: &crate::mangled::_7_android_8_hardware_5_radio_9_messaging_14_CdmaSmsMessage, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_sendImsSms(&self, _arg_serial: i32, _arg_message: &crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_ImsSmsMessage) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(_arg_message)?;
    Ok(aidl_data)
  }
  fn read_response_sendImsSms(&self, _arg_serial: i32, _arg_message: &crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_ImsSmsMessage, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_sendSms(&self, _arg_serial: i32, _arg_message: &crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_GsmSmsMessage) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(_arg_message)?;
    Ok(aidl_data)
  }
  fn read_response_sendSms(&self, _arg_serial: i32, _arg_message: &crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_GsmSmsMessage, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_sendSmsExpectMore(&self, _arg_serial: i32, _arg_message: &crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_GsmSmsMessage) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(_arg_message)?;
    Ok(aidl_data)
  }
  fn read_response_sendSmsExpectMore(&self, _arg_serial: i32, _arg_message: &crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_GsmSmsMessage, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setCdmaBroadcastActivation(&self, _arg_serial: i32, _arg_activate: bool) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(&_arg_activate)?;
    Ok(aidl_data)
  }
  fn read_response_setCdmaBroadcastActivation(&self, _arg_serial: i32, _arg_activate: bool, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setCdmaBroadcastConfig(&self, _arg_serial: i32, _arg_configInfo: &[crate::mangled::_7_android_8_hardware_5_radio_9_messaging_26_CdmaBroadcastSmsConfigInfo]) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(_arg_configInfo)?;
    Ok(aidl_data)
  }
  fn read_response_setCdmaBroadcastConfig(&self, _arg_serial: i32, _arg_configInfo: &[crate::mangled::_7_android_8_hardware_5_radio_9_messaging_26_CdmaBroadcastSmsConfigInfo], _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setGsmBroadcastActivation(&self, _arg_serial: i32, _arg_activate: bool) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(&_arg_activate)?;
    Ok(aidl_data)
  }
  fn read_response_setGsmBroadcastActivation(&self, _arg_serial: i32, _arg_activate: bool, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setGsmBroadcastConfig(&self, _arg_serial: i32, _arg_configInfo: &[crate::mangled::_7_android_8_hardware_5_radio_9_messaging_25_GsmBroadcastSmsConfigInfo]) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(_arg_configInfo)?;
    Ok(aidl_data)
  }
  fn read_response_setGsmBroadcastConfig(&self, _arg_serial: i32, _arg_configInfo: &[crate::mangled::_7_android_8_hardware_5_radio_9_messaging_25_GsmBroadcastSmsConfigInfo], _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setResponseFunctions(&self, _arg_radioMessagingResponse: &binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_9_messaging_23_IRadioMessagingResponse>, _arg_radioMessagingIndication: &binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_9_messaging_25_IRadioMessagingIndication>) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(_arg_radioMessagingResponse)?;
    aidl_data.write(_arg_radioMessagingIndication)?;
    Ok(aidl_data)
  }
  fn read_response_setResponseFunctions(&self, _arg_radioMessagingResponse: &binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_9_messaging_23_IRadioMessagingResponse>, _arg_radioMessagingIndication: &binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_9_messaging_25_IRadioMessagingIndication>, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_setSmscAddress(&self, _arg_serial: i32, _arg_smsc: &str) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(_arg_smsc)?;
    Ok(aidl_data)
  }
  fn read_response_setSmscAddress(&self, _arg_serial: i32, _arg_smsc: &str, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_writeSmsToRuim(&self, _arg_serial: i32, _arg_cdmaSms: &crate::mangled::_7_android_8_hardware_5_radio_9_messaging_16_CdmaSmsWriteArgs) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(_arg_cdmaSms)?;
    Ok(aidl_data)
  }
  fn read_response_writeSmsToRuim(&self, _arg_serial: i32, _arg_cdmaSms: &crate::mangled::_7_android_8_hardware_5_radio_9_messaging_16_CdmaSmsWriteArgs, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_writeSmsToSim(&self, _arg_serial: i32, _arg_smsWriteArgs: &crate::mangled::_7_android_8_hardware_5_radio_9_messaging_12_SmsWriteArgs) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_serial)?;
    aidl_data.write(_arg_smsWriteArgs)?;
    Ok(aidl_data)
  }
  fn read_response_writeSmsToSim(&self, _arg_serial: i32, _arg_smsWriteArgs: &crate::mangled::_7_android_8_hardware_5_radio_9_messaging_12_SmsWriteArgs, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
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
impl IRadioMessaging for BpRadioMessaging {
  fn r#acknowledgeIncomingGsmSmsWithPdu<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_success: bool, _arg_ackPdu: &'l1 str) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_acknowledgeIncomingGsmSmsWithPdu(_arg_serial, _arg_success, _arg_ackPdu)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#acknowledgeIncomingGsmSmsWithPdu, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_acknowledgeIncomingGsmSmsWithPdu(_arg_serial, _arg_success, _arg_ackPdu, _aidl_reply)
  }
  fn r#acknowledgeLastIncomingCdmaSms<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_smsAck: &'l1 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_10_CdmaSmsAck) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_acknowledgeLastIncomingCdmaSms(_arg_serial, _arg_smsAck)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#acknowledgeLastIncomingCdmaSms, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_acknowledgeLastIncomingCdmaSms(_arg_serial, _arg_smsAck, _aidl_reply)
  }
  fn r#acknowledgeLastIncomingGsmSms<'a, >(&'a self, _arg_serial: i32, _arg_success: bool, _arg_cause: crate::mangled::_7_android_8_hardware_5_radio_9_messaging_23_SmsAcknowledgeFailCause) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_acknowledgeLastIncomingGsmSms(_arg_serial, _arg_success, _arg_cause)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#acknowledgeLastIncomingGsmSms, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_acknowledgeLastIncomingGsmSms(_arg_serial, _arg_success, _arg_cause, _aidl_reply)
  }
  fn r#deleteSmsOnRuim<'a, >(&'a self, _arg_serial: i32, _arg_index: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_deleteSmsOnRuim(_arg_serial, _arg_index)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#deleteSmsOnRuim, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_deleteSmsOnRuim(_arg_serial, _arg_index, _aidl_reply)
  }
  fn r#deleteSmsOnSim<'a, >(&'a self, _arg_serial: i32, _arg_index: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_deleteSmsOnSim(_arg_serial, _arg_index)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#deleteSmsOnSim, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_deleteSmsOnSim(_arg_serial, _arg_index, _aidl_reply)
  }
  fn r#getCdmaBroadcastConfig<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getCdmaBroadcastConfig(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getCdmaBroadcastConfig, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getCdmaBroadcastConfig(_arg_serial, _aidl_reply)
  }
  fn r#getGsmBroadcastConfig<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getGsmBroadcastConfig(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getGsmBroadcastConfig, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getGsmBroadcastConfig(_arg_serial, _aidl_reply)
  }
  fn r#getSmscAddress<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_getSmscAddress(_arg_serial)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getSmscAddress, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_getSmscAddress(_arg_serial, _aidl_reply)
  }
  fn r#reportSmsMemoryStatus<'a, >(&'a self, _arg_serial: i32, _arg_available: bool) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_reportSmsMemoryStatus(_arg_serial, _arg_available)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#reportSmsMemoryStatus, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_reportSmsMemoryStatus(_arg_serial, _arg_available, _aidl_reply)
  }
  fn r#responseAcknowledgement<'a, >(&'a self) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_responseAcknowledgement()?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#responseAcknowledgement, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_responseAcknowledgement(_aidl_reply)
  }
  fn r#sendCdmaSms<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_sms: &'l1 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_14_CdmaSmsMessage) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_sendCdmaSms(_arg_serial, _arg_sms)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#sendCdmaSms, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_sendCdmaSms(_arg_serial, _arg_sms, _aidl_reply)
  }
  fn r#sendCdmaSmsExpectMore<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_sms: &'l1 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_14_CdmaSmsMessage) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_sendCdmaSmsExpectMore(_arg_serial, _arg_sms)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#sendCdmaSmsExpectMore, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_sendCdmaSmsExpectMore(_arg_serial, _arg_sms, _aidl_reply)
  }
  fn r#sendImsSms<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_message: &'l1 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_ImsSmsMessage) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_sendImsSms(_arg_serial, _arg_message)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#sendImsSms, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_sendImsSms(_arg_serial, _arg_message, _aidl_reply)
  }
  fn r#sendSms<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_message: &'l1 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_GsmSmsMessage) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_sendSms(_arg_serial, _arg_message)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#sendSms, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_sendSms(_arg_serial, _arg_message, _aidl_reply)
  }
  fn r#sendSmsExpectMore<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_message: &'l1 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_GsmSmsMessage) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_sendSmsExpectMore(_arg_serial, _arg_message)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#sendSmsExpectMore, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_sendSmsExpectMore(_arg_serial, _arg_message, _aidl_reply)
  }
  fn r#setCdmaBroadcastActivation<'a, >(&'a self, _arg_serial: i32, _arg_activate: bool) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setCdmaBroadcastActivation(_arg_serial, _arg_activate)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setCdmaBroadcastActivation, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setCdmaBroadcastActivation(_arg_serial, _arg_activate, _aidl_reply)
  }
  fn r#setCdmaBroadcastConfig<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_configInfo: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_9_messaging_26_CdmaBroadcastSmsConfigInfo]) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setCdmaBroadcastConfig(_arg_serial, _arg_configInfo)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setCdmaBroadcastConfig, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setCdmaBroadcastConfig(_arg_serial, _arg_configInfo, _aidl_reply)
  }
  fn r#setGsmBroadcastActivation<'a, >(&'a self, _arg_serial: i32, _arg_activate: bool) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setGsmBroadcastActivation(_arg_serial, _arg_activate)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setGsmBroadcastActivation, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setGsmBroadcastActivation(_arg_serial, _arg_activate, _aidl_reply)
  }
  fn r#setGsmBroadcastConfig<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_configInfo: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_9_messaging_25_GsmBroadcastSmsConfigInfo]) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setGsmBroadcastConfig(_arg_serial, _arg_configInfo)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setGsmBroadcastConfig, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setGsmBroadcastConfig(_arg_serial, _arg_configInfo, _aidl_reply)
  }
  fn r#setResponseFunctions<'a, 'l1, 'l2, >(&'a self, _arg_radioMessagingResponse: &'l1 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_9_messaging_23_IRadioMessagingResponse>, _arg_radioMessagingIndication: &'l2 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_9_messaging_25_IRadioMessagingIndication>) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setResponseFunctions(_arg_radioMessagingResponse, _arg_radioMessagingIndication)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setResponseFunctions, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setResponseFunctions(_arg_radioMessagingResponse, _arg_radioMessagingIndication, _aidl_reply)
  }
  fn r#setSmscAddress<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_smsc: &'l1 str) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_setSmscAddress(_arg_serial, _arg_smsc)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#setSmscAddress, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_setSmscAddress(_arg_serial, _arg_smsc, _aidl_reply)
  }
  fn r#writeSmsToRuim<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_cdmaSms: &'l1 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_16_CdmaSmsWriteArgs) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_writeSmsToRuim(_arg_serial, _arg_cdmaSms)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#writeSmsToRuim, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_writeSmsToRuim(_arg_serial, _arg_cdmaSms, _aidl_reply)
  }
  fn r#writeSmsToSim<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_smsWriteArgs: &'l1 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_12_SmsWriteArgs) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_writeSmsToSim(_arg_serial, _arg_smsWriteArgs)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#writeSmsToSim, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_writeSmsToSim(_arg_serial, _arg_smsWriteArgs, _aidl_reply)
  }
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> {
    let _aidl_version = self.cached_version.load(core::sync::atomic::Ordering::Relaxed);
    if _aidl_version != -1 { return Ok(_aidl_version); }
    let _aidl_data = self.build_parcel_getInterfaceVersion()?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getInterfaceVersion, _aidl_data, FLAG_PRIVATE_LOCAL);
    self.read_response_getInterfaceVersion(_aidl_reply)
  }
}
impl<P: binder::BinderAsyncPool> IRadioMessagingAsync<P> for BpRadioMessaging {
  fn r#acknowledgeIncomingGsmSmsWithPdu<'a, >(&'a self, _arg_serial: i32, _arg_success: bool, _arg_ackPdu: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_acknowledgeIncomingGsmSmsWithPdu(_arg_serial, _arg_success, _arg_ackPdu) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#acknowledgeIncomingGsmSmsWithPdu, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_acknowledgeIncomingGsmSmsWithPdu(_arg_serial, _arg_success, _arg_ackPdu, _aidl_reply)
      }
    )
  }
  fn r#acknowledgeLastIncomingCdmaSms<'a, >(&'a self, _arg_serial: i32, _arg_smsAck: &'a crate::mangled::_7_android_8_hardware_5_radio_9_messaging_10_CdmaSmsAck) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_acknowledgeLastIncomingCdmaSms(_arg_serial, _arg_smsAck) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#acknowledgeLastIncomingCdmaSms, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_acknowledgeLastIncomingCdmaSms(_arg_serial, _arg_smsAck, _aidl_reply)
      }
    )
  }
  fn r#acknowledgeLastIncomingGsmSms<'a, >(&'a self, _arg_serial: i32, _arg_success: bool, _arg_cause: crate::mangled::_7_android_8_hardware_5_radio_9_messaging_23_SmsAcknowledgeFailCause) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_acknowledgeLastIncomingGsmSms(_arg_serial, _arg_success, _arg_cause) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#acknowledgeLastIncomingGsmSms, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_acknowledgeLastIncomingGsmSms(_arg_serial, _arg_success, _arg_cause, _aidl_reply)
      }
    )
  }
  fn r#deleteSmsOnRuim<'a, >(&'a self, _arg_serial: i32, _arg_index: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_deleteSmsOnRuim(_arg_serial, _arg_index) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#deleteSmsOnRuim, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_deleteSmsOnRuim(_arg_serial, _arg_index, _aidl_reply)
      }
    )
  }
  fn r#deleteSmsOnSim<'a, >(&'a self, _arg_serial: i32, _arg_index: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_deleteSmsOnSim(_arg_serial, _arg_index) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#deleteSmsOnSim, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_deleteSmsOnSim(_arg_serial, _arg_index, _aidl_reply)
      }
    )
  }
  fn r#getCdmaBroadcastConfig<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getCdmaBroadcastConfig(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getCdmaBroadcastConfig, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getCdmaBroadcastConfig(_arg_serial, _aidl_reply)
      }
    )
  }
  fn r#getGsmBroadcastConfig<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getGsmBroadcastConfig(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getGsmBroadcastConfig, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getGsmBroadcastConfig(_arg_serial, _aidl_reply)
      }
    )
  }
  fn r#getSmscAddress<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_getSmscAddress(_arg_serial) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#getSmscAddress, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_getSmscAddress(_arg_serial, _aidl_reply)
      }
    )
  }
  fn r#reportSmsMemoryStatus<'a, >(&'a self, _arg_serial: i32, _arg_available: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_reportSmsMemoryStatus(_arg_serial, _arg_available) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#reportSmsMemoryStatus, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_reportSmsMemoryStatus(_arg_serial, _arg_available, _aidl_reply)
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
  fn r#sendCdmaSms<'a, >(&'a self, _arg_serial: i32, _arg_sms: &'a crate::mangled::_7_android_8_hardware_5_radio_9_messaging_14_CdmaSmsMessage) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_sendCdmaSms(_arg_serial, _arg_sms) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#sendCdmaSms, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_sendCdmaSms(_arg_serial, _arg_sms, _aidl_reply)
      }
    )
  }
  fn r#sendCdmaSmsExpectMore<'a, >(&'a self, _arg_serial: i32, _arg_sms: &'a crate::mangled::_7_android_8_hardware_5_radio_9_messaging_14_CdmaSmsMessage) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_sendCdmaSmsExpectMore(_arg_serial, _arg_sms) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#sendCdmaSmsExpectMore, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_sendCdmaSmsExpectMore(_arg_serial, _arg_sms, _aidl_reply)
      }
    )
  }
  fn r#sendImsSms<'a, >(&'a self, _arg_serial: i32, _arg_message: &'a crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_ImsSmsMessage) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_sendImsSms(_arg_serial, _arg_message) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#sendImsSms, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_sendImsSms(_arg_serial, _arg_message, _aidl_reply)
      }
    )
  }
  fn r#sendSms<'a, >(&'a self, _arg_serial: i32, _arg_message: &'a crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_GsmSmsMessage) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_sendSms(_arg_serial, _arg_message) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#sendSms, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_sendSms(_arg_serial, _arg_message, _aidl_reply)
      }
    )
  }
  fn r#sendSmsExpectMore<'a, >(&'a self, _arg_serial: i32, _arg_message: &'a crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_GsmSmsMessage) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_sendSmsExpectMore(_arg_serial, _arg_message) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#sendSmsExpectMore, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_sendSmsExpectMore(_arg_serial, _arg_message, _aidl_reply)
      }
    )
  }
  fn r#setCdmaBroadcastActivation<'a, >(&'a self, _arg_serial: i32, _arg_activate: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setCdmaBroadcastActivation(_arg_serial, _arg_activate) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setCdmaBroadcastActivation, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setCdmaBroadcastActivation(_arg_serial, _arg_activate, _aidl_reply)
      }
    )
  }
  fn r#setCdmaBroadcastConfig<'a, >(&'a self, _arg_serial: i32, _arg_configInfo: &'a [crate::mangled::_7_android_8_hardware_5_radio_9_messaging_26_CdmaBroadcastSmsConfigInfo]) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setCdmaBroadcastConfig(_arg_serial, _arg_configInfo) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setCdmaBroadcastConfig, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setCdmaBroadcastConfig(_arg_serial, _arg_configInfo, _aidl_reply)
      }
    )
  }
  fn r#setGsmBroadcastActivation<'a, >(&'a self, _arg_serial: i32, _arg_activate: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setGsmBroadcastActivation(_arg_serial, _arg_activate) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setGsmBroadcastActivation, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setGsmBroadcastActivation(_arg_serial, _arg_activate, _aidl_reply)
      }
    )
  }
  fn r#setGsmBroadcastConfig<'a, >(&'a self, _arg_serial: i32, _arg_configInfo: &'a [crate::mangled::_7_android_8_hardware_5_radio_9_messaging_25_GsmBroadcastSmsConfigInfo]) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setGsmBroadcastConfig(_arg_serial, _arg_configInfo) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setGsmBroadcastConfig, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setGsmBroadcastConfig(_arg_serial, _arg_configInfo, _aidl_reply)
      }
    )
  }
  fn r#setResponseFunctions<'a, >(&'a self, _arg_radioMessagingResponse: &'a binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_9_messaging_23_IRadioMessagingResponse>, _arg_radioMessagingIndication: &'a binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_9_messaging_25_IRadioMessagingIndication>) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setResponseFunctions(_arg_radioMessagingResponse, _arg_radioMessagingIndication) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setResponseFunctions, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setResponseFunctions(_arg_radioMessagingResponse, _arg_radioMessagingIndication, _aidl_reply)
      }
    )
  }
  fn r#setSmscAddress<'a, >(&'a self, _arg_serial: i32, _arg_smsc: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_setSmscAddress(_arg_serial, _arg_smsc) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#setSmscAddress, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_setSmscAddress(_arg_serial, _arg_smsc, _aidl_reply)
      }
    )
  }
  fn r#writeSmsToRuim<'a, >(&'a self, _arg_serial: i32, _arg_cdmaSms: &'a crate::mangled::_7_android_8_hardware_5_radio_9_messaging_16_CdmaSmsWriteArgs) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_writeSmsToRuim(_arg_serial, _arg_cdmaSms) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#writeSmsToRuim, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_writeSmsToRuim(_arg_serial, _arg_cdmaSms, _aidl_reply)
      }
    )
  }
  fn r#writeSmsToSim<'a, >(&'a self, _arg_serial: i32, _arg_smsWriteArgs: &'a crate::mangled::_7_android_8_hardware_5_radio_9_messaging_12_SmsWriteArgs) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_writeSmsToSim(_arg_serial, _arg_smsWriteArgs) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#writeSmsToSim, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_writeSmsToSim(_arg_serial, _arg_smsWriteArgs, _aidl_reply)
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
impl IRadioMessaging for binder::binder_impl::Binder<BnRadioMessaging> {
  fn r#acknowledgeIncomingGsmSmsWithPdu<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_success: bool, _arg_ackPdu: &'l1 str) -> binder::Result<()> { self.0.r#acknowledgeIncomingGsmSmsWithPdu(_arg_serial, _arg_success, _arg_ackPdu) }
  fn r#acknowledgeLastIncomingCdmaSms<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_smsAck: &'l1 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_10_CdmaSmsAck) -> binder::Result<()> { self.0.r#acknowledgeLastIncomingCdmaSms(_arg_serial, _arg_smsAck) }
  fn r#acknowledgeLastIncomingGsmSms<'a, >(&'a self, _arg_serial: i32, _arg_success: bool, _arg_cause: crate::mangled::_7_android_8_hardware_5_radio_9_messaging_23_SmsAcknowledgeFailCause) -> binder::Result<()> { self.0.r#acknowledgeLastIncomingGsmSms(_arg_serial, _arg_success, _arg_cause) }
  fn r#deleteSmsOnRuim<'a, >(&'a self, _arg_serial: i32, _arg_index: i32) -> binder::Result<()> { self.0.r#deleteSmsOnRuim(_arg_serial, _arg_index) }
  fn r#deleteSmsOnSim<'a, >(&'a self, _arg_serial: i32, _arg_index: i32) -> binder::Result<()> { self.0.r#deleteSmsOnSim(_arg_serial, _arg_index) }
  fn r#getCdmaBroadcastConfig<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#getCdmaBroadcastConfig(_arg_serial) }
  fn r#getGsmBroadcastConfig<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#getGsmBroadcastConfig(_arg_serial) }
  fn r#getSmscAddress<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#getSmscAddress(_arg_serial) }
  fn r#reportSmsMemoryStatus<'a, >(&'a self, _arg_serial: i32, _arg_available: bool) -> binder::Result<()> { self.0.r#reportSmsMemoryStatus(_arg_serial, _arg_available) }
  fn r#responseAcknowledgement<'a, >(&'a self) -> binder::Result<()> { self.0.r#responseAcknowledgement() }
  fn r#sendCdmaSms<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_sms: &'l1 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_14_CdmaSmsMessage) -> binder::Result<()> { self.0.r#sendCdmaSms(_arg_serial, _arg_sms) }
  fn r#sendCdmaSmsExpectMore<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_sms: &'l1 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_14_CdmaSmsMessage) -> binder::Result<()> { self.0.r#sendCdmaSmsExpectMore(_arg_serial, _arg_sms) }
  fn r#sendImsSms<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_message: &'l1 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_ImsSmsMessage) -> binder::Result<()> { self.0.r#sendImsSms(_arg_serial, _arg_message) }
  fn r#sendSms<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_message: &'l1 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_GsmSmsMessage) -> binder::Result<()> { self.0.r#sendSms(_arg_serial, _arg_message) }
  fn r#sendSmsExpectMore<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_message: &'l1 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_GsmSmsMessage) -> binder::Result<()> { self.0.r#sendSmsExpectMore(_arg_serial, _arg_message) }
  fn r#setCdmaBroadcastActivation<'a, >(&'a self, _arg_serial: i32, _arg_activate: bool) -> binder::Result<()> { self.0.r#setCdmaBroadcastActivation(_arg_serial, _arg_activate) }
  fn r#setCdmaBroadcastConfig<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_configInfo: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_9_messaging_26_CdmaBroadcastSmsConfigInfo]) -> binder::Result<()> { self.0.r#setCdmaBroadcastConfig(_arg_serial, _arg_configInfo) }
  fn r#setGsmBroadcastActivation<'a, >(&'a self, _arg_serial: i32, _arg_activate: bool) -> binder::Result<()> { self.0.r#setGsmBroadcastActivation(_arg_serial, _arg_activate) }
  fn r#setGsmBroadcastConfig<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_configInfo: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_9_messaging_25_GsmBroadcastSmsConfigInfo]) -> binder::Result<()> { self.0.r#setGsmBroadcastConfig(_arg_serial, _arg_configInfo) }
  fn r#setResponseFunctions<'a, 'l1, 'l2, >(&'a self, _arg_radioMessagingResponse: &'l1 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_9_messaging_23_IRadioMessagingResponse>, _arg_radioMessagingIndication: &'l2 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_9_messaging_25_IRadioMessagingIndication>) -> binder::Result<()> { self.0.r#setResponseFunctions(_arg_radioMessagingResponse, _arg_radioMessagingIndication) }
  fn r#setSmscAddress<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_smsc: &'l1 str) -> binder::Result<()> { self.0.r#setSmscAddress(_arg_serial, _arg_smsc) }
  fn r#writeSmsToRuim<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_cdmaSms: &'l1 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_16_CdmaSmsWriteArgs) -> binder::Result<()> { self.0.r#writeSmsToRuim(_arg_serial, _arg_cdmaSms) }
  fn r#writeSmsToSim<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_smsWriteArgs: &'l1 crate::mangled::_7_android_8_hardware_5_radio_9_messaging_12_SmsWriteArgs) -> binder::Result<()> { self.0.r#writeSmsToSim(_arg_serial, _arg_smsWriteArgs) }
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> { self.0.r#getInterfaceVersion() }
}
fn on_transact(_aidl_service: &dyn IRadioMessaging, _aidl_code: binder::binder_impl::TransactionCode, _aidl_data: &binder::binder_impl::BorrowedParcel<'_>, _aidl_reply: &mut binder::binder_impl::BorrowedParcel<'_>) -> core::result::Result<(), binder::StatusCode> {
  match _aidl_code {
    transactions::r#acknowledgeIncomingGsmSmsWithPdu => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_success: bool = _aidl_data.read()?;
      let _arg_ackPdu: alloc::string::String = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#acknowledgeIncomingGsmSmsWithPdu(_arg_serial, _arg_success, &_arg_ackPdu);
      Ok(())
    }
    transactions::r#acknowledgeLastIncomingCdmaSms => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_smsAck: crate::mangled::_7_android_8_hardware_5_radio_9_messaging_10_CdmaSmsAck = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#acknowledgeLastIncomingCdmaSms(_arg_serial, &_arg_smsAck);
      Ok(())
    }
    transactions::r#acknowledgeLastIncomingGsmSms => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_success: bool = _aidl_data.read()?;
      let _arg_cause: crate::mangled::_7_android_8_hardware_5_radio_9_messaging_23_SmsAcknowledgeFailCause = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#acknowledgeLastIncomingGsmSms(_arg_serial, _arg_success, _arg_cause);
      Ok(())
    }
    transactions::r#deleteSmsOnRuim => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_index: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#deleteSmsOnRuim(_arg_serial, _arg_index);
      Ok(())
    }
    transactions::r#deleteSmsOnSim => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_index: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#deleteSmsOnSim(_arg_serial, _arg_index);
      Ok(())
    }
    transactions::r#getCdmaBroadcastConfig => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getCdmaBroadcastConfig(_arg_serial);
      Ok(())
    }
    transactions::r#getGsmBroadcastConfig => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getGsmBroadcastConfig(_arg_serial);
      Ok(())
    }
    transactions::r#getSmscAddress => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#getSmscAddress(_arg_serial);
      Ok(())
    }
    transactions::r#reportSmsMemoryStatus => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_available: bool = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#reportSmsMemoryStatus(_arg_serial, _arg_available);
      Ok(())
    }
    transactions::r#responseAcknowledgement => {
      let _aidl_return = _aidl_service.r#responseAcknowledgement();
      Ok(())
    }
    transactions::r#sendCdmaSms => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_sms: crate::mangled::_7_android_8_hardware_5_radio_9_messaging_14_CdmaSmsMessage = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#sendCdmaSms(_arg_serial, &_arg_sms);
      Ok(())
    }
    transactions::r#sendCdmaSmsExpectMore => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_sms: crate::mangled::_7_android_8_hardware_5_radio_9_messaging_14_CdmaSmsMessage = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#sendCdmaSmsExpectMore(_arg_serial, &_arg_sms);
      Ok(())
    }
    transactions::r#sendImsSms => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_message: crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_ImsSmsMessage = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#sendImsSms(_arg_serial, &_arg_message);
      Ok(())
    }
    transactions::r#sendSms => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_message: crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_GsmSmsMessage = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#sendSms(_arg_serial, &_arg_message);
      Ok(())
    }
    transactions::r#sendSmsExpectMore => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_message: crate::mangled::_7_android_8_hardware_5_radio_9_messaging_13_GsmSmsMessage = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#sendSmsExpectMore(_arg_serial, &_arg_message);
      Ok(())
    }
    transactions::r#setCdmaBroadcastActivation => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_activate: bool = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setCdmaBroadcastActivation(_arg_serial, _arg_activate);
      Ok(())
    }
    transactions::r#setCdmaBroadcastConfig => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_configInfo: alloc::vec::Vec<crate::mangled::_7_android_8_hardware_5_radio_9_messaging_26_CdmaBroadcastSmsConfigInfo> = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setCdmaBroadcastConfig(_arg_serial, &_arg_configInfo);
      Ok(())
    }
    transactions::r#setGsmBroadcastActivation => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_activate: bool = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setGsmBroadcastActivation(_arg_serial, _arg_activate);
      Ok(())
    }
    transactions::r#setGsmBroadcastConfig => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_configInfo: alloc::vec::Vec<crate::mangled::_7_android_8_hardware_5_radio_9_messaging_25_GsmBroadcastSmsConfigInfo> = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setGsmBroadcastConfig(_arg_serial, &_arg_configInfo);
      Ok(())
    }
    transactions::r#setResponseFunctions => {
      let _arg_radioMessagingResponse: binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_9_messaging_23_IRadioMessagingResponse> = _aidl_data.read()?;
      let _arg_radioMessagingIndication: binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_9_messaging_25_IRadioMessagingIndication> = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setResponseFunctions(&_arg_radioMessagingResponse, &_arg_radioMessagingIndication);
      Ok(())
    }
    transactions::r#setSmscAddress => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_smsc: alloc::string::String = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#setSmscAddress(_arg_serial, &_arg_smsc);
      Ok(())
    }
    transactions::r#writeSmsToRuim => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_cdmaSms: crate::mangled::_7_android_8_hardware_5_radio_9_messaging_16_CdmaSmsWriteArgs = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#writeSmsToRuim(_arg_serial, &_arg_cdmaSms);
      Ok(())
    }
    transactions::r#writeSmsToSim => {
      let _arg_serial: i32 = _aidl_data.read()?;
      let _arg_smsWriteArgs: crate::mangled::_7_android_8_hardware_5_radio_9_messaging_12_SmsWriteArgs = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#writeSmsToSim(_arg_serial, &_arg_smsWriteArgs);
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
 pub use super::r#IRadioMessaging as _7_android_8_hardware_5_radio_9_messaging_15_IRadioMessaging;
}
