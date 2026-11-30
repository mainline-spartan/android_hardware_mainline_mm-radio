/*
 * This file is auto-generated.  DO NOT MODIFY.
 * Using: /home/vlw/project/mainline/out/host/linux-x86/bin/aidl --lang=rust --structured --stability=vintf --version=3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.data/3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio/3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.config/3 -o /tmp/aidl_v3_android_hardware_radio_data /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.data/3/android/hardware/radio/data/ApnAuthType.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.data/3/android/hardware/radio/data/ApnTypes.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.data/3/android/hardware/radio/data/DataCallFailCause.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.data/3/android/hardware/radio/data/DataProfileInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.data/3/android/hardware/radio/data/DataRequestReason.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.data/3/android/hardware/radio/data/DataThrottlingAction.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.data/3/android/hardware/radio/data/EpsQos.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.data/3/android/hardware/radio/data/IRadioData.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.data/3/android/hardware/radio/data/IRadioDataIndication.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.data/3/android/hardware/radio/data/IRadioDataResponse.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.data/3/android/hardware/radio/data/KeepaliveRequest.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.data/3/android/hardware/radio/data/KeepaliveStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.data/3/android/hardware/radio/data/LinkAddress.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.data/3/android/hardware/radio/data/NrQos.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.data/3/android/hardware/radio/data/OsAppId.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.data/3/android/hardware/radio/data/PcoDataInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.data/3/android/hardware/radio/data/PdpProtocolType.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.data/3/android/hardware/radio/data/PortRange.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.data/3/android/hardware/radio/data/Qos.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.data/3/android/hardware/radio/data/QosBandwidth.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.data/3/android/hardware/radio/data/QosFilter.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.data/3/android/hardware/radio/data/QosFilterIpsecSpi.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.data/3/android/hardware/radio/data/QosFilterIpv6FlowLabel.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.data/3/android/hardware/radio/data/QosFilterTypeOfService.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.data/3/android/hardware/radio/data/QosSession.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.data/3/android/hardware/radio/data/RouteSelectionDescriptor.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.data/3/android/hardware/radio/data/SetupDataCallResult.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.data/3/android/hardware/radio/data/SliceInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.data/3/android/hardware/radio/data/SlicingConfig.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.data/3/android/hardware/radio/data/TrafficDescriptor.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.data/3/android/hardware/radio/data/UrspRule.aidl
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
  IRadioDataIndication["android.hardware.radio.data.IRadioDataIndication"] {
    native: BnRadioDataIndication(on_transact),
    proxy: BpRadioDataIndication {
      cached_version: core::sync::atomic::AtomicI32 = core::sync::atomic::AtomicI32::new(-1)
    },
    async: IRadioDataIndicationAsync(try_into_local_async),
    stability: binder::binder_impl::Stability::Vintf,
  }
}
pub trait IRadioDataIndication: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.data.IRadioDataIndication" }
  fn r#dataCallListChanged<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_dcList: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_4_data_19_SetupDataCallResult]) -> binder::Result<()>;
  fn r#keepaliveStatus<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_status: &'l1 crate::mangled::_7_android_8_hardware_5_radio_4_data_15_KeepaliveStatus) -> binder::Result<()>;
  fn r#pcoData<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_pco: &'l1 crate::mangled::_7_android_8_hardware_5_radio_4_data_11_PcoDataInfo) -> binder::Result<()>;
  fn r#unthrottleApn<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_dataProfileInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_4_data_15_DataProfileInfo) -> binder::Result<()>;
  fn r#slicingConfigChanged<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_slicingConfig: &'l1 crate::mangled::_7_android_8_hardware_5_radio_4_data_13_SlicingConfig) -> binder::Result<()>;
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> {
    Ok(VERSION)
  }
  fn try_as_async_server<'a>(&'a self) -> Option<&'a (dyn IRadioDataIndicationAsyncServer + Send + Sync)> {
    None
  }
}
pub trait IRadioDataIndicationAsync<P>: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.data.IRadioDataIndication" }
  fn r#dataCallListChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_dcList: &'a [crate::mangled::_7_android_8_hardware_5_radio_4_data_19_SetupDataCallResult]) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#keepaliveStatus<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_status: &'a crate::mangled::_7_android_8_hardware_5_radio_4_data_15_KeepaliveStatus) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#pcoData<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_pco: &'a crate::mangled::_7_android_8_hardware_5_radio_4_data_11_PcoDataInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#unthrottleApn<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_dataProfileInfo: &'a crate::mangled::_7_android_8_hardware_5_radio_4_data_15_DataProfileInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#slicingConfigChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_slicingConfig: &'a crate::mangled::_7_android_8_hardware_5_radio_4_data_13_SlicingConfig) -> binder::BoxFuture<'a, binder::Result<()>>;
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::BoxFuture<'a, binder::Result<i32>> {
    Box::pin(async move { Ok(VERSION) })
  }
}
#[::async_trait::async_trait]
pub trait IRadioDataIndicationAsyncServer: binder::Interface + Send {
  fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.data.IRadioDataIndication" }
  async fn r#dataCallListChanged<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_dcList: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_4_data_19_SetupDataCallResult]) -> binder::Result<()>;
  async fn r#keepaliveStatus<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_status: &'l1 crate::mangled::_7_android_8_hardware_5_radio_4_data_15_KeepaliveStatus) -> binder::Result<()>;
  async fn r#pcoData<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_pco: &'l1 crate::mangled::_7_android_8_hardware_5_radio_4_data_11_PcoDataInfo) -> binder::Result<()>;
  async fn r#unthrottleApn<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_dataProfileInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_4_data_15_DataProfileInfo) -> binder::Result<()>;
  async fn r#slicingConfigChanged<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_slicingConfig: &'l1 crate::mangled::_7_android_8_hardware_5_radio_4_data_13_SlicingConfig) -> binder::Result<()>;
}
impl BnRadioDataIndication {
  /// Create a new async binder service.
  pub fn new_async_binder<T, R>(inner: T, rt: R, features: binder::BinderFeatures) -> binder::Strong<dyn IRadioDataIndication>
  where
    T: IRadioDataIndicationAsyncServer + binder::Interface + Send + Sync + 'static,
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
    impl<T, R> IRadioDataIndication for Wrapper<T, R>
    where
      T: IRadioDataIndicationAsyncServer + Send + Sync + 'static,
      R: binder::binder_impl::BinderAsyncRuntime + Send + Sync + 'static,
    {
      fn r#dataCallListChanged<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_dcList: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_4_data_19_SetupDataCallResult]) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#dataCallListChanged(_arg_type, _arg_dcList))
      }
      fn r#keepaliveStatus<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_status: &'l1 crate::mangled::_7_android_8_hardware_5_radio_4_data_15_KeepaliveStatus) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#keepaliveStatus(_arg_type, _arg_status))
      }
      fn r#pcoData<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_pco: &'l1 crate::mangled::_7_android_8_hardware_5_radio_4_data_11_PcoDataInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#pcoData(_arg_type, _arg_pco))
      }
      fn r#unthrottleApn<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_dataProfileInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_4_data_15_DataProfileInfo) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#unthrottleApn(_arg_type, _arg_dataProfileInfo))
      }
      fn r#slicingConfigChanged<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_slicingConfig: &'l1 crate::mangled::_7_android_8_hardware_5_radio_4_data_13_SlicingConfig) -> binder::Result<()> {
        self._rt.block_on(self._inner.r#slicingConfigChanged(_arg_type, _arg_slicingConfig))
      }
      fn try_as_async_server(&self) -> Option<&(dyn IRadioDataIndicationAsyncServer + Send + Sync)> {
        Some(&self._inner)
      }
    }
    let wrapped = Wrapper { _inner: inner, _rt: rt };
    Self::new_binder(wrapped, features)
  }
  pub fn try_into_local_async<P: binder::BinderAsyncPool + 'static>(_native: binder::binder_impl::Binder<Self>) -> Option<binder::Strong<dyn IRadioDataIndicationAsync<P>>> {
    struct Wrapper {
      _native: binder::binder_impl::Binder<BnRadioDataIndication>
    }
    impl binder::Interface for Wrapper {}
    impl<P: binder::BinderAsyncPool> IRadioDataIndicationAsync<P> for Wrapper {
      fn r#dataCallListChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_dcList: &'a [crate::mangled::_7_android_8_hardware_5_radio_4_data_19_SetupDataCallResult]) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#dataCallListChanged(_arg_type, _arg_dcList))
      }
      fn r#keepaliveStatus<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_status: &'a crate::mangled::_7_android_8_hardware_5_radio_4_data_15_KeepaliveStatus) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#keepaliveStatus(_arg_type, _arg_status))
      }
      fn r#pcoData<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_pco: &'a crate::mangled::_7_android_8_hardware_5_radio_4_data_11_PcoDataInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#pcoData(_arg_type, _arg_pco))
      }
      fn r#unthrottleApn<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_dataProfileInfo: &'a crate::mangled::_7_android_8_hardware_5_radio_4_data_15_DataProfileInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#unthrottleApn(_arg_type, _arg_dataProfileInfo))
      }
      fn r#slicingConfigChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_slicingConfig: &'a crate::mangled::_7_android_8_hardware_5_radio_4_data_13_SlicingConfig) -> binder::BoxFuture<'a, binder::Result<()>> {
        Box::pin(self._native.try_as_async_server().unwrap().r#slicingConfigChanged(_arg_type, _arg_slicingConfig))
      }
    }
    if _native.try_as_async_server().is_some() {
      Some(binder::Strong::new(Box::new(Wrapper { _native }) as Box<dyn IRadioDataIndicationAsync<P>>))
    } else {
      None
    }
  }
}
pub mod transactions {
  pub const r#dataCallListChanged: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 0;
  pub const r#keepaliveStatus: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 1;
  pub const r#pcoData: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 2;
  pub const r#unthrottleApn: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 3;
  pub const r#slicingConfigChanged: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 4;
  pub const r#getInterfaceVersion: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 16777214;
}
pub const VERSION: i32 = 3;
impl BpRadioDataIndication {
  fn build_parcel_dataCallListChanged(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_dcList: &[crate::mangled::_7_android_8_hardware_5_radio_4_data_19_SetupDataCallResult]) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_type)?;
    aidl_data.write(_arg_dcList)?;
    Ok(aidl_data)
  }
  fn read_response_dataCallListChanged(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_dcList: &[crate::mangled::_7_android_8_hardware_5_radio_4_data_19_SetupDataCallResult], _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_keepaliveStatus(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_status: &crate::mangled::_7_android_8_hardware_5_radio_4_data_15_KeepaliveStatus) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_type)?;
    aidl_data.write(_arg_status)?;
    Ok(aidl_data)
  }
  fn read_response_keepaliveStatus(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_status: &crate::mangled::_7_android_8_hardware_5_radio_4_data_15_KeepaliveStatus, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_pcoData(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_pco: &crate::mangled::_7_android_8_hardware_5_radio_4_data_11_PcoDataInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_type)?;
    aidl_data.write(_arg_pco)?;
    Ok(aidl_data)
  }
  fn read_response_pcoData(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_pco: &crate::mangled::_7_android_8_hardware_5_radio_4_data_11_PcoDataInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_unthrottleApn(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_dataProfileInfo: &crate::mangled::_7_android_8_hardware_5_radio_4_data_15_DataProfileInfo) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_type)?;
    aidl_data.write(_arg_dataProfileInfo)?;
    Ok(aidl_data)
  }
  fn read_response_unthrottleApn(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_dataProfileInfo: &crate::mangled::_7_android_8_hardware_5_radio_4_data_15_DataProfileInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
    let _aidl_reply = _aidl_reply?;
    Ok(())
  }
  fn build_parcel_slicingConfigChanged(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_slicingConfig: &crate::mangled::_7_android_8_hardware_5_radio_4_data_13_SlicingConfig) -> binder::Result<binder::binder_impl::Parcel> {
    let mut aidl_data = self.binder.prepare_transact()?;
    aidl_data.write(&_arg_type)?;
    aidl_data.write(_arg_slicingConfig)?;
    Ok(aidl_data)
  }
  fn read_response_slicingConfigChanged(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_slicingConfig: &crate::mangled::_7_android_8_hardware_5_radio_4_data_13_SlicingConfig, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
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
impl IRadioDataIndication for BpRadioDataIndication {
  fn r#dataCallListChanged<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_dcList: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_4_data_19_SetupDataCallResult]) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_dataCallListChanged(_arg_type, _arg_dcList)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#dataCallListChanged, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_dataCallListChanged(_arg_type, _arg_dcList, _aidl_reply)
  }
  fn r#keepaliveStatus<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_status: &'l1 crate::mangled::_7_android_8_hardware_5_radio_4_data_15_KeepaliveStatus) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_keepaliveStatus(_arg_type, _arg_status)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#keepaliveStatus, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_keepaliveStatus(_arg_type, _arg_status, _aidl_reply)
  }
  fn r#pcoData<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_pco: &'l1 crate::mangled::_7_android_8_hardware_5_radio_4_data_11_PcoDataInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_pcoData(_arg_type, _arg_pco)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#pcoData, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_pcoData(_arg_type, _arg_pco, _aidl_reply)
  }
  fn r#unthrottleApn<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_dataProfileInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_4_data_15_DataProfileInfo) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_unthrottleApn(_arg_type, _arg_dataProfileInfo)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#unthrottleApn, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_unthrottleApn(_arg_type, _arg_dataProfileInfo, _aidl_reply)
  }
  fn r#slicingConfigChanged<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_slicingConfig: &'l1 crate::mangled::_7_android_8_hardware_5_radio_4_data_13_SlicingConfig) -> binder::Result<()> {
    let _aidl_data = self.build_parcel_slicingConfigChanged(_arg_type, _arg_slicingConfig)?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#slicingConfigChanged, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
    self.read_response_slicingConfigChanged(_arg_type, _arg_slicingConfig, _aidl_reply)
  }
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> {
    let _aidl_version = self.cached_version.load(core::sync::atomic::Ordering::Relaxed);
    if _aidl_version != -1 { return Ok(_aidl_version); }
    let _aidl_data = self.build_parcel_getInterfaceVersion()?;
    let _aidl_reply = self.binder.submit_transact(transactions::r#getInterfaceVersion, _aidl_data, FLAG_PRIVATE_LOCAL);
    self.read_response_getInterfaceVersion(_aidl_reply)
  }
}
impl<P: binder::BinderAsyncPool> IRadioDataIndicationAsync<P> for BpRadioDataIndication {
  fn r#dataCallListChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_dcList: &'a [crate::mangled::_7_android_8_hardware_5_radio_4_data_19_SetupDataCallResult]) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_dataCallListChanged(_arg_type, _arg_dcList) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#dataCallListChanged, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_dataCallListChanged(_arg_type, _arg_dcList, _aidl_reply)
      }
    )
  }
  fn r#keepaliveStatus<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_status: &'a crate::mangled::_7_android_8_hardware_5_radio_4_data_15_KeepaliveStatus) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_keepaliveStatus(_arg_type, _arg_status) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#keepaliveStatus, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_keepaliveStatus(_arg_type, _arg_status, _aidl_reply)
      }
    )
  }
  fn r#pcoData<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_pco: &'a crate::mangled::_7_android_8_hardware_5_radio_4_data_11_PcoDataInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_pcoData(_arg_type, _arg_pco) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#pcoData, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_pcoData(_arg_type, _arg_pco, _aidl_reply)
      }
    )
  }
  fn r#unthrottleApn<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_dataProfileInfo: &'a crate::mangled::_7_android_8_hardware_5_radio_4_data_15_DataProfileInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_unthrottleApn(_arg_type, _arg_dataProfileInfo) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#unthrottleApn, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_unthrottleApn(_arg_type, _arg_dataProfileInfo, _aidl_reply)
      }
    )
  }
  fn r#slicingConfigChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_slicingConfig: &'a crate::mangled::_7_android_8_hardware_5_radio_4_data_13_SlicingConfig) -> binder::BoxFuture<'a, binder::Result<()>> {
    let _aidl_data = match self.build_parcel_slicingConfigChanged(_arg_type, _arg_slicingConfig) {
      Ok(_aidl_data) => _aidl_data,
      Err(err) => return Box::pin(core::future::ready(Err(err))),
    };
    let binder = self.binder.clone();
    P::spawn(
      move || binder.submit_transact(transactions::r#slicingConfigChanged, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
      move |_aidl_reply| async move {
        self.read_response_slicingConfigChanged(_arg_type, _arg_slicingConfig, _aidl_reply)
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
impl IRadioDataIndication for binder::binder_impl::Binder<BnRadioDataIndication> {
  fn r#dataCallListChanged<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_dcList: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_4_data_19_SetupDataCallResult]) -> binder::Result<()> { self.0.r#dataCallListChanged(_arg_type, _arg_dcList) }
  fn r#keepaliveStatus<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_status: &'l1 crate::mangled::_7_android_8_hardware_5_radio_4_data_15_KeepaliveStatus) -> binder::Result<()> { self.0.r#keepaliveStatus(_arg_type, _arg_status) }
  fn r#pcoData<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_pco: &'l1 crate::mangled::_7_android_8_hardware_5_radio_4_data_11_PcoDataInfo) -> binder::Result<()> { self.0.r#pcoData(_arg_type, _arg_pco) }
  fn r#unthrottleApn<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_dataProfileInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_4_data_15_DataProfileInfo) -> binder::Result<()> { self.0.r#unthrottleApn(_arg_type, _arg_dataProfileInfo) }
  fn r#slicingConfigChanged<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_slicingConfig: &'l1 crate::mangled::_7_android_8_hardware_5_radio_4_data_13_SlicingConfig) -> binder::Result<()> { self.0.r#slicingConfigChanged(_arg_type, _arg_slicingConfig) }
  fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> { self.0.r#getInterfaceVersion() }
}
fn on_transact(_aidl_service: &dyn IRadioDataIndication, _aidl_code: binder::binder_impl::TransactionCode, _aidl_data: &binder::binder_impl::BorrowedParcel<'_>, _aidl_reply: &mut binder::binder_impl::BorrowedParcel<'_>) -> core::result::Result<(), binder::StatusCode> {
  match _aidl_code {
    transactions::r#dataCallListChanged => {
      let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
      let _arg_dcList: alloc::vec::Vec<crate::mangled::_7_android_8_hardware_5_radio_4_data_19_SetupDataCallResult> = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#dataCallListChanged(_arg_type, &_arg_dcList);
      Ok(())
    }
    transactions::r#keepaliveStatus => {
      let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
      let _arg_status: crate::mangled::_7_android_8_hardware_5_radio_4_data_15_KeepaliveStatus = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#keepaliveStatus(_arg_type, &_arg_status);
      Ok(())
    }
    transactions::r#pcoData => {
      let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
      let _arg_pco: crate::mangled::_7_android_8_hardware_5_radio_4_data_11_PcoDataInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#pcoData(_arg_type, &_arg_pco);
      Ok(())
    }
    transactions::r#unthrottleApn => {
      let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
      let _arg_dataProfileInfo: crate::mangled::_7_android_8_hardware_5_radio_4_data_15_DataProfileInfo = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#unthrottleApn(_arg_type, &_arg_dataProfileInfo);
      Ok(())
    }
    transactions::r#slicingConfigChanged => {
      let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
      let _arg_slicingConfig: crate::mangled::_7_android_8_hardware_5_radio_4_data_13_SlicingConfig = _aidl_data.read()?;
      let _aidl_return = _aidl_service.r#slicingConfigChanged(_arg_type, &_arg_slicingConfig);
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
 pub use super::r#IRadioDataIndication as _7_android_8_hardware_5_radio_4_data_20_IRadioDataIndication;
}
