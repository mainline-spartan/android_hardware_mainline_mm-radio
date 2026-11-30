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
        pub mod sim {
          pub mod AppStatus {
            /*
             * This file is auto-generated.  DO NOT MODIFY.
             * Using: /home/vlw/project/mainline/out/host/linux-x86/bin/aidl --lang=rust --structured --stability=vintf --version=3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio/3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.config/3 -o /tmp/aidl_v3_android_hardware_radio_sim /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/AppStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CardPowerState.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CardStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/Carrier.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CarrierInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CarrierRestrictions.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CdmaSubscriptionSource.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IccIo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IccIoResult.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/ImsiEncryptionInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSim.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSimIndication.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSimResponse.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PbReceivedStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PersoSubstate.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PhonebookCapacity.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PhonebookRecordInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PinState.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/Plmn.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SelectUiccSub.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SessionInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimApdu.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimLockMultiSimPolicy.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimRefreshResult.aidl
             *
             * DO NOT CHECK THIS FILE INTO A CODE TREE (e.g. git, etc..).
             * ALWAYS GENERATE THIS FILE FROM UPDATED AIDL COMPILER
             * AS A BUILD INTERMEDIATE ONLY. THIS IS NOT SOURCE CODE.
             */
            #![forbid(unsafe_code)]
            #![cfg_attr(rustfmt, rustfmt_skip)]
            use alloc::boxed::Box;
            #[derive(Debug, Clone)]
            pub struct r#AppStatus {
              pub r#appType: i32,
              pub r#appState: i32,
              pub r#persoSubstate: crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_PersoSubstate,
              pub r#aidPtr: alloc::string::String,
              pub r#appLabelPtr: alloc::string::String,
              pub r#pin1Replaced: bool,
              pub r#pin1: crate::mangled::_7_android_8_hardware_5_radio_3_sim_8_PinState,
              pub r#pin2: crate::mangled::_7_android_8_hardware_5_radio_3_sim_8_PinState,
            }
            pub const r#APP_STATE_UNKNOWN: i32 = 0;
            pub const r#APP_STATE_DETECTED: i32 = 1;
            pub const r#APP_STATE_PIN: i32 = 2;
            pub const r#APP_STATE_PUK: i32 = 3;
            pub const r#APP_STATE_SUBSCRIPTION_PERSO: i32 = 4;
            pub const r#APP_STATE_READY: i32 = 5;
            pub const r#APP_TYPE_UNKNOWN: i32 = 0;
            pub const r#APP_TYPE_SIM: i32 = 1;
            pub const r#APP_TYPE_USIM: i32 = 2;
            pub const r#APP_TYPE_RUIM: i32 = 3;
            pub const r#APP_TYPE_CSIM: i32 = 4;
            pub const r#APP_TYPE_ISIM: i32 = 5;
            impl Default for r#AppStatus {
              fn default() -> Self {
                Self {
                  r#appType: 0,
                  r#appState: 0,
                  r#persoSubstate: Default::default(),
                  r#aidPtr: Default::default(),
                  r#appLabelPtr: Default::default(),
                  r#pin1Replaced: false,
                  r#pin1: Default::default(),
                  r#pin2: Default::default(),
                }
              }
            }
            impl binder::Parcelable for r#AppStatus {
              fn write_to_parcel(&self, parcel: &mut binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
                parcel.sized_write(|subparcel| {
                  subparcel.write(&self.r#appType)?;
                  subparcel.write(&self.r#appState)?;
                  subparcel.write(&self.r#persoSubstate)?;
                  subparcel.write(&self.r#aidPtr)?;
                  subparcel.write(&self.r#appLabelPtr)?;
                  subparcel.write(&self.r#pin1Replaced)?;
                  subparcel.write(&self.r#pin1)?;
                  subparcel.write(&self.r#pin2)?;
                  Ok(())
                })
              }
              fn read_from_parcel(&mut self, parcel: &binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
                parcel.sized_read(|subparcel| {
                  if subparcel.has_more_data() {
                    self.r#appType = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#appState = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#persoSubstate = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#aidPtr = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#appLabelPtr = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#pin1Replaced = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#pin1 = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#pin2 = subparcel.read()?;
                  }
                  Ok(())
                })
              }
            }
            binder::impl_serialize_for_parcelable!(r#AppStatus);
            binder::impl_deserialize_for_parcelable!(r#AppStatus);
            impl binder::binder_impl::ParcelableMetadata for r#AppStatus {
              fn get_descriptor() -> &'static str { "android.hardware.radio.sim.AppStatus" }
              fn get_stability(&self) -> binder::binder_impl::Stability { binder::binder_impl::Stability::Vintf }
            }
            pub(crate) mod mangled {
             pub use super::r#AppStatus as _7_android_8_hardware_5_radio_3_sim_9_AppStatus;
            }
          }
          pub mod CardPowerState {
            /*
             * This file is auto-generated.  DO NOT MODIFY.
             * Using: /home/vlw/project/mainline/out/host/linux-x86/bin/aidl --lang=rust --structured --stability=vintf --version=3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio/3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.config/3 -o /tmp/aidl_v3_android_hardware_radio_sim /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/AppStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CardPowerState.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CardStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/Carrier.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CarrierInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CarrierRestrictions.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CdmaSubscriptionSource.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IccIo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IccIoResult.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/ImsiEncryptionInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSim.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSimIndication.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSimResponse.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PbReceivedStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PersoSubstate.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PhonebookCapacity.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PhonebookRecordInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PinState.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/Plmn.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SelectUiccSub.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SessionInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimApdu.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimLockMultiSimPolicy.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimRefreshResult.aidl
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
              r#CardPowerState : [i32; 3] {
                r#POWER_DOWN = 0,
                r#POWER_UP = 1,
                r#POWER_UP_PASS_THROUGH = 2,
              }
            }
            pub(crate) mod mangled {
             pub use super::r#CardPowerState as _7_android_8_hardware_5_radio_3_sim_14_CardPowerState;
            }
          }
          pub mod CardStatus {
            /*
             * This file is auto-generated.  DO NOT MODIFY.
             * Using: /home/vlw/project/mainline/out/host/linux-x86/bin/aidl --lang=rust --structured --stability=vintf --version=3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio/3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.config/3 -o /tmp/aidl_v3_android_hardware_radio_sim /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/AppStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CardPowerState.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CardStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/Carrier.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CarrierInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CarrierRestrictions.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CdmaSubscriptionSource.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IccIo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IccIoResult.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/ImsiEncryptionInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSim.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSimIndication.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSimResponse.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PbReceivedStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PersoSubstate.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PhonebookCapacity.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PhonebookRecordInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PinState.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/Plmn.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SelectUiccSub.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SessionInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimApdu.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimLockMultiSimPolicy.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimRefreshResult.aidl
             *
             * DO NOT CHECK THIS FILE INTO A CODE TREE (e.g. git, etc..).
             * ALWAYS GENERATE THIS FILE FROM UPDATED AIDL COMPILER
             * AS A BUILD INTERMEDIATE ONLY. THIS IS NOT SOURCE CODE.
             */
            #![forbid(unsafe_code)]
            #![cfg_attr(rustfmt, rustfmt_skip)]
            use alloc::boxed::Box;
            #[derive(Debug, Clone)]
            pub struct r#CardStatus {
              pub r#cardState: i32,
              pub r#universalPinState: crate::mangled::_7_android_8_hardware_5_radio_3_sim_8_PinState,
              pub r#gsmUmtsSubscriptionAppIndex: i32,
              pub r#cdmaSubscriptionAppIndex: i32,
              pub r#imsSubscriptionAppIndex: i32,
              pub r#applications: alloc::vec::Vec<crate::mangled::_7_android_8_hardware_5_radio_3_sim_9_AppStatus>,
              pub r#atr: alloc::string::String,
              pub r#iccid: alloc::string::String,
              pub r#eid: alloc::string::String,
              pub r#slotMap: crate::mangled::_7_android_8_hardware_5_radio_6_config_15_SlotPortMapping,
              pub r#supportedMepMode: crate::mangled::_7_android_8_hardware_5_radio_6_config_27_MultipleEnabledProfilesMode,
            }
            pub const r#STATE_ABSENT: i32 = 0;
            pub const r#STATE_PRESENT: i32 = 1;
            pub const r#STATE_ERROR: i32 = 2;
            pub const r#STATE_RESTRICTED: i32 = 3;
            impl Default for r#CardStatus {
              fn default() -> Self {
                Self {
                  r#cardState: 0,
                  r#universalPinState: Default::default(),
                  r#gsmUmtsSubscriptionAppIndex: 0,
                  r#cdmaSubscriptionAppIndex: 0,
                  r#imsSubscriptionAppIndex: 0,
                  r#applications: Default::default(),
                  r#atr: Default::default(),
                  r#iccid: Default::default(),
                  r#eid: Default::default(),
                  r#slotMap: Default::default(),
                  r#supportedMepMode: crate::mangled::_7_android_8_hardware_5_radio_6_config_27_MultipleEnabledProfilesMode::NONE,
                }
              }
            }
            impl binder::Parcelable for r#CardStatus {
              fn write_to_parcel(&self, parcel: &mut binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
                parcel.sized_write(|subparcel| {
                  subparcel.write(&self.r#cardState)?;
                  subparcel.write(&self.r#universalPinState)?;
                  subparcel.write(&self.r#gsmUmtsSubscriptionAppIndex)?;
                  subparcel.write(&self.r#cdmaSubscriptionAppIndex)?;
                  subparcel.write(&self.r#imsSubscriptionAppIndex)?;
                  subparcel.write(&self.r#applications)?;
                  subparcel.write(&self.r#atr)?;
                  subparcel.write(&self.r#iccid)?;
                  subparcel.write(&self.r#eid)?;
                  subparcel.write(&self.r#slotMap)?;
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
                    self.r#universalPinState = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#gsmUmtsSubscriptionAppIndex = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#cdmaSubscriptionAppIndex = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#imsSubscriptionAppIndex = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#applications = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#atr = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#iccid = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#eid = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#slotMap = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#supportedMepMode = subparcel.read()?;
                  }
                  Ok(())
                })
              }
            }
            binder::impl_serialize_for_parcelable!(r#CardStatus);
            binder::impl_deserialize_for_parcelable!(r#CardStatus);
            impl binder::binder_impl::ParcelableMetadata for r#CardStatus {
              fn get_descriptor() -> &'static str { "android.hardware.radio.sim.CardStatus" }
              fn get_stability(&self) -> binder::binder_impl::Stability { binder::binder_impl::Stability::Vintf }
            }
            pub(crate) mod mangled {
             pub use super::r#CardStatus as _7_android_8_hardware_5_radio_3_sim_10_CardStatus;
            }
          }
          pub mod CarrierInfo {
            /*
             * This file is auto-generated.  DO NOT MODIFY.
             * Using: /home/vlw/project/mainline/out/host/linux-x86/bin/aidl --lang=rust --structured --stability=vintf --version=3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio/3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.config/3 -o /tmp/aidl_v3_android_hardware_radio_sim /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/AppStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CardPowerState.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CardStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/Carrier.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CarrierInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CarrierRestrictions.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CdmaSubscriptionSource.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IccIo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IccIoResult.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/ImsiEncryptionInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSim.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSimIndication.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSimResponse.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PbReceivedStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PersoSubstate.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PhonebookCapacity.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PhonebookRecordInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PinState.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/Plmn.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SelectUiccSub.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SessionInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimApdu.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimLockMultiSimPolicy.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimRefreshResult.aidl
             *
             * DO NOT CHECK THIS FILE INTO A CODE TREE (e.g. git, etc..).
             * ALWAYS GENERATE THIS FILE FROM UPDATED AIDL COMPILER
             * AS A BUILD INTERMEDIATE ONLY. THIS IS NOT SOURCE CODE.
             */
            #![forbid(unsafe_code)]
            #![cfg_attr(rustfmt, rustfmt_skip)]
            use alloc::boxed::Box;
            #[derive(Debug, Clone)]
            pub struct r#CarrierInfo {
              pub r#mcc: alloc::string::String,
              pub r#mnc: alloc::string::String,
              pub r#spn: Option<alloc::string::String>,
              pub r#gid1: Option<alloc::string::String>,
              pub r#gid2: Option<alloc::string::String>,
              pub r#imsiPrefix: Option<alloc::string::String>,
              pub r#ehplmn: Option<alloc::vec::Vec<Option<crate::mangled::_7_android_8_hardware_5_radio_3_sim_4_Plmn>>>,
              pub r#iccid: Option<alloc::string::String>,
              pub r#impi: Option<alloc::string::String>,
            }
            impl Default for r#CarrierInfo {
              fn default() -> Self {
                Self {
                  r#mcc: Default::default(),
                  r#mnc: Default::default(),
                  r#spn: Default::default(),
                  r#gid1: Default::default(),
                  r#gid2: Default::default(),
                  r#imsiPrefix: Default::default(),
                  r#ehplmn: Default::default(),
                  r#iccid: Default::default(),
                  r#impi: Default::default(),
                }
              }
            }
            impl binder::Parcelable for r#CarrierInfo {
              fn write_to_parcel(&self, parcel: &mut binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
                parcel.sized_write(|subparcel| {
                  subparcel.write(&self.r#mcc)?;
                  subparcel.write(&self.r#mnc)?;
                  subparcel.write(&self.r#spn)?;
                  subparcel.write(&self.r#gid1)?;
                  subparcel.write(&self.r#gid2)?;
                  subparcel.write(&self.r#imsiPrefix)?;
                  subparcel.write(&self.r#ehplmn)?;
                  subparcel.write(&self.r#iccid)?;
                  subparcel.write(&self.r#impi)?;
                  Ok(())
                })
              }
              fn read_from_parcel(&mut self, parcel: &binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
                parcel.sized_read(|subparcel| {
                  if subparcel.has_more_data() {
                    self.r#mcc = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#mnc = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#spn = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#gid1 = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#gid2 = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#imsiPrefix = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#ehplmn = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#iccid = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#impi = subparcel.read()?;
                  }
                  Ok(())
                })
              }
            }
            binder::impl_serialize_for_parcelable!(r#CarrierInfo);
            binder::impl_deserialize_for_parcelable!(r#CarrierInfo);
            impl binder::binder_impl::ParcelableMetadata for r#CarrierInfo {
              fn get_descriptor() -> &'static str { "android.hardware.radio.sim.CarrierInfo" }
              fn get_stability(&self) -> binder::binder_impl::Stability { binder::binder_impl::Stability::Vintf }
            }
            pub(crate) mod mangled {
             pub use super::r#CarrierInfo as _7_android_8_hardware_5_radio_3_sim_11_CarrierInfo;
            }
          }
          pub mod CarrierRestrictions {
            /*
             * This file is auto-generated.  DO NOT MODIFY.
             * Using: /home/vlw/project/mainline/out/host/linux-x86/bin/aidl --lang=rust --structured --stability=vintf --version=3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio/3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.config/3 -o /tmp/aidl_v3_android_hardware_radio_sim /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/AppStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CardPowerState.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CardStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/Carrier.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CarrierInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CarrierRestrictions.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CdmaSubscriptionSource.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IccIo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IccIoResult.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/ImsiEncryptionInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSim.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSimIndication.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSimResponse.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PbReceivedStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PersoSubstate.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PhonebookCapacity.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PhonebookRecordInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PinState.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/Plmn.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SelectUiccSub.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SessionInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimApdu.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimLockMultiSimPolicy.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimRefreshResult.aidl
             *
             * DO NOT CHECK THIS FILE INTO A CODE TREE (e.g. git, etc..).
             * ALWAYS GENERATE THIS FILE FROM UPDATED AIDL COMPILER
             * AS A BUILD INTERMEDIATE ONLY. THIS IS NOT SOURCE CODE.
             */
            #![forbid(unsafe_code)]
            #![cfg_attr(rustfmt, rustfmt_skip)]
            use alloc::boxed::Box;
            #[derive(Debug, Clone)]
            pub struct r#CarrierRestrictions {
              #[deprecated = "use @List<CarrierInfo> allowedCarrierInfoList"]
              pub r#allowedCarriers: alloc::vec::Vec<crate::mangled::_7_android_8_hardware_5_radio_3_sim_7_Carrier>,
              #[deprecated = "use @List<CarrierInfo> excludedCarrierInfoList"]
              pub r#excludedCarriers: alloc::vec::Vec<crate::mangled::_7_android_8_hardware_5_radio_3_sim_7_Carrier>,
              pub r#allowedCarriersPrioritized: bool,
              pub r#status: crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_CarrierRestrictions_24_CarrierRestrictionStatus,
              pub r#allowedCarrierInfoList: alloc::vec::Vec<crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_CarrierInfo>,
              pub r#excludedCarrierInfoList: alloc::vec::Vec<crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_CarrierInfo>,
            }
            impl Default for r#CarrierRestrictions {
              fn default() -> Self {
                Self {
                  r#allowedCarriers: Default::default(),
                  r#excludedCarriers: Default::default(),
                  r#allowedCarriersPrioritized: false,
                  r#status: Default::default(),
                  r#allowedCarrierInfoList: alloc::vec![],
                  r#excludedCarrierInfoList: alloc::vec![],
                }
              }
            }
            impl binder::Parcelable for r#CarrierRestrictions {
              fn write_to_parcel(&self, parcel: &mut binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
                parcel.sized_write(|subparcel| {
                  subparcel.write(&self.r#allowedCarriers)?;
                  subparcel.write(&self.r#excludedCarriers)?;
                  subparcel.write(&self.r#allowedCarriersPrioritized)?;
                  subparcel.write(&self.r#status)?;
                  subparcel.write(&self.r#allowedCarrierInfoList)?;
                  subparcel.write(&self.r#excludedCarrierInfoList)?;
                  Ok(())
                })
              }
              fn read_from_parcel(&mut self, parcel: &binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
                parcel.sized_read(|subparcel| {
                  if subparcel.has_more_data() {
                    self.r#allowedCarriers = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#excludedCarriers = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#allowedCarriersPrioritized = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#status = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#allowedCarrierInfoList = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#excludedCarrierInfoList = subparcel.read()?;
                  }
                  Ok(())
                })
              }
            }
            binder::impl_serialize_for_parcelable!(r#CarrierRestrictions);
            binder::impl_deserialize_for_parcelable!(r#CarrierRestrictions);
            impl binder::binder_impl::ParcelableMetadata for r#CarrierRestrictions {
              fn get_descriptor() -> &'static str { "android.hardware.radio.sim.CarrierRestrictions" }
              fn get_stability(&self) -> binder::binder_impl::Stability { binder::binder_impl::Stability::Vintf }
            }
            pub mod r#CarrierRestrictionStatus {
              #![allow(non_upper_case_globals)]
              use binder::declare_binder_enum;
              declare_binder_enum! {
                #[repr(align(4))]
                r#CarrierRestrictionStatus : [i32; 3] {
                  r#UNKNOWN = 0,
                  r#NOT_RESTRICTED = 1,
                  r#RESTRICTED = 2,
                }
              }
            }
            pub(crate) mod mangled {
             pub use super::r#CarrierRestrictions as _7_android_8_hardware_5_radio_3_sim_19_CarrierRestrictions;
             pub use super::r#CarrierRestrictionStatus::r#CarrierRestrictionStatus as _7_android_8_hardware_5_radio_3_sim_19_CarrierRestrictions_24_CarrierRestrictionStatus;
            }
          }
          pub mod Carrier {
            /*
             * This file is auto-generated.  DO NOT MODIFY.
             * Using: /home/vlw/project/mainline/out/host/linux-x86/bin/aidl --lang=rust --structured --stability=vintf --version=3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio/3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.config/3 -o /tmp/aidl_v3_android_hardware_radio_sim /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/AppStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CardPowerState.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CardStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/Carrier.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CarrierInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CarrierRestrictions.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CdmaSubscriptionSource.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IccIo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IccIoResult.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/ImsiEncryptionInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSim.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSimIndication.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSimResponse.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PbReceivedStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PersoSubstate.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PhonebookCapacity.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PhonebookRecordInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PinState.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/Plmn.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SelectUiccSub.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SessionInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimApdu.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimLockMultiSimPolicy.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimRefreshResult.aidl
             *
             * DO NOT CHECK THIS FILE INTO A CODE TREE (e.g. git, etc..).
             * ALWAYS GENERATE THIS FILE FROM UPDATED AIDL COMPILER
             * AS A BUILD INTERMEDIATE ONLY. THIS IS NOT SOURCE CODE.
             */
            #![forbid(unsafe_code)]
            #![cfg_attr(rustfmt, rustfmt_skip)]
            use alloc::boxed::Box;
            #[derive(Debug, Clone)]
            pub struct r#Carrier {
              pub r#mcc: alloc::string::String,
              pub r#mnc: alloc::string::String,
              pub r#matchType: i32,
              pub r#matchData: alloc::string::String,
            }
            pub const r#MATCH_TYPE_ALL: i32 = 0;
            pub const r#MATCH_TYPE_SPN: i32 = 1;
            pub const r#MATCH_TYPE_IMSI_PREFIX: i32 = 2;
            pub const r#MATCH_TYPE_GID1: i32 = 3;
            pub const r#MATCH_TYPE_GID2: i32 = 4;
            impl Default for r#Carrier {
              fn default() -> Self {
                Self {
                  r#mcc: Default::default(),
                  r#mnc: Default::default(),
                  r#matchType: 0,
                  r#matchData: Default::default(),
                }
              }
            }
            impl binder::Parcelable for r#Carrier {
              fn write_to_parcel(&self, parcel: &mut binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
                parcel.sized_write(|subparcel| {
                  subparcel.write(&self.r#mcc)?;
                  subparcel.write(&self.r#mnc)?;
                  subparcel.write(&self.r#matchType)?;
                  subparcel.write(&self.r#matchData)?;
                  Ok(())
                })
              }
              fn read_from_parcel(&mut self, parcel: &binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
                parcel.sized_read(|subparcel| {
                  if subparcel.has_more_data() {
                    self.r#mcc = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#mnc = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#matchType = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#matchData = subparcel.read()?;
                  }
                  Ok(())
                })
              }
            }
            binder::impl_serialize_for_parcelable!(r#Carrier);
            binder::impl_deserialize_for_parcelable!(r#Carrier);
            impl binder::binder_impl::ParcelableMetadata for r#Carrier {
              fn get_descriptor() -> &'static str { "android.hardware.radio.sim.Carrier" }
              fn get_stability(&self) -> binder::binder_impl::Stability { binder::binder_impl::Stability::Vintf }
            }
            pub(crate) mod mangled {
             pub use super::r#Carrier as _7_android_8_hardware_5_radio_3_sim_7_Carrier;
            }
          }
          pub mod CdmaSubscriptionSource {
            /*
             * This file is auto-generated.  DO NOT MODIFY.
             * Using: /home/vlw/project/mainline/out/host/linux-x86/bin/aidl --lang=rust --structured --stability=vintf --version=3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio/3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.config/3 -o /tmp/aidl_v3_android_hardware_radio_sim /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/AppStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CardPowerState.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CardStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/Carrier.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CarrierInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CarrierRestrictions.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CdmaSubscriptionSource.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IccIo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IccIoResult.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/ImsiEncryptionInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSim.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSimIndication.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSimResponse.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PbReceivedStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PersoSubstate.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PhonebookCapacity.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PhonebookRecordInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PinState.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/Plmn.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SelectUiccSub.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SessionInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimApdu.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimLockMultiSimPolicy.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimRefreshResult.aidl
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
              r#CdmaSubscriptionSource : [i32; 2] {
                r#RUIM_SIM = 0,
                r#NV = 1,
              }
            }
            pub(crate) mod mangled {
             pub use super::r#CdmaSubscriptionSource as _7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource;
            }
          }
          pub mod IccIoResult {
            /*
             * This file is auto-generated.  DO NOT MODIFY.
             * Using: /home/vlw/project/mainline/out/host/linux-x86/bin/aidl --lang=rust --structured --stability=vintf --version=3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio/3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.config/3 -o /tmp/aidl_v3_android_hardware_radio_sim /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/AppStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CardPowerState.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CardStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/Carrier.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CarrierInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CarrierRestrictions.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CdmaSubscriptionSource.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IccIo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IccIoResult.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/ImsiEncryptionInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSim.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSimIndication.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSimResponse.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PbReceivedStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PersoSubstate.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PhonebookCapacity.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PhonebookRecordInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PinState.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/Plmn.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SelectUiccSub.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SessionInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimApdu.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimLockMultiSimPolicy.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimRefreshResult.aidl
             *
             * DO NOT CHECK THIS FILE INTO A CODE TREE (e.g. git, etc..).
             * ALWAYS GENERATE THIS FILE FROM UPDATED AIDL COMPILER
             * AS A BUILD INTERMEDIATE ONLY. THIS IS NOT SOURCE CODE.
             */
            #![forbid(unsafe_code)]
            #![cfg_attr(rustfmt, rustfmt_skip)]
            use alloc::boxed::Box;
            #[derive(Debug, Clone)]
            pub struct r#IccIoResult {
              pub r#sw1: i32,
              pub r#sw2: i32,
              pub r#simResponse: alloc::string::String,
            }
            impl Default for r#IccIoResult {
              fn default() -> Self {
                Self {
                  r#sw1: 0,
                  r#sw2: 0,
                  r#simResponse: Default::default(),
                }
              }
            }
            impl binder::Parcelable for r#IccIoResult {
              fn write_to_parcel(&self, parcel: &mut binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
                parcel.sized_write(|subparcel| {
                  subparcel.write(&self.r#sw1)?;
                  subparcel.write(&self.r#sw2)?;
                  subparcel.write(&self.r#simResponse)?;
                  Ok(())
                })
              }
              fn read_from_parcel(&mut self, parcel: &binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
                parcel.sized_read(|subparcel| {
                  if subparcel.has_more_data() {
                    self.r#sw1 = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#sw2 = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#simResponse = subparcel.read()?;
                  }
                  Ok(())
                })
              }
            }
            binder::impl_serialize_for_parcelable!(r#IccIoResult);
            binder::impl_deserialize_for_parcelable!(r#IccIoResult);
            impl binder::binder_impl::ParcelableMetadata for r#IccIoResult {
              fn get_descriptor() -> &'static str { "android.hardware.radio.sim.IccIoResult" }
              fn get_stability(&self) -> binder::binder_impl::Stability { binder::binder_impl::Stability::Vintf }
            }
            pub(crate) mod mangled {
             pub use super::r#IccIoResult as _7_android_8_hardware_5_radio_3_sim_11_IccIoResult;
            }
          }
          pub mod IccIo {
            /*
             * This file is auto-generated.  DO NOT MODIFY.
             * Using: /home/vlw/project/mainline/out/host/linux-x86/bin/aidl --lang=rust --structured --stability=vintf --version=3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio/3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.config/3 -o /tmp/aidl_v3_android_hardware_radio_sim /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/AppStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CardPowerState.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CardStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/Carrier.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CarrierInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CarrierRestrictions.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CdmaSubscriptionSource.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IccIo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IccIoResult.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/ImsiEncryptionInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSim.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSimIndication.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSimResponse.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PbReceivedStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PersoSubstate.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PhonebookCapacity.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PhonebookRecordInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PinState.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/Plmn.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SelectUiccSub.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SessionInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimApdu.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimLockMultiSimPolicy.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimRefreshResult.aidl
             *
             * DO NOT CHECK THIS FILE INTO A CODE TREE (e.g. git, etc..).
             * ALWAYS GENERATE THIS FILE FROM UPDATED AIDL COMPILER
             * AS A BUILD INTERMEDIATE ONLY. THIS IS NOT SOURCE CODE.
             */
            #![forbid(unsafe_code)]
            #![cfg_attr(rustfmt, rustfmt_skip)]
            use alloc::boxed::Box;
            #[derive(Debug, Clone)]
            pub struct r#IccIo {
              pub r#command: i32,
              pub r#fileId: i32,
              pub r#path: alloc::string::String,
              pub r#p1: i32,
              pub r#p2: i32,
              pub r#p3: i32,
              pub r#data: alloc::string::String,
              pub r#pin2: alloc::string::String,
              pub r#aid: alloc::string::String,
            }
            impl Default for r#IccIo {
              fn default() -> Self {
                Self {
                  r#command: 0,
                  r#fileId: 0,
                  r#path: Default::default(),
                  r#p1: 0,
                  r#p2: 0,
                  r#p3: 0,
                  r#data: Default::default(),
                  r#pin2: Default::default(),
                  r#aid: Default::default(),
                }
              }
            }
            impl binder::Parcelable for r#IccIo {
              fn write_to_parcel(&self, parcel: &mut binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
                parcel.sized_write(|subparcel| {
                  subparcel.write(&self.r#command)?;
                  subparcel.write(&self.r#fileId)?;
                  subparcel.write(&self.r#path)?;
                  subparcel.write(&self.r#p1)?;
                  subparcel.write(&self.r#p2)?;
                  subparcel.write(&self.r#p3)?;
                  subparcel.write(&self.r#data)?;
                  subparcel.write(&self.r#pin2)?;
                  subparcel.write(&self.r#aid)?;
                  Ok(())
                })
              }
              fn read_from_parcel(&mut self, parcel: &binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
                parcel.sized_read(|subparcel| {
                  if subparcel.has_more_data() {
                    self.r#command = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#fileId = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#path = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#p1 = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#p2 = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#p3 = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#data = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#pin2 = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#aid = subparcel.read()?;
                  }
                  Ok(())
                })
              }
            }
            binder::impl_serialize_for_parcelable!(r#IccIo);
            binder::impl_deserialize_for_parcelable!(r#IccIo);
            impl binder::binder_impl::ParcelableMetadata for r#IccIo {
              fn get_descriptor() -> &'static str { "android.hardware.radio.sim.IccIo" }
              fn get_stability(&self) -> binder::binder_impl::Stability { binder::binder_impl::Stability::Vintf }
            }
            pub(crate) mod mangled {
             pub use super::r#IccIo as _7_android_8_hardware_5_radio_3_sim_5_IccIo;
            }
          }
          pub mod ImsiEncryptionInfo {
            /*
             * This file is auto-generated.  DO NOT MODIFY.
             * Using: /home/vlw/project/mainline/out/host/linux-x86/bin/aidl --lang=rust --structured --stability=vintf --version=3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio/3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.config/3 -o /tmp/aidl_v3_android_hardware_radio_sim /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/AppStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CardPowerState.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CardStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/Carrier.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CarrierInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CarrierRestrictions.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CdmaSubscriptionSource.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IccIo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IccIoResult.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/ImsiEncryptionInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSim.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSimIndication.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSimResponse.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PbReceivedStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PersoSubstate.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PhonebookCapacity.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PhonebookRecordInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PinState.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/Plmn.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SelectUiccSub.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SessionInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimApdu.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimLockMultiSimPolicy.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimRefreshResult.aidl
             *
             * DO NOT CHECK THIS FILE INTO A CODE TREE (e.g. git, etc..).
             * ALWAYS GENERATE THIS FILE FROM UPDATED AIDL COMPILER
             * AS A BUILD INTERMEDIATE ONLY. THIS IS NOT SOURCE CODE.
             */
            #![forbid(unsafe_code)]
            #![cfg_attr(rustfmt, rustfmt_skip)]
            use alloc::boxed::Box;
            #[derive(Debug, Clone)]
            pub struct r#ImsiEncryptionInfo {
              pub r#mcc: alloc::string::String,
              pub r#mnc: alloc::string::String,
              pub r#carrierKey: alloc::vec::Vec<u8>,
              pub r#keyIdentifier: alloc::string::String,
              pub r#expirationTime: i64,
              pub r#keyType: i8,
            }
            pub const r#PUBLIC_KEY_TYPE_EPDG: i8 = 1;
            pub const r#PUBLIC_KEY_TYPE_WLAN: i8 = 2;
            impl Default for r#ImsiEncryptionInfo {
              fn default() -> Self {
                Self {
                  r#mcc: Default::default(),
                  r#mnc: Default::default(),
                  r#carrierKey: Default::default(),
                  r#keyIdentifier: Default::default(),
                  r#expirationTime: 0,
                  r#keyType: 0,
                }
              }
            }
            impl binder::Parcelable for r#ImsiEncryptionInfo {
              fn write_to_parcel(&self, parcel: &mut binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
                parcel.sized_write(|subparcel| {
                  subparcel.write(&self.r#mcc)?;
                  subparcel.write(&self.r#mnc)?;
                  subparcel.write(&self.r#carrierKey)?;
                  subparcel.write(&self.r#keyIdentifier)?;
                  subparcel.write(&self.r#expirationTime)?;
                  subparcel.write(&self.r#keyType)?;
                  Ok(())
                })
              }
              fn read_from_parcel(&mut self, parcel: &binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
                parcel.sized_read(|subparcel| {
                  if subparcel.has_more_data() {
                    self.r#mcc = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#mnc = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#carrierKey = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#keyIdentifier = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#expirationTime = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#keyType = subparcel.read()?;
                  }
                  Ok(())
                })
              }
            }
            binder::impl_serialize_for_parcelable!(r#ImsiEncryptionInfo);
            binder::impl_deserialize_for_parcelable!(r#ImsiEncryptionInfo);
            impl binder::binder_impl::ParcelableMetadata for r#ImsiEncryptionInfo {
              fn get_descriptor() -> &'static str { "android.hardware.radio.sim.ImsiEncryptionInfo" }
              fn get_stability(&self) -> binder::binder_impl::Stability { binder::binder_impl::Stability::Vintf }
            }
            pub(crate) mod mangled {
             pub use super::r#ImsiEncryptionInfo as _7_android_8_hardware_5_radio_3_sim_18_ImsiEncryptionInfo;
            }
          }
          pub mod IRadioSimIndication {
            /*
             * This file is auto-generated.  DO NOT MODIFY.
             * Using: /home/vlw/project/mainline/out/host/linux-x86/bin/aidl --lang=rust --structured --stability=vintf --version=3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio/3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.config/3 -o /tmp/aidl_v3_android_hardware_radio_sim /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/AppStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CardPowerState.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CardStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/Carrier.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CarrierInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CarrierRestrictions.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CdmaSubscriptionSource.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IccIo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IccIoResult.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/ImsiEncryptionInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSim.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSimIndication.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSimResponse.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PbReceivedStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PersoSubstate.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PhonebookCapacity.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PhonebookRecordInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PinState.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/Plmn.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SelectUiccSub.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SessionInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimApdu.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimLockMultiSimPolicy.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimRefreshResult.aidl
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
              IRadioSimIndication["android.hardware.radio.sim.IRadioSimIndication"] {
                native: BnRadioSimIndication(on_transact),
                proxy: BpRadioSimIndication {
                  cached_version: core::sync::atomic::AtomicI32 = core::sync::atomic::AtomicI32::new(-1)
                },
                async: IRadioSimIndicationAsync(try_into_local_async),
                stability: binder::binder_impl::Stability::Vintf,
              }
            }
            pub trait IRadioSimIndication: binder::Interface + Send {
              fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.sim.IRadioSimIndication" }
              fn r#carrierInfoForImsiEncryption<'a, >(&'a self, _arg_info: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()>;
              fn r#cdmaSubscriptionSourceChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cdmaSource: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource) -> binder::Result<()>;
              fn r#simPhonebookChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()>;
              fn r#simPhonebookRecordsReceived<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_status: crate::mangled::_7_android_8_hardware_5_radio_3_sim_16_PbReceivedStatus, _arg_records: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_PhonebookRecordInfo]) -> binder::Result<()>;
              fn r#simRefresh<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_refreshResult: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_16_SimRefreshResult) -> binder::Result<()>;
              fn r#simStatusChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()>;
              fn r#stkEventNotify<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cmd: &'l1 str) -> binder::Result<()>;
              fn r#stkProactiveCommand<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cmd: &'l1 str) -> binder::Result<()>;
              fn r#stkSessionEnd<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()>;
              fn r#subscriptionStatusChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_activate: bool) -> binder::Result<()>;
              fn r#uiccApplicationsEnablementChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_enabled: bool) -> binder::Result<()>;
              fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> {
                Ok(VERSION)
              }
              fn try_as_async_server<'a>(&'a self) -> Option<&'a (dyn IRadioSimIndicationAsyncServer + Send + Sync)> {
                None
              }
            }
            pub trait IRadioSimIndicationAsync<P>: binder::Interface + Send {
              fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.sim.IRadioSimIndication" }
              fn r#carrierInfoForImsiEncryption<'a, >(&'a self, _arg_info: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#cdmaSubscriptionSourceChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cdmaSource: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#simPhonebookChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#simPhonebookRecordsReceived<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_status: crate::mangled::_7_android_8_hardware_5_radio_3_sim_16_PbReceivedStatus, _arg_records: &'a [crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_PhonebookRecordInfo]) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#simRefresh<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_refreshResult: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_16_SimRefreshResult) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#simStatusChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#stkEventNotify<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cmd: &'a str) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#stkProactiveCommand<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cmd: &'a str) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#stkSessionEnd<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#subscriptionStatusChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_activate: bool) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#uiccApplicationsEnablementChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_enabled: bool) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#getInterfaceVersion<'a, >(&'a self) -> binder::BoxFuture<'a, binder::Result<i32>> {
                Box::pin(async move { Ok(VERSION) })
              }
            }
            #[::async_trait::async_trait]
            pub trait IRadioSimIndicationAsyncServer: binder::Interface + Send {
              fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.sim.IRadioSimIndication" }
              async fn r#carrierInfoForImsiEncryption<'a, >(&'a self, _arg_info: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()>;
              async fn r#cdmaSubscriptionSourceChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cdmaSource: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource) -> binder::Result<()>;
              async fn r#simPhonebookChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()>;
              async fn r#simPhonebookRecordsReceived<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_status: crate::mangled::_7_android_8_hardware_5_radio_3_sim_16_PbReceivedStatus, _arg_records: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_PhonebookRecordInfo]) -> binder::Result<()>;
              async fn r#simRefresh<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_refreshResult: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_16_SimRefreshResult) -> binder::Result<()>;
              async fn r#simStatusChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()>;
              async fn r#stkEventNotify<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cmd: &'l1 str) -> binder::Result<()>;
              async fn r#stkProactiveCommand<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cmd: &'l1 str) -> binder::Result<()>;
              async fn r#stkSessionEnd<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()>;
              async fn r#subscriptionStatusChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_activate: bool) -> binder::Result<()>;
              async fn r#uiccApplicationsEnablementChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_enabled: bool) -> binder::Result<()>;
            }
            impl BnRadioSimIndication {
              /// Create a new async binder service.
              pub fn new_async_binder<T, R>(inner: T, rt: R, features: binder::BinderFeatures) -> binder::Strong<dyn IRadioSimIndication>
              where
                T: IRadioSimIndicationAsyncServer + binder::Interface + Send + Sync + 'static,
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
                impl<T, R> IRadioSimIndication for Wrapper<T, R>
                where
                  T: IRadioSimIndicationAsyncServer + Send + Sync + 'static,
                  R: binder::binder_impl::BinderAsyncRuntime + Send + Sync + 'static,
                {
                  fn r#carrierInfoForImsiEncryption<'a, >(&'a self, _arg_info: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#carrierInfoForImsiEncryption(_arg_info))
                  }
                  fn r#cdmaSubscriptionSourceChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cdmaSource: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#cdmaSubscriptionSourceChanged(_arg_type, _arg_cdmaSource))
                  }
                  fn r#simPhonebookChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#simPhonebookChanged(_arg_type))
                  }
                  fn r#simPhonebookRecordsReceived<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_status: crate::mangled::_7_android_8_hardware_5_radio_3_sim_16_PbReceivedStatus, _arg_records: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_PhonebookRecordInfo]) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#simPhonebookRecordsReceived(_arg_type, _arg_status, _arg_records))
                  }
                  fn r#simRefresh<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_refreshResult: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_16_SimRefreshResult) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#simRefresh(_arg_type, _arg_refreshResult))
                  }
                  fn r#simStatusChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#simStatusChanged(_arg_type))
                  }
                  fn r#stkEventNotify<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cmd: &'l1 str) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#stkEventNotify(_arg_type, _arg_cmd))
                  }
                  fn r#stkProactiveCommand<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cmd: &'l1 str) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#stkProactiveCommand(_arg_type, _arg_cmd))
                  }
                  fn r#stkSessionEnd<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#stkSessionEnd(_arg_type))
                  }
                  fn r#subscriptionStatusChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_activate: bool) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#subscriptionStatusChanged(_arg_type, _arg_activate))
                  }
                  fn r#uiccApplicationsEnablementChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_enabled: bool) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#uiccApplicationsEnablementChanged(_arg_type, _arg_enabled))
                  }
                  fn try_as_async_server(&self) -> Option<&(dyn IRadioSimIndicationAsyncServer + Send + Sync)> {
                    Some(&self._inner)
                  }
                }
                let wrapped = Wrapper { _inner: inner, _rt: rt };
                Self::new_binder(wrapped, features)
              }
              pub fn try_into_local_async<P: binder::BinderAsyncPool + 'static>(_native: binder::binder_impl::Binder<Self>) -> Option<binder::Strong<dyn IRadioSimIndicationAsync<P>>> {
                struct Wrapper {
                  _native: binder::binder_impl::Binder<BnRadioSimIndication>
                }
                impl binder::Interface for Wrapper {}
                impl<P: binder::BinderAsyncPool> IRadioSimIndicationAsync<P> for Wrapper {
                  fn r#carrierInfoForImsiEncryption<'a, >(&'a self, _arg_info: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#carrierInfoForImsiEncryption(_arg_info))
                  }
                  fn r#cdmaSubscriptionSourceChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cdmaSource: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#cdmaSubscriptionSourceChanged(_arg_type, _arg_cdmaSource))
                  }
                  fn r#simPhonebookChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#simPhonebookChanged(_arg_type))
                  }
                  fn r#simPhonebookRecordsReceived<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_status: crate::mangled::_7_android_8_hardware_5_radio_3_sim_16_PbReceivedStatus, _arg_records: &'a [crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_PhonebookRecordInfo]) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#simPhonebookRecordsReceived(_arg_type, _arg_status, _arg_records))
                  }
                  fn r#simRefresh<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_refreshResult: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_16_SimRefreshResult) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#simRefresh(_arg_type, _arg_refreshResult))
                  }
                  fn r#simStatusChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#simStatusChanged(_arg_type))
                  }
                  fn r#stkEventNotify<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cmd: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#stkEventNotify(_arg_type, _arg_cmd))
                  }
                  fn r#stkProactiveCommand<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cmd: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#stkProactiveCommand(_arg_type, _arg_cmd))
                  }
                  fn r#stkSessionEnd<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#stkSessionEnd(_arg_type))
                  }
                  fn r#subscriptionStatusChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_activate: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#subscriptionStatusChanged(_arg_type, _arg_activate))
                  }
                  fn r#uiccApplicationsEnablementChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_enabled: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#uiccApplicationsEnablementChanged(_arg_type, _arg_enabled))
                  }
                }
                if _native.try_as_async_server().is_some() {
                  Some(binder::Strong::new(Box::new(Wrapper { _native }) as Box<dyn IRadioSimIndicationAsync<P>>))
                } else {
                  None
                }
              }
            }
            pub mod transactions {
              pub const r#carrierInfoForImsiEncryption: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 0;
              pub const r#cdmaSubscriptionSourceChanged: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 1;
              pub const r#simPhonebookChanged: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 2;
              pub const r#simPhonebookRecordsReceived: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 3;
              pub const r#simRefresh: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 4;
              pub const r#simStatusChanged: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 5;
              pub const r#stkEventNotify: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 6;
              pub const r#stkProactiveCommand: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 7;
              pub const r#stkSessionEnd: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 8;
              pub const r#subscriptionStatusChanged: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 9;
              pub const r#uiccApplicationsEnablementChanged: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 10;
              pub const r#getInterfaceVersion: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 16777214;
            }
            pub const VERSION: i32 = 3;
            impl BpRadioSimIndication {
              fn build_parcel_carrierInfoForImsiEncryption(&self, _arg_info: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(&_arg_info)?;
                Ok(aidl_data)
              }
              fn read_response_carrierInfoForImsiEncryption(&self, _arg_info: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_cdmaSubscriptionSourceChanged(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cdmaSource: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(&_arg_type)?;
                aidl_data.write(&_arg_cdmaSource)?;
                Ok(aidl_data)
              }
              fn read_response_cdmaSubscriptionSourceChanged(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cdmaSource: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_simPhonebookChanged(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(&_arg_type)?;
                Ok(aidl_data)
              }
              fn read_response_simPhonebookChanged(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_simPhonebookRecordsReceived(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_status: crate::mangled::_7_android_8_hardware_5_radio_3_sim_16_PbReceivedStatus, _arg_records: &[crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_PhonebookRecordInfo]) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(&_arg_type)?;
                aidl_data.write(&_arg_status)?;
                aidl_data.write(_arg_records)?;
                Ok(aidl_data)
              }
              fn read_response_simPhonebookRecordsReceived(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_status: crate::mangled::_7_android_8_hardware_5_radio_3_sim_16_PbReceivedStatus, _arg_records: &[crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_PhonebookRecordInfo], _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_simRefresh(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_refreshResult: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_16_SimRefreshResult) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(&_arg_type)?;
                aidl_data.write(_arg_refreshResult)?;
                Ok(aidl_data)
              }
              fn read_response_simRefresh(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_refreshResult: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_16_SimRefreshResult, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_simStatusChanged(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(&_arg_type)?;
                Ok(aidl_data)
              }
              fn read_response_simStatusChanged(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_stkEventNotify(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cmd: &str) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(&_arg_type)?;
                aidl_data.write(_arg_cmd)?;
                Ok(aidl_data)
              }
              fn read_response_stkEventNotify(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cmd: &str, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_stkProactiveCommand(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cmd: &str) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(&_arg_type)?;
                aidl_data.write(_arg_cmd)?;
                Ok(aidl_data)
              }
              fn read_response_stkProactiveCommand(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cmd: &str, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_stkSessionEnd(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(&_arg_type)?;
                Ok(aidl_data)
              }
              fn read_response_stkSessionEnd(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_subscriptionStatusChanged(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_activate: bool) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(&_arg_type)?;
                aidl_data.write(&_arg_activate)?;
                Ok(aidl_data)
              }
              fn read_response_subscriptionStatusChanged(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_activate: bool, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_uiccApplicationsEnablementChanged(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_enabled: bool) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(&_arg_type)?;
                aidl_data.write(&_arg_enabled)?;
                Ok(aidl_data)
              }
              fn read_response_uiccApplicationsEnablementChanged(&self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_enabled: bool, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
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
            impl IRadioSimIndication for BpRadioSimIndication {
              fn r#carrierInfoForImsiEncryption<'a, >(&'a self, _arg_info: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_carrierInfoForImsiEncryption(_arg_info)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#carrierInfoForImsiEncryption, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_carrierInfoForImsiEncryption(_arg_info, _aidl_reply)
              }
              fn r#cdmaSubscriptionSourceChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cdmaSource: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_cdmaSubscriptionSourceChanged(_arg_type, _arg_cdmaSource)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#cdmaSubscriptionSourceChanged, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_cdmaSubscriptionSourceChanged(_arg_type, _arg_cdmaSource, _aidl_reply)
              }
              fn r#simPhonebookChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_simPhonebookChanged(_arg_type)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#simPhonebookChanged, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_simPhonebookChanged(_arg_type, _aidl_reply)
              }
              fn r#simPhonebookRecordsReceived<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_status: crate::mangled::_7_android_8_hardware_5_radio_3_sim_16_PbReceivedStatus, _arg_records: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_PhonebookRecordInfo]) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_simPhonebookRecordsReceived(_arg_type, _arg_status, _arg_records)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#simPhonebookRecordsReceived, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_simPhonebookRecordsReceived(_arg_type, _arg_status, _arg_records, _aidl_reply)
              }
              fn r#simRefresh<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_refreshResult: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_16_SimRefreshResult) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_simRefresh(_arg_type, _arg_refreshResult)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#simRefresh, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_simRefresh(_arg_type, _arg_refreshResult, _aidl_reply)
              }
              fn r#simStatusChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_simStatusChanged(_arg_type)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#simStatusChanged, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_simStatusChanged(_arg_type, _aidl_reply)
              }
              fn r#stkEventNotify<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cmd: &'l1 str) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_stkEventNotify(_arg_type, _arg_cmd)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#stkEventNotify, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_stkEventNotify(_arg_type, _arg_cmd, _aidl_reply)
              }
              fn r#stkProactiveCommand<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cmd: &'l1 str) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_stkProactiveCommand(_arg_type, _arg_cmd)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#stkProactiveCommand, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_stkProactiveCommand(_arg_type, _arg_cmd, _aidl_reply)
              }
              fn r#stkSessionEnd<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_stkSessionEnd(_arg_type)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#stkSessionEnd, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_stkSessionEnd(_arg_type, _aidl_reply)
              }
              fn r#subscriptionStatusChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_activate: bool) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_subscriptionStatusChanged(_arg_type, _arg_activate)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#subscriptionStatusChanged, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_subscriptionStatusChanged(_arg_type, _arg_activate, _aidl_reply)
              }
              fn r#uiccApplicationsEnablementChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_enabled: bool) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_uiccApplicationsEnablementChanged(_arg_type, _arg_enabled)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#uiccApplicationsEnablementChanged, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_uiccApplicationsEnablementChanged(_arg_type, _arg_enabled, _aidl_reply)
              }
              fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> {
                let _aidl_version = self.cached_version.load(core::sync::atomic::Ordering::Relaxed);
                if _aidl_version != -1 { return Ok(_aidl_version); }
                let _aidl_data = self.build_parcel_getInterfaceVersion()?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#getInterfaceVersion, _aidl_data, FLAG_PRIVATE_LOCAL);
                self.read_response_getInterfaceVersion(_aidl_reply)
              }
            }
            impl<P: binder::BinderAsyncPool> IRadioSimIndicationAsync<P> for BpRadioSimIndication {
              fn r#carrierInfoForImsiEncryption<'a, >(&'a self, _arg_info: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_carrierInfoForImsiEncryption(_arg_info) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#carrierInfoForImsiEncryption, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_carrierInfoForImsiEncryption(_arg_info, _aidl_reply)
                  }
                )
              }
              fn r#cdmaSubscriptionSourceChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cdmaSource: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_cdmaSubscriptionSourceChanged(_arg_type, _arg_cdmaSource) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#cdmaSubscriptionSourceChanged, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_cdmaSubscriptionSourceChanged(_arg_type, _arg_cdmaSource, _aidl_reply)
                  }
                )
              }
              fn r#simPhonebookChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_simPhonebookChanged(_arg_type) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#simPhonebookChanged, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_simPhonebookChanged(_arg_type, _aidl_reply)
                  }
                )
              }
              fn r#simPhonebookRecordsReceived<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_status: crate::mangled::_7_android_8_hardware_5_radio_3_sim_16_PbReceivedStatus, _arg_records: &'a [crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_PhonebookRecordInfo]) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_simPhonebookRecordsReceived(_arg_type, _arg_status, _arg_records) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#simPhonebookRecordsReceived, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_simPhonebookRecordsReceived(_arg_type, _arg_status, _arg_records, _aidl_reply)
                  }
                )
              }
              fn r#simRefresh<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_refreshResult: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_16_SimRefreshResult) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_simRefresh(_arg_type, _arg_refreshResult) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#simRefresh, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_simRefresh(_arg_type, _arg_refreshResult, _aidl_reply)
                  }
                )
              }
              fn r#simStatusChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_simStatusChanged(_arg_type) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#simStatusChanged, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_simStatusChanged(_arg_type, _aidl_reply)
                  }
                )
              }
              fn r#stkEventNotify<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cmd: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_stkEventNotify(_arg_type, _arg_cmd) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#stkEventNotify, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_stkEventNotify(_arg_type, _arg_cmd, _aidl_reply)
                  }
                )
              }
              fn r#stkProactiveCommand<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cmd: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_stkProactiveCommand(_arg_type, _arg_cmd) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#stkProactiveCommand, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_stkProactiveCommand(_arg_type, _arg_cmd, _aidl_reply)
                  }
                )
              }
              fn r#stkSessionEnd<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_stkSessionEnd(_arg_type) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#stkSessionEnd, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_stkSessionEnd(_arg_type, _aidl_reply)
                  }
                )
              }
              fn r#subscriptionStatusChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_activate: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_subscriptionStatusChanged(_arg_type, _arg_activate) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#subscriptionStatusChanged, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_subscriptionStatusChanged(_arg_type, _arg_activate, _aidl_reply)
                  }
                )
              }
              fn r#uiccApplicationsEnablementChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_enabled: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_uiccApplicationsEnablementChanged(_arg_type, _arg_enabled) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#uiccApplicationsEnablementChanged, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_uiccApplicationsEnablementChanged(_arg_type, _arg_enabled, _aidl_reply)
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
            impl IRadioSimIndication for binder::binder_impl::Binder<BnRadioSimIndication> {
              fn r#carrierInfoForImsiEncryption<'a, >(&'a self, _arg_info: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()> { self.0.r#carrierInfoForImsiEncryption(_arg_info) }
              fn r#cdmaSubscriptionSourceChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cdmaSource: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource) -> binder::Result<()> { self.0.r#cdmaSubscriptionSourceChanged(_arg_type, _arg_cdmaSource) }
              fn r#simPhonebookChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()> { self.0.r#simPhonebookChanged(_arg_type) }
              fn r#simPhonebookRecordsReceived<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_status: crate::mangled::_7_android_8_hardware_5_radio_3_sim_16_PbReceivedStatus, _arg_records: &'l1 [crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_PhonebookRecordInfo]) -> binder::Result<()> { self.0.r#simPhonebookRecordsReceived(_arg_type, _arg_status, _arg_records) }
              fn r#simRefresh<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_refreshResult: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_16_SimRefreshResult) -> binder::Result<()> { self.0.r#simRefresh(_arg_type, _arg_refreshResult) }
              fn r#simStatusChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()> { self.0.r#simStatusChanged(_arg_type) }
              fn r#stkEventNotify<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cmd: &'l1 str) -> binder::Result<()> { self.0.r#stkEventNotify(_arg_type, _arg_cmd) }
              fn r#stkProactiveCommand<'a, 'l1, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_cmd: &'l1 str) -> binder::Result<()> { self.0.r#stkProactiveCommand(_arg_type, _arg_cmd) }
              fn r#stkSessionEnd<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType) -> binder::Result<()> { self.0.r#stkSessionEnd(_arg_type) }
              fn r#subscriptionStatusChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_activate: bool) -> binder::Result<()> { self.0.r#subscriptionStatusChanged(_arg_type, _arg_activate) }
              fn r#uiccApplicationsEnablementChanged<'a, >(&'a self, _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType, _arg_enabled: bool) -> binder::Result<()> { self.0.r#uiccApplicationsEnablementChanged(_arg_type, _arg_enabled) }
              fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> { self.0.r#getInterfaceVersion() }
            }
            fn on_transact(_aidl_service: &dyn IRadioSimIndication, _aidl_code: binder::binder_impl::TransactionCode, _aidl_data: &binder::binder_impl::BorrowedParcel<'_>, _aidl_reply: &mut binder::binder_impl::BorrowedParcel<'_>) -> core::result::Result<(), binder::StatusCode> {
              match _aidl_code {
                transactions::r#carrierInfoForImsiEncryption => {
                  let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#carrierInfoForImsiEncryption(_arg_info);
                  Ok(())
                }
                transactions::r#cdmaSubscriptionSourceChanged => {
                  let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
                  let _arg_cdmaSource: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#cdmaSubscriptionSourceChanged(_arg_type, _arg_cdmaSource);
                  Ok(())
                }
                transactions::r#simPhonebookChanged => {
                  let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#simPhonebookChanged(_arg_type);
                  Ok(())
                }
                transactions::r#simPhonebookRecordsReceived => {
                  let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
                  let _arg_status: crate::mangled::_7_android_8_hardware_5_radio_3_sim_16_PbReceivedStatus = _aidl_data.read()?;
                  let _arg_records: alloc::vec::Vec<crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_PhonebookRecordInfo> = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#simPhonebookRecordsReceived(_arg_type, _arg_status, &_arg_records);
                  Ok(())
                }
                transactions::r#simRefresh => {
                  let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
                  let _arg_refreshResult: crate::mangled::_7_android_8_hardware_5_radio_3_sim_16_SimRefreshResult = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#simRefresh(_arg_type, &_arg_refreshResult);
                  Ok(())
                }
                transactions::r#simStatusChanged => {
                  let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#simStatusChanged(_arg_type);
                  Ok(())
                }
                transactions::r#stkEventNotify => {
                  let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
                  let _arg_cmd: alloc::string::String = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#stkEventNotify(_arg_type, &_arg_cmd);
                  Ok(())
                }
                transactions::r#stkProactiveCommand => {
                  let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
                  let _arg_cmd: alloc::string::String = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#stkProactiveCommand(_arg_type, &_arg_cmd);
                  Ok(())
                }
                transactions::r#stkSessionEnd => {
                  let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#stkSessionEnd(_arg_type);
                  Ok(())
                }
                transactions::r#subscriptionStatusChanged => {
                  let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
                  let _arg_activate: bool = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#subscriptionStatusChanged(_arg_type, _arg_activate);
                  Ok(())
                }
                transactions::r#uiccApplicationsEnablementChanged => {
                  let _arg_type: crate::mangled::_7_android_8_hardware_5_radio_19_RadioIndicationType = _aidl_data.read()?;
                  let _arg_enabled: bool = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#uiccApplicationsEnablementChanged(_arg_type, _arg_enabled);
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
             pub use super::r#IRadioSimIndication as _7_android_8_hardware_5_radio_3_sim_19_IRadioSimIndication;
            }
          }
          pub mod IRadioSimResponse {
            /*
             * This file is auto-generated.  DO NOT MODIFY.
             * Using: /home/vlw/project/mainline/out/host/linux-x86/bin/aidl --lang=rust --structured --stability=vintf --version=3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio/3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.config/3 -o /tmp/aidl_v3_android_hardware_radio_sim /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/AppStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CardPowerState.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CardStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/Carrier.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CarrierInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CarrierRestrictions.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CdmaSubscriptionSource.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IccIo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IccIoResult.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/ImsiEncryptionInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSim.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSimIndication.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSimResponse.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PbReceivedStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PersoSubstate.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PhonebookCapacity.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PhonebookRecordInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PinState.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/Plmn.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SelectUiccSub.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SessionInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimApdu.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimLockMultiSimPolicy.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimRefreshResult.aidl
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
              IRadioSimResponse["android.hardware.radio.sim.IRadioSimResponse"] {
                native: BnRadioSimResponse(on_transact),
                proxy: BpRadioSimResponse {
                  cached_version: core::sync::atomic::AtomicI32 = core::sync::atomic::AtomicI32::new(-1)
                },
                async: IRadioSimResponseAsync(try_into_local_async),
                stability: binder::binder_impl::Stability::Vintf,
              }
            }
            pub trait IRadioSimResponse: binder::Interface + Send {
              fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.sim.IRadioSimResponse" }
              fn r#acknowledgeRequest<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
              fn r#areUiccApplicationsEnabledResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enabled: bool) -> binder::Result<()>;
              fn r#changeIccPin2ForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<()>;
              fn r#changeIccPinForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<()>;
              fn r#enableUiccApplicationsResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
              fn r#getAllowedCarriersResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_carriers: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_CarrierRestrictions, _arg_multiSimPolicy: crate::mangled::_7_android_8_hardware_5_radio_3_sim_21_SimLockMultiSimPolicy) -> binder::Result<()>;
              fn r#getCdmaSubscriptionResponse<'a, 'l1, 'l2, 'l3, 'l4, 'l5, 'l6, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_mdn: &'l2 str, _arg_hSid: &'l3 str, _arg_hNid: &'l4 str, _arg_min: &'l5 str, _arg_prl: &'l6 str) -> binder::Result<()>;
              fn r#getCdmaSubscriptionSourceResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_source: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource) -> binder::Result<()>;
              fn r#getFacilityLockForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_response: i32) -> binder::Result<()>;
              fn r#getIccCardStatusResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_cardStatus: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_10_CardStatus) -> binder::Result<()>;
              fn r#getImsiForAppResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_imsi: &'l2 str) -> binder::Result<()>;
              fn r#getSimPhonebookCapacityResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_capacity: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_17_PhonebookCapacity) -> binder::Result<()>;
              fn r#getSimPhonebookRecordsResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
              #[deprecated = "use iccCloseLogicalChannelWithSessionInfoResponse instead."]
              fn r#iccCloseLogicalChannelResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
              fn r#iccIoForAppResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_iccIo: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::Result<()>;
              fn r#iccOpenLogicalChannelResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_channelId: i32, _arg_selectResponse: &'l2 [u8]) -> binder::Result<()>;
              fn r#iccTransmitApduBasicChannelResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::Result<()>;
              fn r#iccTransmitApduLogicalChannelResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::Result<()>;
              fn r#reportStkServiceIsRunningResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
              fn r#requestIccSimAuthenticationResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::Result<()>;
              fn r#sendEnvelopeResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_commandResponse: &'l2 str) -> binder::Result<()>;
              fn r#sendEnvelopeWithStatusResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_iccIo: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::Result<()>;
              fn r#sendTerminalResponseToSimResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
              fn r#setAllowedCarriersResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
              fn r#setCarrierInfoForImsiEncryptionResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
              fn r#setCdmaSubscriptionSourceResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
              fn r#setFacilityLockForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_retry: i32) -> binder::Result<()>;
              fn r#setSimCardPowerResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
              fn r#setUiccSubscriptionResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
              fn r#supplyIccPin2ForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<()>;
              fn r#supplyIccPinForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<()>;
              fn r#supplyIccPuk2ForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<()>;
              fn r#supplyIccPukForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<()>;
              fn r#supplySimDepersonalizationResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_persoType: crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_PersoSubstate, _arg_remainingRetries: i32) -> binder::Result<()>;
              fn r#updateSimPhonebookRecordsResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_updatedRecordIndex: i32) -> binder::Result<()>;
              fn r#iccCloseLogicalChannelWithSessionInfoResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
              fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> {
                Ok(VERSION)
              }
              fn try_as_async_server<'a>(&'a self) -> Option<&'a (dyn IRadioSimResponseAsyncServer + Send + Sync)> {
                None
              }
            }
            pub trait IRadioSimResponseAsync<P>: binder::Interface + Send {
              fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.sim.IRadioSimResponse" }
              fn r#acknowledgeRequest<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#areUiccApplicationsEnabledResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enabled: bool) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#changeIccPin2ForAppResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#changeIccPinForAppResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#enableUiccApplicationsResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#getAllowedCarriersResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_carriers: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_CarrierRestrictions, _arg_multiSimPolicy: crate::mangled::_7_android_8_hardware_5_radio_3_sim_21_SimLockMultiSimPolicy) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#getCdmaSubscriptionResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_mdn: &'a str, _arg_hSid: &'a str, _arg_hNid: &'a str, _arg_min: &'a str, _arg_prl: &'a str) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#getCdmaSubscriptionSourceResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_source: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#getFacilityLockForAppResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_response: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#getIccCardStatusResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_cardStatus: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_10_CardStatus) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#getImsiForAppResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_imsi: &'a str) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#getSimPhonebookCapacityResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_capacity: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_17_PhonebookCapacity) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#getSimPhonebookRecordsResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
              #[deprecated = "use iccCloseLogicalChannelWithSessionInfoResponse instead."]
              fn r#iccCloseLogicalChannelResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#iccIoForAppResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_iccIo: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#iccOpenLogicalChannelResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_channelId: i32, _arg_selectResponse: &'a [u8]) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#iccTransmitApduBasicChannelResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#iccTransmitApduLogicalChannelResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#reportStkServiceIsRunningResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#requestIccSimAuthenticationResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#sendEnvelopeResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_commandResponse: &'a str) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#sendEnvelopeWithStatusResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_iccIo: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#sendTerminalResponseToSimResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#setAllowedCarriersResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#setCarrierInfoForImsiEncryptionResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#setCdmaSubscriptionSourceResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#setFacilityLockForAppResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_retry: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#setSimCardPowerResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#setUiccSubscriptionResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#supplyIccPin2ForAppResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#supplyIccPinForAppResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#supplyIccPuk2ForAppResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#supplyIccPukForAppResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#supplySimDepersonalizationResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_persoType: crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_PersoSubstate, _arg_remainingRetries: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#updateSimPhonebookRecordsResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_updatedRecordIndex: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#iccCloseLogicalChannelWithSessionInfoResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#getInterfaceVersion<'a, >(&'a self) -> binder::BoxFuture<'a, binder::Result<i32>> {
                Box::pin(async move { Ok(VERSION) })
              }
            }
            #[::async_trait::async_trait]
            pub trait IRadioSimResponseAsyncServer: binder::Interface + Send {
              fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.sim.IRadioSimResponse" }
              async fn r#acknowledgeRequest<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
              async fn r#areUiccApplicationsEnabledResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enabled: bool) -> binder::Result<()>;
              async fn r#changeIccPin2ForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<()>;
              async fn r#changeIccPinForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<()>;
              async fn r#enableUiccApplicationsResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
              async fn r#getAllowedCarriersResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_carriers: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_CarrierRestrictions, _arg_multiSimPolicy: crate::mangled::_7_android_8_hardware_5_radio_3_sim_21_SimLockMultiSimPolicy) -> binder::Result<()>;
              async fn r#getCdmaSubscriptionResponse<'a, 'l1, 'l2, 'l3, 'l4, 'l5, 'l6, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_mdn: &'l2 str, _arg_hSid: &'l3 str, _arg_hNid: &'l4 str, _arg_min: &'l5 str, _arg_prl: &'l6 str) -> binder::Result<()>;
              async fn r#getCdmaSubscriptionSourceResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_source: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource) -> binder::Result<()>;
              async fn r#getFacilityLockForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_response: i32) -> binder::Result<()>;
              async fn r#getIccCardStatusResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_cardStatus: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_10_CardStatus) -> binder::Result<()>;
              async fn r#getImsiForAppResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_imsi: &'l2 str) -> binder::Result<()>;
              async fn r#getSimPhonebookCapacityResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_capacity: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_17_PhonebookCapacity) -> binder::Result<()>;
              async fn r#getSimPhonebookRecordsResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
              #[deprecated = "use iccCloseLogicalChannelWithSessionInfoResponse instead."]
              async fn r#iccCloseLogicalChannelResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
              async fn r#iccIoForAppResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_iccIo: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::Result<()>;
              async fn r#iccOpenLogicalChannelResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_channelId: i32, _arg_selectResponse: &'l2 [u8]) -> binder::Result<()>;
              async fn r#iccTransmitApduBasicChannelResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::Result<()>;
              async fn r#iccTransmitApduLogicalChannelResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::Result<()>;
              async fn r#reportStkServiceIsRunningResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
              async fn r#requestIccSimAuthenticationResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::Result<()>;
              async fn r#sendEnvelopeResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_commandResponse: &'l2 str) -> binder::Result<()>;
              async fn r#sendEnvelopeWithStatusResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_iccIo: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::Result<()>;
              async fn r#sendTerminalResponseToSimResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
              async fn r#setAllowedCarriersResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
              async fn r#setCarrierInfoForImsiEncryptionResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
              async fn r#setCdmaSubscriptionSourceResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
              async fn r#setFacilityLockForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_retry: i32) -> binder::Result<()>;
              async fn r#setSimCardPowerResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
              async fn r#setUiccSubscriptionResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
              async fn r#supplyIccPin2ForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<()>;
              async fn r#supplyIccPinForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<()>;
              async fn r#supplyIccPuk2ForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<()>;
              async fn r#supplyIccPukForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<()>;
              async fn r#supplySimDepersonalizationResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_persoType: crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_PersoSubstate, _arg_remainingRetries: i32) -> binder::Result<()>;
              async fn r#updateSimPhonebookRecordsResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_updatedRecordIndex: i32) -> binder::Result<()>;
              async fn r#iccCloseLogicalChannelWithSessionInfoResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()>;
            }
            impl BnRadioSimResponse {
              /// Create a new async binder service.
              pub fn new_async_binder<T, R>(inner: T, rt: R, features: binder::BinderFeatures) -> binder::Strong<dyn IRadioSimResponse>
              where
                T: IRadioSimResponseAsyncServer + binder::Interface + Send + Sync + 'static,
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
                impl<T, R> IRadioSimResponse for Wrapper<T, R>
                where
                  T: IRadioSimResponseAsyncServer + Send + Sync + 'static,
                  R: binder::binder_impl::BinderAsyncRuntime + Send + Sync + 'static,
                {
                  fn r#acknowledgeRequest<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#acknowledgeRequest(_arg_serial))
                  }
                  fn r#areUiccApplicationsEnabledResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enabled: bool) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#areUiccApplicationsEnabledResponse(_arg_info, _arg_enabled))
                  }
                  fn r#changeIccPin2ForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#changeIccPin2ForAppResponse(_arg_info, _arg_remainingRetries))
                  }
                  fn r#changeIccPinForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#changeIccPinForAppResponse(_arg_info, _arg_remainingRetries))
                  }
                  fn r#enableUiccApplicationsResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#enableUiccApplicationsResponse(_arg_info))
                  }
                  fn r#getAllowedCarriersResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_carriers: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_CarrierRestrictions, _arg_multiSimPolicy: crate::mangled::_7_android_8_hardware_5_radio_3_sim_21_SimLockMultiSimPolicy) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#getAllowedCarriersResponse(_arg_info, _arg_carriers, _arg_multiSimPolicy))
                  }
                  fn r#getCdmaSubscriptionResponse<'a, 'l1, 'l2, 'l3, 'l4, 'l5, 'l6, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_mdn: &'l2 str, _arg_hSid: &'l3 str, _arg_hNid: &'l4 str, _arg_min: &'l5 str, _arg_prl: &'l6 str) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#getCdmaSubscriptionResponse(_arg_info, _arg_mdn, _arg_hSid, _arg_hNid, _arg_min, _arg_prl))
                  }
                  fn r#getCdmaSubscriptionSourceResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_source: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#getCdmaSubscriptionSourceResponse(_arg_info, _arg_source))
                  }
                  fn r#getFacilityLockForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_response: i32) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#getFacilityLockForAppResponse(_arg_info, _arg_response))
                  }
                  fn r#getIccCardStatusResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_cardStatus: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_10_CardStatus) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#getIccCardStatusResponse(_arg_info, _arg_cardStatus))
                  }
                  fn r#getImsiForAppResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_imsi: &'l2 str) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#getImsiForAppResponse(_arg_info, _arg_imsi))
                  }
                  fn r#getSimPhonebookCapacityResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_capacity: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_17_PhonebookCapacity) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#getSimPhonebookCapacityResponse(_arg_info, _arg_capacity))
                  }
                  fn r#getSimPhonebookRecordsResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#getSimPhonebookRecordsResponse(_arg_info))
                  }
                  fn r#iccCloseLogicalChannelResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#iccCloseLogicalChannelResponse(_arg_info))
                  }
                  fn r#iccIoForAppResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_iccIo: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#iccIoForAppResponse(_arg_info, _arg_iccIo))
                  }
                  fn r#iccOpenLogicalChannelResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_channelId: i32, _arg_selectResponse: &'l2 [u8]) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#iccOpenLogicalChannelResponse(_arg_info, _arg_channelId, _arg_selectResponse))
                  }
                  fn r#iccTransmitApduBasicChannelResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#iccTransmitApduBasicChannelResponse(_arg_info, _arg_result))
                  }
                  fn r#iccTransmitApduLogicalChannelResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#iccTransmitApduLogicalChannelResponse(_arg_info, _arg_result))
                  }
                  fn r#reportStkServiceIsRunningResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#reportStkServiceIsRunningResponse(_arg_info))
                  }
                  fn r#requestIccSimAuthenticationResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#requestIccSimAuthenticationResponse(_arg_info, _arg_result))
                  }
                  fn r#sendEnvelopeResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_commandResponse: &'l2 str) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#sendEnvelopeResponse(_arg_info, _arg_commandResponse))
                  }
                  fn r#sendEnvelopeWithStatusResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_iccIo: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#sendEnvelopeWithStatusResponse(_arg_info, _arg_iccIo))
                  }
                  fn r#sendTerminalResponseToSimResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#sendTerminalResponseToSimResponse(_arg_info))
                  }
                  fn r#setAllowedCarriersResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#setAllowedCarriersResponse(_arg_info))
                  }
                  fn r#setCarrierInfoForImsiEncryptionResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#setCarrierInfoForImsiEncryptionResponse(_arg_info))
                  }
                  fn r#setCdmaSubscriptionSourceResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#setCdmaSubscriptionSourceResponse(_arg_info))
                  }
                  fn r#setFacilityLockForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_retry: i32) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#setFacilityLockForAppResponse(_arg_info, _arg_retry))
                  }
                  fn r#setSimCardPowerResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#setSimCardPowerResponse(_arg_info))
                  }
                  fn r#setUiccSubscriptionResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#setUiccSubscriptionResponse(_arg_info))
                  }
                  fn r#supplyIccPin2ForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#supplyIccPin2ForAppResponse(_arg_info, _arg_remainingRetries))
                  }
                  fn r#supplyIccPinForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#supplyIccPinForAppResponse(_arg_info, _arg_remainingRetries))
                  }
                  fn r#supplyIccPuk2ForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#supplyIccPuk2ForAppResponse(_arg_info, _arg_remainingRetries))
                  }
                  fn r#supplyIccPukForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#supplyIccPukForAppResponse(_arg_info, _arg_remainingRetries))
                  }
                  fn r#supplySimDepersonalizationResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_persoType: crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_PersoSubstate, _arg_remainingRetries: i32) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#supplySimDepersonalizationResponse(_arg_info, _arg_persoType, _arg_remainingRetries))
                  }
                  fn r#updateSimPhonebookRecordsResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_updatedRecordIndex: i32) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#updateSimPhonebookRecordsResponse(_arg_info, _arg_updatedRecordIndex))
                  }
                  fn r#iccCloseLogicalChannelWithSessionInfoResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#iccCloseLogicalChannelWithSessionInfoResponse(_arg_info))
                  }
                  fn try_as_async_server(&self) -> Option<&(dyn IRadioSimResponseAsyncServer + Send + Sync)> {
                    Some(&self._inner)
                  }
                }
                let wrapped = Wrapper { _inner: inner, _rt: rt };
                Self::new_binder(wrapped, features)
              }
              pub fn try_into_local_async<P: binder::BinderAsyncPool + 'static>(_native: binder::binder_impl::Binder<Self>) -> Option<binder::Strong<dyn IRadioSimResponseAsync<P>>> {
                struct Wrapper {
                  _native: binder::binder_impl::Binder<BnRadioSimResponse>
                }
                impl binder::Interface for Wrapper {}
                impl<P: binder::BinderAsyncPool> IRadioSimResponseAsync<P> for Wrapper {
                  fn r#acknowledgeRequest<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#acknowledgeRequest(_arg_serial))
                  }
                  fn r#areUiccApplicationsEnabledResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enabled: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#areUiccApplicationsEnabledResponse(_arg_info, _arg_enabled))
                  }
                  fn r#changeIccPin2ForAppResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#changeIccPin2ForAppResponse(_arg_info, _arg_remainingRetries))
                  }
                  fn r#changeIccPinForAppResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#changeIccPinForAppResponse(_arg_info, _arg_remainingRetries))
                  }
                  fn r#enableUiccApplicationsResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#enableUiccApplicationsResponse(_arg_info))
                  }
                  fn r#getAllowedCarriersResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_carriers: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_CarrierRestrictions, _arg_multiSimPolicy: crate::mangled::_7_android_8_hardware_5_radio_3_sim_21_SimLockMultiSimPolicy) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#getAllowedCarriersResponse(_arg_info, _arg_carriers, _arg_multiSimPolicy))
                  }
                  fn r#getCdmaSubscriptionResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_mdn: &'a str, _arg_hSid: &'a str, _arg_hNid: &'a str, _arg_min: &'a str, _arg_prl: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#getCdmaSubscriptionResponse(_arg_info, _arg_mdn, _arg_hSid, _arg_hNid, _arg_min, _arg_prl))
                  }
                  fn r#getCdmaSubscriptionSourceResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_source: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#getCdmaSubscriptionSourceResponse(_arg_info, _arg_source))
                  }
                  fn r#getFacilityLockForAppResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_response: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#getFacilityLockForAppResponse(_arg_info, _arg_response))
                  }
                  fn r#getIccCardStatusResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_cardStatus: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_10_CardStatus) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#getIccCardStatusResponse(_arg_info, _arg_cardStatus))
                  }
                  fn r#getImsiForAppResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_imsi: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#getImsiForAppResponse(_arg_info, _arg_imsi))
                  }
                  fn r#getSimPhonebookCapacityResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_capacity: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_17_PhonebookCapacity) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#getSimPhonebookCapacityResponse(_arg_info, _arg_capacity))
                  }
                  fn r#getSimPhonebookRecordsResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#getSimPhonebookRecordsResponse(_arg_info))
                  }
                  fn r#iccCloseLogicalChannelResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#iccCloseLogicalChannelResponse(_arg_info))
                  }
                  fn r#iccIoForAppResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_iccIo: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#iccIoForAppResponse(_arg_info, _arg_iccIo))
                  }
                  fn r#iccOpenLogicalChannelResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_channelId: i32, _arg_selectResponse: &'a [u8]) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#iccOpenLogicalChannelResponse(_arg_info, _arg_channelId, _arg_selectResponse))
                  }
                  fn r#iccTransmitApduBasicChannelResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#iccTransmitApduBasicChannelResponse(_arg_info, _arg_result))
                  }
                  fn r#iccTransmitApduLogicalChannelResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#iccTransmitApduLogicalChannelResponse(_arg_info, _arg_result))
                  }
                  fn r#reportStkServiceIsRunningResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#reportStkServiceIsRunningResponse(_arg_info))
                  }
                  fn r#requestIccSimAuthenticationResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#requestIccSimAuthenticationResponse(_arg_info, _arg_result))
                  }
                  fn r#sendEnvelopeResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_commandResponse: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#sendEnvelopeResponse(_arg_info, _arg_commandResponse))
                  }
                  fn r#sendEnvelopeWithStatusResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_iccIo: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#sendEnvelopeWithStatusResponse(_arg_info, _arg_iccIo))
                  }
                  fn r#sendTerminalResponseToSimResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#sendTerminalResponseToSimResponse(_arg_info))
                  }
                  fn r#setAllowedCarriersResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#setAllowedCarriersResponse(_arg_info))
                  }
                  fn r#setCarrierInfoForImsiEncryptionResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#setCarrierInfoForImsiEncryptionResponse(_arg_info))
                  }
                  fn r#setCdmaSubscriptionSourceResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#setCdmaSubscriptionSourceResponse(_arg_info))
                  }
                  fn r#setFacilityLockForAppResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_retry: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#setFacilityLockForAppResponse(_arg_info, _arg_retry))
                  }
                  fn r#setSimCardPowerResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#setSimCardPowerResponse(_arg_info))
                  }
                  fn r#setUiccSubscriptionResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#setUiccSubscriptionResponse(_arg_info))
                  }
                  fn r#supplyIccPin2ForAppResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#supplyIccPin2ForAppResponse(_arg_info, _arg_remainingRetries))
                  }
                  fn r#supplyIccPinForAppResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#supplyIccPinForAppResponse(_arg_info, _arg_remainingRetries))
                  }
                  fn r#supplyIccPuk2ForAppResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#supplyIccPuk2ForAppResponse(_arg_info, _arg_remainingRetries))
                  }
                  fn r#supplyIccPukForAppResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#supplyIccPukForAppResponse(_arg_info, _arg_remainingRetries))
                  }
                  fn r#supplySimDepersonalizationResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_persoType: crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_PersoSubstate, _arg_remainingRetries: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#supplySimDepersonalizationResponse(_arg_info, _arg_persoType, _arg_remainingRetries))
                  }
                  fn r#updateSimPhonebookRecordsResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_updatedRecordIndex: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#updateSimPhonebookRecordsResponse(_arg_info, _arg_updatedRecordIndex))
                  }
                  fn r#iccCloseLogicalChannelWithSessionInfoResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#iccCloseLogicalChannelWithSessionInfoResponse(_arg_info))
                  }
                }
                if _native.try_as_async_server().is_some() {
                  Some(binder::Strong::new(Box::new(Wrapper { _native }) as Box<dyn IRadioSimResponseAsync<P>>))
                } else {
                  None
                }
              }
            }
            pub mod transactions {
              pub const r#acknowledgeRequest: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 0;
              pub const r#areUiccApplicationsEnabledResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 1;
              pub const r#changeIccPin2ForAppResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 2;
              pub const r#changeIccPinForAppResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 3;
              pub const r#enableUiccApplicationsResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 4;
              pub const r#getAllowedCarriersResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 5;
              pub const r#getCdmaSubscriptionResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 6;
              pub const r#getCdmaSubscriptionSourceResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 7;
              pub const r#getFacilityLockForAppResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 8;
              pub const r#getIccCardStatusResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 9;
              pub const r#getImsiForAppResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 10;
              pub const r#getSimPhonebookCapacityResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 11;
              pub const r#getSimPhonebookRecordsResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 12;
              pub const r#iccCloseLogicalChannelResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 13;
              pub const r#iccIoForAppResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 14;
              pub const r#iccOpenLogicalChannelResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 15;
              pub const r#iccTransmitApduBasicChannelResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 16;
              pub const r#iccTransmitApduLogicalChannelResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 17;
              pub const r#reportStkServiceIsRunningResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 18;
              pub const r#requestIccSimAuthenticationResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 19;
              pub const r#sendEnvelopeResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 20;
              pub const r#sendEnvelopeWithStatusResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 21;
              pub const r#sendTerminalResponseToSimResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 22;
              pub const r#setAllowedCarriersResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 23;
              pub const r#setCarrierInfoForImsiEncryptionResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 24;
              pub const r#setCdmaSubscriptionSourceResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 25;
              pub const r#setFacilityLockForAppResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 26;
              pub const r#setSimCardPowerResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 27;
              pub const r#setUiccSubscriptionResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 28;
              pub const r#supplyIccPin2ForAppResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 29;
              pub const r#supplyIccPinForAppResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 30;
              pub const r#supplyIccPuk2ForAppResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 31;
              pub const r#supplyIccPukForAppResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 32;
              pub const r#supplySimDepersonalizationResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 33;
              pub const r#updateSimPhonebookRecordsResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 34;
              pub const r#iccCloseLogicalChannelWithSessionInfoResponse: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 35;
              pub const r#getInterfaceVersion: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 16777214;
            }
            pub const VERSION: i32 = 3;
            impl BpRadioSimResponse {
              fn build_parcel_acknowledgeRequest(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(&_arg_serial)?;
                Ok(aidl_data)
              }
              fn read_response_acknowledgeRequest(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_areUiccApplicationsEnabledResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enabled: bool) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(_arg_info)?;
                aidl_data.write(&_arg_enabled)?;
                Ok(aidl_data)
              }
              fn read_response_areUiccApplicationsEnabledResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enabled: bool, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_changeIccPin2ForAppResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(_arg_info)?;
                aidl_data.write(&_arg_remainingRetries)?;
                Ok(aidl_data)
              }
              fn read_response_changeIccPin2ForAppResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_changeIccPinForAppResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(_arg_info)?;
                aidl_data.write(&_arg_remainingRetries)?;
                Ok(aidl_data)
              }
              fn read_response_changeIccPinForAppResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_enableUiccApplicationsResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(_arg_info)?;
                Ok(aidl_data)
              }
              fn read_response_enableUiccApplicationsResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_getAllowedCarriersResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_carriers: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_CarrierRestrictions, _arg_multiSimPolicy: crate::mangled::_7_android_8_hardware_5_radio_3_sim_21_SimLockMultiSimPolicy) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(_arg_info)?;
                aidl_data.write(_arg_carriers)?;
                aidl_data.write(&_arg_multiSimPolicy)?;
                Ok(aidl_data)
              }
              fn read_response_getAllowedCarriersResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_carriers: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_CarrierRestrictions, _arg_multiSimPolicy: crate::mangled::_7_android_8_hardware_5_radio_3_sim_21_SimLockMultiSimPolicy, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_getCdmaSubscriptionResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_mdn: &str, _arg_hSid: &str, _arg_hNid: &str, _arg_min: &str, _arg_prl: &str) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(_arg_info)?;
                aidl_data.write(_arg_mdn)?;
                aidl_data.write(_arg_hSid)?;
                aidl_data.write(_arg_hNid)?;
                aidl_data.write(_arg_min)?;
                aidl_data.write(_arg_prl)?;
                Ok(aidl_data)
              }
              fn read_response_getCdmaSubscriptionResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_mdn: &str, _arg_hSid: &str, _arg_hNid: &str, _arg_min: &str, _arg_prl: &str, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_getCdmaSubscriptionSourceResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_source: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(_arg_info)?;
                aidl_data.write(&_arg_source)?;
                Ok(aidl_data)
              }
              fn read_response_getCdmaSubscriptionSourceResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_source: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_getFacilityLockForAppResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_response: i32) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(_arg_info)?;
                aidl_data.write(&_arg_response)?;
                Ok(aidl_data)
              }
              fn read_response_getFacilityLockForAppResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_response: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_getIccCardStatusResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_cardStatus: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_10_CardStatus) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(_arg_info)?;
                aidl_data.write(_arg_cardStatus)?;
                Ok(aidl_data)
              }
              fn read_response_getIccCardStatusResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_cardStatus: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_10_CardStatus, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_getImsiForAppResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_imsi: &str) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(_arg_info)?;
                aidl_data.write(_arg_imsi)?;
                Ok(aidl_data)
              }
              fn read_response_getImsiForAppResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_imsi: &str, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_getSimPhonebookCapacityResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_capacity: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_17_PhonebookCapacity) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(_arg_info)?;
                aidl_data.write(_arg_capacity)?;
                Ok(aidl_data)
              }
              fn read_response_getSimPhonebookCapacityResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_capacity: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_17_PhonebookCapacity, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_getSimPhonebookRecordsResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(_arg_info)?;
                Ok(aidl_data)
              }
              fn read_response_getSimPhonebookRecordsResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_iccCloseLogicalChannelResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(_arg_info)?;
                Ok(aidl_data)
              }
              fn read_response_iccCloseLogicalChannelResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_iccIoForAppResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_iccIo: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(_arg_info)?;
                aidl_data.write(_arg_iccIo)?;
                Ok(aidl_data)
              }
              fn read_response_iccIoForAppResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_iccIo: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_iccOpenLogicalChannelResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_channelId: i32, _arg_selectResponse: &[u8]) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(_arg_info)?;
                aidl_data.write(&_arg_channelId)?;
                aidl_data.write(_arg_selectResponse)?;
                Ok(aidl_data)
              }
              fn read_response_iccOpenLogicalChannelResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_channelId: i32, _arg_selectResponse: &[u8], _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_iccTransmitApduBasicChannelResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(_arg_info)?;
                aidl_data.write(_arg_result)?;
                Ok(aidl_data)
              }
              fn read_response_iccTransmitApduBasicChannelResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_iccTransmitApduLogicalChannelResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(_arg_info)?;
                aidl_data.write(_arg_result)?;
                Ok(aidl_data)
              }
              fn read_response_iccTransmitApduLogicalChannelResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_reportStkServiceIsRunningResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(_arg_info)?;
                Ok(aidl_data)
              }
              fn read_response_reportStkServiceIsRunningResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_requestIccSimAuthenticationResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(_arg_info)?;
                aidl_data.write(_arg_result)?;
                Ok(aidl_data)
              }
              fn read_response_requestIccSimAuthenticationResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_sendEnvelopeResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_commandResponse: &str) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(_arg_info)?;
                aidl_data.write(_arg_commandResponse)?;
                Ok(aidl_data)
              }
              fn read_response_sendEnvelopeResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_commandResponse: &str, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_sendEnvelopeWithStatusResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_iccIo: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(_arg_info)?;
                aidl_data.write(_arg_iccIo)?;
                Ok(aidl_data)
              }
              fn read_response_sendEnvelopeWithStatusResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_iccIo: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_sendTerminalResponseToSimResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(_arg_info)?;
                Ok(aidl_data)
              }
              fn read_response_sendTerminalResponseToSimResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_setAllowedCarriersResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(_arg_info)?;
                Ok(aidl_data)
              }
              fn read_response_setAllowedCarriersResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_setCarrierInfoForImsiEncryptionResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(_arg_info)?;
                Ok(aidl_data)
              }
              fn read_response_setCarrierInfoForImsiEncryptionResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_setCdmaSubscriptionSourceResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(_arg_info)?;
                Ok(aidl_data)
              }
              fn read_response_setCdmaSubscriptionSourceResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_setFacilityLockForAppResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_retry: i32) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(_arg_info)?;
                aidl_data.write(&_arg_retry)?;
                Ok(aidl_data)
              }
              fn read_response_setFacilityLockForAppResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_retry: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_setSimCardPowerResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(_arg_info)?;
                Ok(aidl_data)
              }
              fn read_response_setSimCardPowerResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_setUiccSubscriptionResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(_arg_info)?;
                Ok(aidl_data)
              }
              fn read_response_setUiccSubscriptionResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_supplyIccPin2ForAppResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(_arg_info)?;
                aidl_data.write(&_arg_remainingRetries)?;
                Ok(aidl_data)
              }
              fn read_response_supplyIccPin2ForAppResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_supplyIccPinForAppResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(_arg_info)?;
                aidl_data.write(&_arg_remainingRetries)?;
                Ok(aidl_data)
              }
              fn read_response_supplyIccPinForAppResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_supplyIccPuk2ForAppResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(_arg_info)?;
                aidl_data.write(&_arg_remainingRetries)?;
                Ok(aidl_data)
              }
              fn read_response_supplyIccPuk2ForAppResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_supplyIccPukForAppResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(_arg_info)?;
                aidl_data.write(&_arg_remainingRetries)?;
                Ok(aidl_data)
              }
              fn read_response_supplyIccPukForAppResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_supplySimDepersonalizationResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_persoType: crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_PersoSubstate, _arg_remainingRetries: i32) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(_arg_info)?;
                aidl_data.write(&_arg_persoType)?;
                aidl_data.write(&_arg_remainingRetries)?;
                Ok(aidl_data)
              }
              fn read_response_supplySimDepersonalizationResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_persoType: crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_PersoSubstate, _arg_remainingRetries: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_updateSimPhonebookRecordsResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_updatedRecordIndex: i32) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(_arg_info)?;
                aidl_data.write(&_arg_updatedRecordIndex)?;
                Ok(aidl_data)
              }
              fn read_response_updateSimPhonebookRecordsResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_updatedRecordIndex: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_iccCloseLogicalChannelWithSessionInfoResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(_arg_info)?;
                Ok(aidl_data)
              }
              fn read_response_iccCloseLogicalChannelWithSessionInfoResponse(&self, _arg_info: &crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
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
            impl IRadioSimResponse for BpRadioSimResponse {
              fn r#acknowledgeRequest<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_acknowledgeRequest(_arg_serial)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#acknowledgeRequest, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_acknowledgeRequest(_arg_serial, _aidl_reply)
              }
              fn r#areUiccApplicationsEnabledResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enabled: bool) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_areUiccApplicationsEnabledResponse(_arg_info, _arg_enabled)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#areUiccApplicationsEnabledResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_areUiccApplicationsEnabledResponse(_arg_info, _arg_enabled, _aidl_reply)
              }
              fn r#changeIccPin2ForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_changeIccPin2ForAppResponse(_arg_info, _arg_remainingRetries)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#changeIccPin2ForAppResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_changeIccPin2ForAppResponse(_arg_info, _arg_remainingRetries, _aidl_reply)
              }
              fn r#changeIccPinForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_changeIccPinForAppResponse(_arg_info, _arg_remainingRetries)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#changeIccPinForAppResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_changeIccPinForAppResponse(_arg_info, _arg_remainingRetries, _aidl_reply)
              }
              fn r#enableUiccApplicationsResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_enableUiccApplicationsResponse(_arg_info)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#enableUiccApplicationsResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_enableUiccApplicationsResponse(_arg_info, _aidl_reply)
              }
              fn r#getAllowedCarriersResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_carriers: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_CarrierRestrictions, _arg_multiSimPolicy: crate::mangled::_7_android_8_hardware_5_radio_3_sim_21_SimLockMultiSimPolicy) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_getAllowedCarriersResponse(_arg_info, _arg_carriers, _arg_multiSimPolicy)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#getAllowedCarriersResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_getAllowedCarriersResponse(_arg_info, _arg_carriers, _arg_multiSimPolicy, _aidl_reply)
              }
              fn r#getCdmaSubscriptionResponse<'a, 'l1, 'l2, 'l3, 'l4, 'l5, 'l6, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_mdn: &'l2 str, _arg_hSid: &'l3 str, _arg_hNid: &'l4 str, _arg_min: &'l5 str, _arg_prl: &'l6 str) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_getCdmaSubscriptionResponse(_arg_info, _arg_mdn, _arg_hSid, _arg_hNid, _arg_min, _arg_prl)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#getCdmaSubscriptionResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_getCdmaSubscriptionResponse(_arg_info, _arg_mdn, _arg_hSid, _arg_hNid, _arg_min, _arg_prl, _aidl_reply)
              }
              fn r#getCdmaSubscriptionSourceResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_source: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_getCdmaSubscriptionSourceResponse(_arg_info, _arg_source)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#getCdmaSubscriptionSourceResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_getCdmaSubscriptionSourceResponse(_arg_info, _arg_source, _aidl_reply)
              }
              fn r#getFacilityLockForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_response: i32) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_getFacilityLockForAppResponse(_arg_info, _arg_response)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#getFacilityLockForAppResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_getFacilityLockForAppResponse(_arg_info, _arg_response, _aidl_reply)
              }
              fn r#getIccCardStatusResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_cardStatus: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_10_CardStatus) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_getIccCardStatusResponse(_arg_info, _arg_cardStatus)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#getIccCardStatusResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_getIccCardStatusResponse(_arg_info, _arg_cardStatus, _aidl_reply)
              }
              fn r#getImsiForAppResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_imsi: &'l2 str) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_getImsiForAppResponse(_arg_info, _arg_imsi)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#getImsiForAppResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_getImsiForAppResponse(_arg_info, _arg_imsi, _aidl_reply)
              }
              fn r#getSimPhonebookCapacityResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_capacity: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_17_PhonebookCapacity) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_getSimPhonebookCapacityResponse(_arg_info, _arg_capacity)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#getSimPhonebookCapacityResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_getSimPhonebookCapacityResponse(_arg_info, _arg_capacity, _aidl_reply)
              }
              fn r#getSimPhonebookRecordsResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_getSimPhonebookRecordsResponse(_arg_info)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#getSimPhonebookRecordsResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_getSimPhonebookRecordsResponse(_arg_info, _aidl_reply)
              }
              fn r#iccCloseLogicalChannelResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_iccCloseLogicalChannelResponse(_arg_info)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#iccCloseLogicalChannelResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_iccCloseLogicalChannelResponse(_arg_info, _aidl_reply)
              }
              fn r#iccIoForAppResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_iccIo: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_iccIoForAppResponse(_arg_info, _arg_iccIo)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#iccIoForAppResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_iccIoForAppResponse(_arg_info, _arg_iccIo, _aidl_reply)
              }
              fn r#iccOpenLogicalChannelResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_channelId: i32, _arg_selectResponse: &'l2 [u8]) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_iccOpenLogicalChannelResponse(_arg_info, _arg_channelId, _arg_selectResponse)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#iccOpenLogicalChannelResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_iccOpenLogicalChannelResponse(_arg_info, _arg_channelId, _arg_selectResponse, _aidl_reply)
              }
              fn r#iccTransmitApduBasicChannelResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_iccTransmitApduBasicChannelResponse(_arg_info, _arg_result)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#iccTransmitApduBasicChannelResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_iccTransmitApduBasicChannelResponse(_arg_info, _arg_result, _aidl_reply)
              }
              fn r#iccTransmitApduLogicalChannelResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_iccTransmitApduLogicalChannelResponse(_arg_info, _arg_result)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#iccTransmitApduLogicalChannelResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_iccTransmitApduLogicalChannelResponse(_arg_info, _arg_result, _aidl_reply)
              }
              fn r#reportStkServiceIsRunningResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_reportStkServiceIsRunningResponse(_arg_info)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#reportStkServiceIsRunningResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_reportStkServiceIsRunningResponse(_arg_info, _aidl_reply)
              }
              fn r#requestIccSimAuthenticationResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_requestIccSimAuthenticationResponse(_arg_info, _arg_result)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#requestIccSimAuthenticationResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_requestIccSimAuthenticationResponse(_arg_info, _arg_result, _aidl_reply)
              }
              fn r#sendEnvelopeResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_commandResponse: &'l2 str) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_sendEnvelopeResponse(_arg_info, _arg_commandResponse)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#sendEnvelopeResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_sendEnvelopeResponse(_arg_info, _arg_commandResponse, _aidl_reply)
              }
              fn r#sendEnvelopeWithStatusResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_iccIo: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_sendEnvelopeWithStatusResponse(_arg_info, _arg_iccIo)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#sendEnvelopeWithStatusResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_sendEnvelopeWithStatusResponse(_arg_info, _arg_iccIo, _aidl_reply)
              }
              fn r#sendTerminalResponseToSimResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_sendTerminalResponseToSimResponse(_arg_info)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#sendTerminalResponseToSimResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_sendTerminalResponseToSimResponse(_arg_info, _aidl_reply)
              }
              fn r#setAllowedCarriersResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_setAllowedCarriersResponse(_arg_info)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#setAllowedCarriersResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_setAllowedCarriersResponse(_arg_info, _aidl_reply)
              }
              fn r#setCarrierInfoForImsiEncryptionResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_setCarrierInfoForImsiEncryptionResponse(_arg_info)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#setCarrierInfoForImsiEncryptionResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_setCarrierInfoForImsiEncryptionResponse(_arg_info, _aidl_reply)
              }
              fn r#setCdmaSubscriptionSourceResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_setCdmaSubscriptionSourceResponse(_arg_info)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#setCdmaSubscriptionSourceResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_setCdmaSubscriptionSourceResponse(_arg_info, _aidl_reply)
              }
              fn r#setFacilityLockForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_retry: i32) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_setFacilityLockForAppResponse(_arg_info, _arg_retry)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#setFacilityLockForAppResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_setFacilityLockForAppResponse(_arg_info, _arg_retry, _aidl_reply)
              }
              fn r#setSimCardPowerResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_setSimCardPowerResponse(_arg_info)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#setSimCardPowerResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_setSimCardPowerResponse(_arg_info, _aidl_reply)
              }
              fn r#setUiccSubscriptionResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_setUiccSubscriptionResponse(_arg_info)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#setUiccSubscriptionResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_setUiccSubscriptionResponse(_arg_info, _aidl_reply)
              }
              fn r#supplyIccPin2ForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_supplyIccPin2ForAppResponse(_arg_info, _arg_remainingRetries)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#supplyIccPin2ForAppResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_supplyIccPin2ForAppResponse(_arg_info, _arg_remainingRetries, _aidl_reply)
              }
              fn r#supplyIccPinForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_supplyIccPinForAppResponse(_arg_info, _arg_remainingRetries)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#supplyIccPinForAppResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_supplyIccPinForAppResponse(_arg_info, _arg_remainingRetries, _aidl_reply)
              }
              fn r#supplyIccPuk2ForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_supplyIccPuk2ForAppResponse(_arg_info, _arg_remainingRetries)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#supplyIccPuk2ForAppResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_supplyIccPuk2ForAppResponse(_arg_info, _arg_remainingRetries, _aidl_reply)
              }
              fn r#supplyIccPukForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_supplyIccPukForAppResponse(_arg_info, _arg_remainingRetries)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#supplyIccPukForAppResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_supplyIccPukForAppResponse(_arg_info, _arg_remainingRetries, _aidl_reply)
              }
              fn r#supplySimDepersonalizationResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_persoType: crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_PersoSubstate, _arg_remainingRetries: i32) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_supplySimDepersonalizationResponse(_arg_info, _arg_persoType, _arg_remainingRetries)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#supplySimDepersonalizationResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_supplySimDepersonalizationResponse(_arg_info, _arg_persoType, _arg_remainingRetries, _aidl_reply)
              }
              fn r#updateSimPhonebookRecordsResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_updatedRecordIndex: i32) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_updateSimPhonebookRecordsResponse(_arg_info, _arg_updatedRecordIndex)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#updateSimPhonebookRecordsResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_updateSimPhonebookRecordsResponse(_arg_info, _arg_updatedRecordIndex, _aidl_reply)
              }
              fn r#iccCloseLogicalChannelWithSessionInfoResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_iccCloseLogicalChannelWithSessionInfoResponse(_arg_info)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#iccCloseLogicalChannelWithSessionInfoResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_iccCloseLogicalChannelWithSessionInfoResponse(_arg_info, _aidl_reply)
              }
              fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> {
                let _aidl_version = self.cached_version.load(core::sync::atomic::Ordering::Relaxed);
                if _aidl_version != -1 { return Ok(_aidl_version); }
                let _aidl_data = self.build_parcel_getInterfaceVersion()?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#getInterfaceVersion, _aidl_data, FLAG_PRIVATE_LOCAL);
                self.read_response_getInterfaceVersion(_aidl_reply)
              }
            }
            impl<P: binder::BinderAsyncPool> IRadioSimResponseAsync<P> for BpRadioSimResponse {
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
              fn r#areUiccApplicationsEnabledResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enabled: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_areUiccApplicationsEnabledResponse(_arg_info, _arg_enabled) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#areUiccApplicationsEnabledResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_areUiccApplicationsEnabledResponse(_arg_info, _arg_enabled, _aidl_reply)
                  }
                )
              }
              fn r#changeIccPin2ForAppResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_changeIccPin2ForAppResponse(_arg_info, _arg_remainingRetries) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#changeIccPin2ForAppResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_changeIccPin2ForAppResponse(_arg_info, _arg_remainingRetries, _aidl_reply)
                  }
                )
              }
              fn r#changeIccPinForAppResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_changeIccPinForAppResponse(_arg_info, _arg_remainingRetries) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#changeIccPinForAppResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_changeIccPinForAppResponse(_arg_info, _arg_remainingRetries, _aidl_reply)
                  }
                )
              }
              fn r#enableUiccApplicationsResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_enableUiccApplicationsResponse(_arg_info) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#enableUiccApplicationsResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_enableUiccApplicationsResponse(_arg_info, _aidl_reply)
                  }
                )
              }
              fn r#getAllowedCarriersResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_carriers: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_CarrierRestrictions, _arg_multiSimPolicy: crate::mangled::_7_android_8_hardware_5_radio_3_sim_21_SimLockMultiSimPolicy) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_getAllowedCarriersResponse(_arg_info, _arg_carriers, _arg_multiSimPolicy) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#getAllowedCarriersResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_getAllowedCarriersResponse(_arg_info, _arg_carriers, _arg_multiSimPolicy, _aidl_reply)
                  }
                )
              }
              fn r#getCdmaSubscriptionResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_mdn: &'a str, _arg_hSid: &'a str, _arg_hNid: &'a str, _arg_min: &'a str, _arg_prl: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_getCdmaSubscriptionResponse(_arg_info, _arg_mdn, _arg_hSid, _arg_hNid, _arg_min, _arg_prl) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#getCdmaSubscriptionResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_getCdmaSubscriptionResponse(_arg_info, _arg_mdn, _arg_hSid, _arg_hNid, _arg_min, _arg_prl, _aidl_reply)
                  }
                )
              }
              fn r#getCdmaSubscriptionSourceResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_source: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_getCdmaSubscriptionSourceResponse(_arg_info, _arg_source) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#getCdmaSubscriptionSourceResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_getCdmaSubscriptionSourceResponse(_arg_info, _arg_source, _aidl_reply)
                  }
                )
              }
              fn r#getFacilityLockForAppResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_response: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_getFacilityLockForAppResponse(_arg_info, _arg_response) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#getFacilityLockForAppResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_getFacilityLockForAppResponse(_arg_info, _arg_response, _aidl_reply)
                  }
                )
              }
              fn r#getIccCardStatusResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_cardStatus: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_10_CardStatus) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_getIccCardStatusResponse(_arg_info, _arg_cardStatus) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#getIccCardStatusResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_getIccCardStatusResponse(_arg_info, _arg_cardStatus, _aidl_reply)
                  }
                )
              }
              fn r#getImsiForAppResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_imsi: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_getImsiForAppResponse(_arg_info, _arg_imsi) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#getImsiForAppResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_getImsiForAppResponse(_arg_info, _arg_imsi, _aidl_reply)
                  }
                )
              }
              fn r#getSimPhonebookCapacityResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_capacity: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_17_PhonebookCapacity) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_getSimPhonebookCapacityResponse(_arg_info, _arg_capacity) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#getSimPhonebookCapacityResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_getSimPhonebookCapacityResponse(_arg_info, _arg_capacity, _aidl_reply)
                  }
                )
              }
              fn r#getSimPhonebookRecordsResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_getSimPhonebookRecordsResponse(_arg_info) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#getSimPhonebookRecordsResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_getSimPhonebookRecordsResponse(_arg_info, _aidl_reply)
                  }
                )
              }
              fn r#iccCloseLogicalChannelResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_iccCloseLogicalChannelResponse(_arg_info) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#iccCloseLogicalChannelResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_iccCloseLogicalChannelResponse(_arg_info, _aidl_reply)
                  }
                )
              }
              fn r#iccIoForAppResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_iccIo: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_iccIoForAppResponse(_arg_info, _arg_iccIo) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#iccIoForAppResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_iccIoForAppResponse(_arg_info, _arg_iccIo, _aidl_reply)
                  }
                )
              }
              fn r#iccOpenLogicalChannelResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_channelId: i32, _arg_selectResponse: &'a [u8]) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_iccOpenLogicalChannelResponse(_arg_info, _arg_channelId, _arg_selectResponse) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#iccOpenLogicalChannelResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_iccOpenLogicalChannelResponse(_arg_info, _arg_channelId, _arg_selectResponse, _aidl_reply)
                  }
                )
              }
              fn r#iccTransmitApduBasicChannelResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_iccTransmitApduBasicChannelResponse(_arg_info, _arg_result) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#iccTransmitApduBasicChannelResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_iccTransmitApduBasicChannelResponse(_arg_info, _arg_result, _aidl_reply)
                  }
                )
              }
              fn r#iccTransmitApduLogicalChannelResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_iccTransmitApduLogicalChannelResponse(_arg_info, _arg_result) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#iccTransmitApduLogicalChannelResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_iccTransmitApduLogicalChannelResponse(_arg_info, _arg_result, _aidl_reply)
                  }
                )
              }
              fn r#reportStkServiceIsRunningResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_reportStkServiceIsRunningResponse(_arg_info) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#reportStkServiceIsRunningResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_reportStkServiceIsRunningResponse(_arg_info, _aidl_reply)
                  }
                )
              }
              fn r#requestIccSimAuthenticationResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_requestIccSimAuthenticationResponse(_arg_info, _arg_result) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#requestIccSimAuthenticationResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_requestIccSimAuthenticationResponse(_arg_info, _arg_result, _aidl_reply)
                  }
                )
              }
              fn r#sendEnvelopeResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_commandResponse: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_sendEnvelopeResponse(_arg_info, _arg_commandResponse) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#sendEnvelopeResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_sendEnvelopeResponse(_arg_info, _arg_commandResponse, _aidl_reply)
                  }
                )
              }
              fn r#sendEnvelopeWithStatusResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_iccIo: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_sendEnvelopeWithStatusResponse(_arg_info, _arg_iccIo) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#sendEnvelopeWithStatusResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_sendEnvelopeWithStatusResponse(_arg_info, _arg_iccIo, _aidl_reply)
                  }
                )
              }
              fn r#sendTerminalResponseToSimResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_sendTerminalResponseToSimResponse(_arg_info) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#sendTerminalResponseToSimResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_sendTerminalResponseToSimResponse(_arg_info, _aidl_reply)
                  }
                )
              }
              fn r#setAllowedCarriersResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_setAllowedCarriersResponse(_arg_info) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#setAllowedCarriersResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_setAllowedCarriersResponse(_arg_info, _aidl_reply)
                  }
                )
              }
              fn r#setCarrierInfoForImsiEncryptionResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_setCarrierInfoForImsiEncryptionResponse(_arg_info) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#setCarrierInfoForImsiEncryptionResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_setCarrierInfoForImsiEncryptionResponse(_arg_info, _aidl_reply)
                  }
                )
              }
              fn r#setCdmaSubscriptionSourceResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_setCdmaSubscriptionSourceResponse(_arg_info) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#setCdmaSubscriptionSourceResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_setCdmaSubscriptionSourceResponse(_arg_info, _aidl_reply)
                  }
                )
              }
              fn r#setFacilityLockForAppResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_retry: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_setFacilityLockForAppResponse(_arg_info, _arg_retry) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#setFacilityLockForAppResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_setFacilityLockForAppResponse(_arg_info, _arg_retry, _aidl_reply)
                  }
                )
              }
              fn r#setSimCardPowerResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_setSimCardPowerResponse(_arg_info) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#setSimCardPowerResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_setSimCardPowerResponse(_arg_info, _aidl_reply)
                  }
                )
              }
              fn r#setUiccSubscriptionResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_setUiccSubscriptionResponse(_arg_info) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#setUiccSubscriptionResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_setUiccSubscriptionResponse(_arg_info, _aidl_reply)
                  }
                )
              }
              fn r#supplyIccPin2ForAppResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_supplyIccPin2ForAppResponse(_arg_info, _arg_remainingRetries) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#supplyIccPin2ForAppResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_supplyIccPin2ForAppResponse(_arg_info, _arg_remainingRetries, _aidl_reply)
                  }
                )
              }
              fn r#supplyIccPinForAppResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_supplyIccPinForAppResponse(_arg_info, _arg_remainingRetries) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#supplyIccPinForAppResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_supplyIccPinForAppResponse(_arg_info, _arg_remainingRetries, _aidl_reply)
                  }
                )
              }
              fn r#supplyIccPuk2ForAppResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_supplyIccPuk2ForAppResponse(_arg_info, _arg_remainingRetries) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#supplyIccPuk2ForAppResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_supplyIccPuk2ForAppResponse(_arg_info, _arg_remainingRetries, _aidl_reply)
                  }
                )
              }
              fn r#supplyIccPukForAppResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_supplyIccPukForAppResponse(_arg_info, _arg_remainingRetries) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#supplyIccPukForAppResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_supplyIccPukForAppResponse(_arg_info, _arg_remainingRetries, _aidl_reply)
                  }
                )
              }
              fn r#supplySimDepersonalizationResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_persoType: crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_PersoSubstate, _arg_remainingRetries: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_supplySimDepersonalizationResponse(_arg_info, _arg_persoType, _arg_remainingRetries) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#supplySimDepersonalizationResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_supplySimDepersonalizationResponse(_arg_info, _arg_persoType, _arg_remainingRetries, _aidl_reply)
                  }
                )
              }
              fn r#updateSimPhonebookRecordsResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_updatedRecordIndex: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_updateSimPhonebookRecordsResponse(_arg_info, _arg_updatedRecordIndex) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#updateSimPhonebookRecordsResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_updateSimPhonebookRecordsResponse(_arg_info, _arg_updatedRecordIndex, _aidl_reply)
                  }
                )
              }
              fn r#iccCloseLogicalChannelWithSessionInfoResponse<'a, >(&'a self, _arg_info: &'a crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_iccCloseLogicalChannelWithSessionInfoResponse(_arg_info) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#iccCloseLogicalChannelWithSessionInfoResponse, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_iccCloseLogicalChannelWithSessionInfoResponse(_arg_info, _aidl_reply)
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
            impl IRadioSimResponse for binder::binder_impl::Binder<BnRadioSimResponse> {
              fn r#acknowledgeRequest<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#acknowledgeRequest(_arg_serial) }
              fn r#areUiccApplicationsEnabledResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_enabled: bool) -> binder::Result<()> { self.0.r#areUiccApplicationsEnabledResponse(_arg_info, _arg_enabled) }
              fn r#changeIccPin2ForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<()> { self.0.r#changeIccPin2ForAppResponse(_arg_info, _arg_remainingRetries) }
              fn r#changeIccPinForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<()> { self.0.r#changeIccPinForAppResponse(_arg_info, _arg_remainingRetries) }
              fn r#enableUiccApplicationsResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#enableUiccApplicationsResponse(_arg_info) }
              fn r#getAllowedCarriersResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_carriers: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_CarrierRestrictions, _arg_multiSimPolicy: crate::mangled::_7_android_8_hardware_5_radio_3_sim_21_SimLockMultiSimPolicy) -> binder::Result<()> { self.0.r#getAllowedCarriersResponse(_arg_info, _arg_carriers, _arg_multiSimPolicy) }
              fn r#getCdmaSubscriptionResponse<'a, 'l1, 'l2, 'l3, 'l4, 'l5, 'l6, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_mdn: &'l2 str, _arg_hSid: &'l3 str, _arg_hNid: &'l4 str, _arg_min: &'l5 str, _arg_prl: &'l6 str) -> binder::Result<()> { self.0.r#getCdmaSubscriptionResponse(_arg_info, _arg_mdn, _arg_hSid, _arg_hNid, _arg_min, _arg_prl) }
              fn r#getCdmaSubscriptionSourceResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_source: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource) -> binder::Result<()> { self.0.r#getCdmaSubscriptionSourceResponse(_arg_info, _arg_source) }
              fn r#getFacilityLockForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_response: i32) -> binder::Result<()> { self.0.r#getFacilityLockForAppResponse(_arg_info, _arg_response) }
              fn r#getIccCardStatusResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_cardStatus: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_10_CardStatus) -> binder::Result<()> { self.0.r#getIccCardStatusResponse(_arg_info, _arg_cardStatus) }
              fn r#getImsiForAppResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_imsi: &'l2 str) -> binder::Result<()> { self.0.r#getImsiForAppResponse(_arg_info, _arg_imsi) }
              fn r#getSimPhonebookCapacityResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_capacity: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_17_PhonebookCapacity) -> binder::Result<()> { self.0.r#getSimPhonebookCapacityResponse(_arg_info, _arg_capacity) }
              fn r#getSimPhonebookRecordsResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#getSimPhonebookRecordsResponse(_arg_info) }
              fn r#iccCloseLogicalChannelResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#iccCloseLogicalChannelResponse(_arg_info) }
              fn r#iccIoForAppResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_iccIo: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::Result<()> { self.0.r#iccIoForAppResponse(_arg_info, _arg_iccIo) }
              fn r#iccOpenLogicalChannelResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_channelId: i32, _arg_selectResponse: &'l2 [u8]) -> binder::Result<()> { self.0.r#iccOpenLogicalChannelResponse(_arg_info, _arg_channelId, _arg_selectResponse) }
              fn r#iccTransmitApduBasicChannelResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::Result<()> { self.0.r#iccTransmitApduBasicChannelResponse(_arg_info, _arg_result) }
              fn r#iccTransmitApduLogicalChannelResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::Result<()> { self.0.r#iccTransmitApduLogicalChannelResponse(_arg_info, _arg_result) }
              fn r#reportStkServiceIsRunningResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#reportStkServiceIsRunningResponse(_arg_info) }
              fn r#requestIccSimAuthenticationResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_result: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::Result<()> { self.0.r#requestIccSimAuthenticationResponse(_arg_info, _arg_result) }
              fn r#sendEnvelopeResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_commandResponse: &'l2 str) -> binder::Result<()> { self.0.r#sendEnvelopeResponse(_arg_info, _arg_commandResponse) }
              fn r#sendEnvelopeWithStatusResponse<'a, 'l1, 'l2, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_iccIo: &'l2 crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult) -> binder::Result<()> { self.0.r#sendEnvelopeWithStatusResponse(_arg_info, _arg_iccIo) }
              fn r#sendTerminalResponseToSimResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#sendTerminalResponseToSimResponse(_arg_info) }
              fn r#setAllowedCarriersResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#setAllowedCarriersResponse(_arg_info) }
              fn r#setCarrierInfoForImsiEncryptionResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#setCarrierInfoForImsiEncryptionResponse(_arg_info) }
              fn r#setCdmaSubscriptionSourceResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#setCdmaSubscriptionSourceResponse(_arg_info) }
              fn r#setFacilityLockForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_retry: i32) -> binder::Result<()> { self.0.r#setFacilityLockForAppResponse(_arg_info, _arg_retry) }
              fn r#setSimCardPowerResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#setSimCardPowerResponse(_arg_info) }
              fn r#setUiccSubscriptionResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#setUiccSubscriptionResponse(_arg_info) }
              fn r#supplyIccPin2ForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<()> { self.0.r#supplyIccPin2ForAppResponse(_arg_info, _arg_remainingRetries) }
              fn r#supplyIccPinForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<()> { self.0.r#supplyIccPinForAppResponse(_arg_info, _arg_remainingRetries) }
              fn r#supplyIccPuk2ForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<()> { self.0.r#supplyIccPuk2ForAppResponse(_arg_info, _arg_remainingRetries) }
              fn r#supplyIccPukForAppResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_remainingRetries: i32) -> binder::Result<()> { self.0.r#supplyIccPukForAppResponse(_arg_info, _arg_remainingRetries) }
              fn r#supplySimDepersonalizationResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_persoType: crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_PersoSubstate, _arg_remainingRetries: i32) -> binder::Result<()> { self.0.r#supplySimDepersonalizationResponse(_arg_info, _arg_persoType, _arg_remainingRetries) }
              fn r#updateSimPhonebookRecordsResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo, _arg_updatedRecordIndex: i32) -> binder::Result<()> { self.0.r#updateSimPhonebookRecordsResponse(_arg_info, _arg_updatedRecordIndex) }
              fn r#iccCloseLogicalChannelWithSessionInfoResponse<'a, 'l1, >(&'a self, _arg_info: &'l1 crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo) -> binder::Result<()> { self.0.r#iccCloseLogicalChannelWithSessionInfoResponse(_arg_info) }
              fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> { self.0.r#getInterfaceVersion() }
            }
            fn on_transact(_aidl_service: &dyn IRadioSimResponse, _aidl_code: binder::binder_impl::TransactionCode, _aidl_data: &binder::binder_impl::BorrowedParcel<'_>, _aidl_reply: &mut binder::binder_impl::BorrowedParcel<'_>) -> core::result::Result<(), binder::StatusCode> {
              match _aidl_code {
                transactions::r#acknowledgeRequest => {
                  let _arg_serial: i32 = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#acknowledgeRequest(_arg_serial);
                  Ok(())
                }
                transactions::r#areUiccApplicationsEnabledResponse => {
                  let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
                  let _arg_enabled: bool = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#areUiccApplicationsEnabledResponse(&_arg_info, _arg_enabled);
                  Ok(())
                }
                transactions::r#changeIccPin2ForAppResponse => {
                  let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
                  let _arg_remainingRetries: i32 = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#changeIccPin2ForAppResponse(&_arg_info, _arg_remainingRetries);
                  Ok(())
                }
                transactions::r#changeIccPinForAppResponse => {
                  let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
                  let _arg_remainingRetries: i32 = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#changeIccPinForAppResponse(&_arg_info, _arg_remainingRetries);
                  Ok(())
                }
                transactions::r#enableUiccApplicationsResponse => {
                  let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#enableUiccApplicationsResponse(&_arg_info);
                  Ok(())
                }
                transactions::r#getAllowedCarriersResponse => {
                  let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
                  let _arg_carriers: crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_CarrierRestrictions = _aidl_data.read()?;
                  let _arg_multiSimPolicy: crate::mangled::_7_android_8_hardware_5_radio_3_sim_21_SimLockMultiSimPolicy = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#getAllowedCarriersResponse(&_arg_info, &_arg_carriers, _arg_multiSimPolicy);
                  Ok(())
                }
                transactions::r#getCdmaSubscriptionResponse => {
                  let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
                  let _arg_mdn: alloc::string::String = _aidl_data.read()?;
                  let _arg_hSid: alloc::string::String = _aidl_data.read()?;
                  let _arg_hNid: alloc::string::String = _aidl_data.read()?;
                  let _arg_min: alloc::string::String = _aidl_data.read()?;
                  let _arg_prl: alloc::string::String = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#getCdmaSubscriptionResponse(&_arg_info, &_arg_mdn, &_arg_hSid, &_arg_hNid, &_arg_min, &_arg_prl);
                  Ok(())
                }
                transactions::r#getCdmaSubscriptionSourceResponse => {
                  let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
                  let _arg_source: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#getCdmaSubscriptionSourceResponse(&_arg_info, _arg_source);
                  Ok(())
                }
                transactions::r#getFacilityLockForAppResponse => {
                  let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
                  let _arg_response: i32 = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#getFacilityLockForAppResponse(&_arg_info, _arg_response);
                  Ok(())
                }
                transactions::r#getIccCardStatusResponse => {
                  let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
                  let _arg_cardStatus: crate::mangled::_7_android_8_hardware_5_radio_3_sim_10_CardStatus = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#getIccCardStatusResponse(&_arg_info, &_arg_cardStatus);
                  Ok(())
                }
                transactions::r#getImsiForAppResponse => {
                  let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
                  let _arg_imsi: alloc::string::String = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#getImsiForAppResponse(&_arg_info, &_arg_imsi);
                  Ok(())
                }
                transactions::r#getSimPhonebookCapacityResponse => {
                  let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
                  let _arg_capacity: crate::mangled::_7_android_8_hardware_5_radio_3_sim_17_PhonebookCapacity = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#getSimPhonebookCapacityResponse(&_arg_info, &_arg_capacity);
                  Ok(())
                }
                transactions::r#getSimPhonebookRecordsResponse => {
                  let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#getSimPhonebookRecordsResponse(&_arg_info);
                  Ok(())
                }
                transactions::r#iccCloseLogicalChannelResponse => {
                  let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#iccCloseLogicalChannelResponse(&_arg_info);
                  Ok(())
                }
                transactions::r#iccIoForAppResponse => {
                  let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
                  let _arg_iccIo: crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#iccIoForAppResponse(&_arg_info, &_arg_iccIo);
                  Ok(())
                }
                transactions::r#iccOpenLogicalChannelResponse => {
                  let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
                  let _arg_channelId: i32 = _aidl_data.read()?;
                  let _arg_selectResponse: alloc::vec::Vec<u8> = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#iccOpenLogicalChannelResponse(&_arg_info, _arg_channelId, &_arg_selectResponse);
                  Ok(())
                }
                transactions::r#iccTransmitApduBasicChannelResponse => {
                  let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
                  let _arg_result: crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#iccTransmitApduBasicChannelResponse(&_arg_info, &_arg_result);
                  Ok(())
                }
                transactions::r#iccTransmitApduLogicalChannelResponse => {
                  let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
                  let _arg_result: crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#iccTransmitApduLogicalChannelResponse(&_arg_info, &_arg_result);
                  Ok(())
                }
                transactions::r#reportStkServiceIsRunningResponse => {
                  let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#reportStkServiceIsRunningResponse(&_arg_info);
                  Ok(())
                }
                transactions::r#requestIccSimAuthenticationResponse => {
                  let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
                  let _arg_result: crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#requestIccSimAuthenticationResponse(&_arg_info, &_arg_result);
                  Ok(())
                }
                transactions::r#sendEnvelopeResponse => {
                  let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
                  let _arg_commandResponse: alloc::string::String = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#sendEnvelopeResponse(&_arg_info, &_arg_commandResponse);
                  Ok(())
                }
                transactions::r#sendEnvelopeWithStatusResponse => {
                  let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
                  let _arg_iccIo: crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_IccIoResult = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#sendEnvelopeWithStatusResponse(&_arg_info, &_arg_iccIo);
                  Ok(())
                }
                transactions::r#sendTerminalResponseToSimResponse => {
                  let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#sendTerminalResponseToSimResponse(&_arg_info);
                  Ok(())
                }
                transactions::r#setAllowedCarriersResponse => {
                  let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#setAllowedCarriersResponse(&_arg_info);
                  Ok(())
                }
                transactions::r#setCarrierInfoForImsiEncryptionResponse => {
                  let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#setCarrierInfoForImsiEncryptionResponse(&_arg_info);
                  Ok(())
                }
                transactions::r#setCdmaSubscriptionSourceResponse => {
                  let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#setCdmaSubscriptionSourceResponse(&_arg_info);
                  Ok(())
                }
                transactions::r#setFacilityLockForAppResponse => {
                  let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
                  let _arg_retry: i32 = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#setFacilityLockForAppResponse(&_arg_info, _arg_retry);
                  Ok(())
                }
                transactions::r#setSimCardPowerResponse => {
                  let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#setSimCardPowerResponse(&_arg_info);
                  Ok(())
                }
                transactions::r#setUiccSubscriptionResponse => {
                  let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#setUiccSubscriptionResponse(&_arg_info);
                  Ok(())
                }
                transactions::r#supplyIccPin2ForAppResponse => {
                  let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
                  let _arg_remainingRetries: i32 = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#supplyIccPin2ForAppResponse(&_arg_info, _arg_remainingRetries);
                  Ok(())
                }
                transactions::r#supplyIccPinForAppResponse => {
                  let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
                  let _arg_remainingRetries: i32 = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#supplyIccPinForAppResponse(&_arg_info, _arg_remainingRetries);
                  Ok(())
                }
                transactions::r#supplyIccPuk2ForAppResponse => {
                  let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
                  let _arg_remainingRetries: i32 = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#supplyIccPuk2ForAppResponse(&_arg_info, _arg_remainingRetries);
                  Ok(())
                }
                transactions::r#supplyIccPukForAppResponse => {
                  let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
                  let _arg_remainingRetries: i32 = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#supplyIccPukForAppResponse(&_arg_info, _arg_remainingRetries);
                  Ok(())
                }
                transactions::r#supplySimDepersonalizationResponse => {
                  let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
                  let _arg_persoType: crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_PersoSubstate = _aidl_data.read()?;
                  let _arg_remainingRetries: i32 = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#supplySimDepersonalizationResponse(&_arg_info, _arg_persoType, _arg_remainingRetries);
                  Ok(())
                }
                transactions::r#updateSimPhonebookRecordsResponse => {
                  let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
                  let _arg_updatedRecordIndex: i32 = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#updateSimPhonebookRecordsResponse(&_arg_info, _arg_updatedRecordIndex);
                  Ok(())
                }
                transactions::r#iccCloseLogicalChannelWithSessionInfoResponse => {
                  let _arg_info: crate::mangled::_7_android_8_hardware_5_radio_17_RadioResponseInfo = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#iccCloseLogicalChannelWithSessionInfoResponse(&_arg_info);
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
             pub use super::r#IRadioSimResponse as _7_android_8_hardware_5_radio_3_sim_17_IRadioSimResponse;
            }
          }
          pub mod IRadioSim {
            /*
             * This file is auto-generated.  DO NOT MODIFY.
             * Using: /home/vlw/project/mainline/out/host/linux-x86/bin/aidl --lang=rust --structured --stability=vintf --version=3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio/3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.config/3 -o /tmp/aidl_v3_android_hardware_radio_sim /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/AppStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CardPowerState.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CardStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/Carrier.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CarrierInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CarrierRestrictions.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CdmaSubscriptionSource.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IccIo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IccIoResult.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/ImsiEncryptionInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSim.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSimIndication.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSimResponse.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PbReceivedStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PersoSubstate.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PhonebookCapacity.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PhonebookRecordInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PinState.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/Plmn.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SelectUiccSub.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SessionInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimApdu.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimLockMultiSimPolicy.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimRefreshResult.aidl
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
              IRadioSim["android.hardware.radio.sim.IRadioSim"] {
                native: BnRadioSim(on_transact),
                proxy: BpRadioSim {
                  cached_version: core::sync::atomic::AtomicI32 = core::sync::atomic::AtomicI32::new(-1)
                },
                async: IRadioSimAsync(try_into_local_async),
                stability: binder::binder_impl::Stability::Vintf,
              }
            }
            pub trait IRadioSim: binder::Interface + Send {
              fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.sim.IRadioSim" }
              fn r#areUiccApplicationsEnabled<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
              fn r#changeIccPin2ForApp<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_serial: i32, _arg_oldPin2: &'l1 str, _arg_newPin2: &'l2 str, _arg_aid: &'l3 str) -> binder::Result<()>;
              fn r#changeIccPinForApp<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_serial: i32, _arg_oldPin: &'l1 str, _arg_newPin: &'l2 str, _arg_aid: &'l3 str) -> binder::Result<()>;
              fn r#enableUiccApplications<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::Result<()>;
              fn r#getAllowedCarriers<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
              fn r#getCdmaSubscription<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
              fn r#getCdmaSubscriptionSource<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
              fn r#getFacilityLockForApp<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_serial: i32, _arg_facility: &'l1 str, _arg_password: &'l2 str, _arg_serviceClass: i32, _arg_appId: &'l3 str) -> binder::Result<()>;
              fn r#getIccCardStatus<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
              fn r#getImsiForApp<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_aid: &'l1 str) -> binder::Result<()>;
              fn r#getSimPhonebookCapacity<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
              fn r#getSimPhonebookRecords<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
              #[deprecated = "use iccCloseLogicalChannelWithSessionInfo instead."]
              fn r#iccCloseLogicalChannel<'a, >(&'a self, _arg_serial: i32, _arg_channelId: i32) -> binder::Result<()>;
              fn r#iccIoForApp<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_iccIo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_5_IccIo) -> binder::Result<()>;
              fn r#iccOpenLogicalChannel<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_aid: &'l1 str, _arg_p2: i32) -> binder::Result<()>;
              fn r#iccTransmitApduBasicChannel<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_message: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_7_SimApdu) -> binder::Result<()>;
              fn r#iccTransmitApduLogicalChannel<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_message: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_7_SimApdu) -> binder::Result<()>;
              fn r#reportStkServiceIsRunning<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
              fn r#requestIccSimAuthentication<'a, 'l1, 'l2, >(&'a self, _arg_serial: i32, _arg_authContext: i32, _arg_authData: &'l1 str, _arg_aid: &'l2 str) -> binder::Result<()>;
              fn r#responseAcknowledgement<'a, >(&'a self) -> binder::Result<()>;
              fn r#sendEnvelope<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_contents: &'l1 str) -> binder::Result<()>;
              fn r#sendEnvelopeWithStatus<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_contents: &'l1 str) -> binder::Result<()>;
              fn r#sendTerminalResponseToSim<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_contents: &'l1 str) -> binder::Result<()>;
              fn r#setAllowedCarriers<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_carriers: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_CarrierRestrictions, _arg_multiSimPolicy: crate::mangled::_7_android_8_hardware_5_radio_3_sim_21_SimLockMultiSimPolicy) -> binder::Result<()>;
              fn r#setCarrierInfoForImsiEncryption<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_imsiEncryptionInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_18_ImsiEncryptionInfo) -> binder::Result<()>;
              fn r#setCdmaSubscriptionSource<'a, >(&'a self, _arg_serial: i32, _arg_cdmaSub: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource) -> binder::Result<()>;
              fn r#setFacilityLockForApp<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_serial: i32, _arg_facility: &'l1 str, _arg_lockState: bool, _arg_password: &'l2 str, _arg_serviceClass: i32, _arg_appId: &'l3 str) -> binder::Result<()>;
              fn r#setResponseFunctions<'a, 'l1, 'l2, >(&'a self, _arg_radioSimResponse: &'l1 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_3_sim_17_IRadioSimResponse>, _arg_radioSimIndication: &'l2 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_IRadioSimIndication>) -> binder::Result<()>;
              fn r#setSimCardPower<'a, >(&'a self, _arg_serial: i32, _arg_powerUp: crate::mangled::_7_android_8_hardware_5_radio_3_sim_14_CardPowerState) -> binder::Result<()>;
              fn r#setUiccSubscription<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_uiccSub: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_SelectUiccSub) -> binder::Result<()>;
              fn r#supplyIccPin2ForApp<'a, 'l1, 'l2, >(&'a self, _arg_serial: i32, _arg_pin2: &'l1 str, _arg_aid: &'l2 str) -> binder::Result<()>;
              fn r#supplyIccPinForApp<'a, 'l1, 'l2, >(&'a self, _arg_serial: i32, _arg_pin: &'l1 str, _arg_aid: &'l2 str) -> binder::Result<()>;
              fn r#supplyIccPuk2ForApp<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_serial: i32, _arg_puk2: &'l1 str, _arg_pin2: &'l2 str, _arg_aid: &'l3 str) -> binder::Result<()>;
              fn r#supplyIccPukForApp<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_serial: i32, _arg_puk: &'l1 str, _arg_pin: &'l2 str, _arg_aid: &'l3 str) -> binder::Result<()>;
              fn r#supplySimDepersonalization<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_persoType: crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_PersoSubstate, _arg_controlKey: &'l1 str) -> binder::Result<()>;
              fn r#updateSimPhonebookRecords<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_recordInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_PhonebookRecordInfo) -> binder::Result<()>;
              fn r#iccCloseLogicalChannelWithSessionInfo<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_sessionInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_SessionInfo) -> binder::Result<()>;
              fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> {
                Ok(VERSION)
              }
              fn try_as_async_server<'a>(&'a self) -> Option<&'a (dyn IRadioSimAsyncServer + Send + Sync)> {
                None
              }
            }
            pub trait IRadioSimAsync<P>: binder::Interface + Send {
              fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.sim.IRadioSim" }
              fn r#areUiccApplicationsEnabled<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#changeIccPin2ForApp<'a, >(&'a self, _arg_serial: i32, _arg_oldPin2: &'a str, _arg_newPin2: &'a str, _arg_aid: &'a str) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#changeIccPinForApp<'a, >(&'a self, _arg_serial: i32, _arg_oldPin: &'a str, _arg_newPin: &'a str, _arg_aid: &'a str) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#enableUiccApplications<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#getAllowedCarriers<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#getCdmaSubscription<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#getCdmaSubscriptionSource<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#getFacilityLockForApp<'a, >(&'a self, _arg_serial: i32, _arg_facility: &'a str, _arg_password: &'a str, _arg_serviceClass: i32, _arg_appId: &'a str) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#getIccCardStatus<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#getImsiForApp<'a, >(&'a self, _arg_serial: i32, _arg_aid: &'a str) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#getSimPhonebookCapacity<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#getSimPhonebookRecords<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
              #[deprecated = "use iccCloseLogicalChannelWithSessionInfo instead."]
              fn r#iccCloseLogicalChannel<'a, >(&'a self, _arg_serial: i32, _arg_channelId: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#iccIoForApp<'a, >(&'a self, _arg_serial: i32, _arg_iccIo: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_5_IccIo) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#iccOpenLogicalChannel<'a, >(&'a self, _arg_serial: i32, _arg_aid: &'a str, _arg_p2: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#iccTransmitApduBasicChannel<'a, >(&'a self, _arg_serial: i32, _arg_message: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_7_SimApdu) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#iccTransmitApduLogicalChannel<'a, >(&'a self, _arg_serial: i32, _arg_message: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_7_SimApdu) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#reportStkServiceIsRunning<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#requestIccSimAuthentication<'a, >(&'a self, _arg_serial: i32, _arg_authContext: i32, _arg_authData: &'a str, _arg_aid: &'a str) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#responseAcknowledgement<'a, >(&'a self) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#sendEnvelope<'a, >(&'a self, _arg_serial: i32, _arg_contents: &'a str) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#sendEnvelopeWithStatus<'a, >(&'a self, _arg_serial: i32, _arg_contents: &'a str) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#sendTerminalResponseToSim<'a, >(&'a self, _arg_serial: i32, _arg_contents: &'a str) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#setAllowedCarriers<'a, >(&'a self, _arg_serial: i32, _arg_carriers: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_CarrierRestrictions, _arg_multiSimPolicy: crate::mangled::_7_android_8_hardware_5_radio_3_sim_21_SimLockMultiSimPolicy) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#setCarrierInfoForImsiEncryption<'a, >(&'a self, _arg_serial: i32, _arg_imsiEncryptionInfo: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_18_ImsiEncryptionInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#setCdmaSubscriptionSource<'a, >(&'a self, _arg_serial: i32, _arg_cdmaSub: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#setFacilityLockForApp<'a, >(&'a self, _arg_serial: i32, _arg_facility: &'a str, _arg_lockState: bool, _arg_password: &'a str, _arg_serviceClass: i32, _arg_appId: &'a str) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#setResponseFunctions<'a, >(&'a self, _arg_radioSimResponse: &'a binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_3_sim_17_IRadioSimResponse>, _arg_radioSimIndication: &'a binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_IRadioSimIndication>) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#setSimCardPower<'a, >(&'a self, _arg_serial: i32, _arg_powerUp: crate::mangled::_7_android_8_hardware_5_radio_3_sim_14_CardPowerState) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#setUiccSubscription<'a, >(&'a self, _arg_serial: i32, _arg_uiccSub: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_SelectUiccSub) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#supplyIccPin2ForApp<'a, >(&'a self, _arg_serial: i32, _arg_pin2: &'a str, _arg_aid: &'a str) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#supplyIccPinForApp<'a, >(&'a self, _arg_serial: i32, _arg_pin: &'a str, _arg_aid: &'a str) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#supplyIccPuk2ForApp<'a, >(&'a self, _arg_serial: i32, _arg_puk2: &'a str, _arg_pin2: &'a str, _arg_aid: &'a str) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#supplyIccPukForApp<'a, >(&'a self, _arg_serial: i32, _arg_puk: &'a str, _arg_pin: &'a str, _arg_aid: &'a str) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#supplySimDepersonalization<'a, >(&'a self, _arg_serial: i32, _arg_persoType: crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_PersoSubstate, _arg_controlKey: &'a str) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#updateSimPhonebookRecords<'a, >(&'a self, _arg_serial: i32, _arg_recordInfo: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_PhonebookRecordInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#iccCloseLogicalChannelWithSessionInfo<'a, >(&'a self, _arg_serial: i32, _arg_sessionInfo: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_SessionInfo) -> binder::BoxFuture<'a, binder::Result<()>>;
              fn r#getInterfaceVersion<'a, >(&'a self) -> binder::BoxFuture<'a, binder::Result<i32>> {
                Box::pin(async move { Ok(VERSION) })
              }
            }
            #[::async_trait::async_trait]
            pub trait IRadioSimAsyncServer: binder::Interface + Send {
              fn get_descriptor() -> &'static str where Self: Sized { "android.hardware.radio.sim.IRadioSim" }
              async fn r#areUiccApplicationsEnabled<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
              async fn r#changeIccPin2ForApp<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_serial: i32, _arg_oldPin2: &'l1 str, _arg_newPin2: &'l2 str, _arg_aid: &'l3 str) -> binder::Result<()>;
              async fn r#changeIccPinForApp<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_serial: i32, _arg_oldPin: &'l1 str, _arg_newPin: &'l2 str, _arg_aid: &'l3 str) -> binder::Result<()>;
              async fn r#enableUiccApplications<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::Result<()>;
              async fn r#getAllowedCarriers<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
              async fn r#getCdmaSubscription<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
              async fn r#getCdmaSubscriptionSource<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
              async fn r#getFacilityLockForApp<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_serial: i32, _arg_facility: &'l1 str, _arg_password: &'l2 str, _arg_serviceClass: i32, _arg_appId: &'l3 str) -> binder::Result<()>;
              async fn r#getIccCardStatus<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
              async fn r#getImsiForApp<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_aid: &'l1 str) -> binder::Result<()>;
              async fn r#getSimPhonebookCapacity<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
              async fn r#getSimPhonebookRecords<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
              #[deprecated = "use iccCloseLogicalChannelWithSessionInfo instead."]
              async fn r#iccCloseLogicalChannel<'a, >(&'a self, _arg_serial: i32, _arg_channelId: i32) -> binder::Result<()>;
              async fn r#iccIoForApp<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_iccIo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_5_IccIo) -> binder::Result<()>;
              async fn r#iccOpenLogicalChannel<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_aid: &'l1 str, _arg_p2: i32) -> binder::Result<()>;
              async fn r#iccTransmitApduBasicChannel<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_message: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_7_SimApdu) -> binder::Result<()>;
              async fn r#iccTransmitApduLogicalChannel<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_message: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_7_SimApdu) -> binder::Result<()>;
              async fn r#reportStkServiceIsRunning<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()>;
              async fn r#requestIccSimAuthentication<'a, 'l1, 'l2, >(&'a self, _arg_serial: i32, _arg_authContext: i32, _arg_authData: &'l1 str, _arg_aid: &'l2 str) -> binder::Result<()>;
              async fn r#responseAcknowledgement<'a, >(&'a self) -> binder::Result<()>;
              async fn r#sendEnvelope<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_contents: &'l1 str) -> binder::Result<()>;
              async fn r#sendEnvelopeWithStatus<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_contents: &'l1 str) -> binder::Result<()>;
              async fn r#sendTerminalResponseToSim<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_contents: &'l1 str) -> binder::Result<()>;
              async fn r#setAllowedCarriers<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_carriers: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_CarrierRestrictions, _arg_multiSimPolicy: crate::mangled::_7_android_8_hardware_5_radio_3_sim_21_SimLockMultiSimPolicy) -> binder::Result<()>;
              async fn r#setCarrierInfoForImsiEncryption<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_imsiEncryptionInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_18_ImsiEncryptionInfo) -> binder::Result<()>;
              async fn r#setCdmaSubscriptionSource<'a, >(&'a self, _arg_serial: i32, _arg_cdmaSub: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource) -> binder::Result<()>;
              async fn r#setFacilityLockForApp<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_serial: i32, _arg_facility: &'l1 str, _arg_lockState: bool, _arg_password: &'l2 str, _arg_serviceClass: i32, _arg_appId: &'l3 str) -> binder::Result<()>;
              async fn r#setResponseFunctions<'a, 'l1, 'l2, >(&'a self, _arg_radioSimResponse: &'l1 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_3_sim_17_IRadioSimResponse>, _arg_radioSimIndication: &'l2 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_IRadioSimIndication>) -> binder::Result<()>;
              async fn r#setSimCardPower<'a, >(&'a self, _arg_serial: i32, _arg_powerUp: crate::mangled::_7_android_8_hardware_5_radio_3_sim_14_CardPowerState) -> binder::Result<()>;
              async fn r#setUiccSubscription<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_uiccSub: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_SelectUiccSub) -> binder::Result<()>;
              async fn r#supplyIccPin2ForApp<'a, 'l1, 'l2, >(&'a self, _arg_serial: i32, _arg_pin2: &'l1 str, _arg_aid: &'l2 str) -> binder::Result<()>;
              async fn r#supplyIccPinForApp<'a, 'l1, 'l2, >(&'a self, _arg_serial: i32, _arg_pin: &'l1 str, _arg_aid: &'l2 str) -> binder::Result<()>;
              async fn r#supplyIccPuk2ForApp<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_serial: i32, _arg_puk2: &'l1 str, _arg_pin2: &'l2 str, _arg_aid: &'l3 str) -> binder::Result<()>;
              async fn r#supplyIccPukForApp<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_serial: i32, _arg_puk: &'l1 str, _arg_pin: &'l2 str, _arg_aid: &'l3 str) -> binder::Result<()>;
              async fn r#supplySimDepersonalization<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_persoType: crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_PersoSubstate, _arg_controlKey: &'l1 str) -> binder::Result<()>;
              async fn r#updateSimPhonebookRecords<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_recordInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_PhonebookRecordInfo) -> binder::Result<()>;
              async fn r#iccCloseLogicalChannelWithSessionInfo<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_sessionInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_SessionInfo) -> binder::Result<()>;
            }
            impl BnRadioSim {
              /// Create a new async binder service.
              pub fn new_async_binder<T, R>(inner: T, rt: R, features: binder::BinderFeatures) -> binder::Strong<dyn IRadioSim>
              where
                T: IRadioSimAsyncServer + binder::Interface + Send + Sync + 'static,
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
                impl<T, R> IRadioSim for Wrapper<T, R>
                where
                  T: IRadioSimAsyncServer + Send + Sync + 'static,
                  R: binder::binder_impl::BinderAsyncRuntime + Send + Sync + 'static,
                {
                  fn r#areUiccApplicationsEnabled<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#areUiccApplicationsEnabled(_arg_serial))
                  }
                  fn r#changeIccPin2ForApp<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_serial: i32, _arg_oldPin2: &'l1 str, _arg_newPin2: &'l2 str, _arg_aid: &'l3 str) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#changeIccPin2ForApp(_arg_serial, _arg_oldPin2, _arg_newPin2, _arg_aid))
                  }
                  fn r#changeIccPinForApp<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_serial: i32, _arg_oldPin: &'l1 str, _arg_newPin: &'l2 str, _arg_aid: &'l3 str) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#changeIccPinForApp(_arg_serial, _arg_oldPin, _arg_newPin, _arg_aid))
                  }
                  fn r#enableUiccApplications<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#enableUiccApplications(_arg_serial, _arg_enable))
                  }
                  fn r#getAllowedCarriers<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#getAllowedCarriers(_arg_serial))
                  }
                  fn r#getCdmaSubscription<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#getCdmaSubscription(_arg_serial))
                  }
                  fn r#getCdmaSubscriptionSource<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#getCdmaSubscriptionSource(_arg_serial))
                  }
                  fn r#getFacilityLockForApp<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_serial: i32, _arg_facility: &'l1 str, _arg_password: &'l2 str, _arg_serviceClass: i32, _arg_appId: &'l3 str) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#getFacilityLockForApp(_arg_serial, _arg_facility, _arg_password, _arg_serviceClass, _arg_appId))
                  }
                  fn r#getIccCardStatus<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#getIccCardStatus(_arg_serial))
                  }
                  fn r#getImsiForApp<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_aid: &'l1 str) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#getImsiForApp(_arg_serial, _arg_aid))
                  }
                  fn r#getSimPhonebookCapacity<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#getSimPhonebookCapacity(_arg_serial))
                  }
                  fn r#getSimPhonebookRecords<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#getSimPhonebookRecords(_arg_serial))
                  }
                  fn r#iccCloseLogicalChannel<'a, >(&'a self, _arg_serial: i32, _arg_channelId: i32) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#iccCloseLogicalChannel(_arg_serial, _arg_channelId))
                  }
                  fn r#iccIoForApp<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_iccIo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_5_IccIo) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#iccIoForApp(_arg_serial, _arg_iccIo))
                  }
                  fn r#iccOpenLogicalChannel<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_aid: &'l1 str, _arg_p2: i32) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#iccOpenLogicalChannel(_arg_serial, _arg_aid, _arg_p2))
                  }
                  fn r#iccTransmitApduBasicChannel<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_message: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_7_SimApdu) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#iccTransmitApduBasicChannel(_arg_serial, _arg_message))
                  }
                  fn r#iccTransmitApduLogicalChannel<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_message: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_7_SimApdu) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#iccTransmitApduLogicalChannel(_arg_serial, _arg_message))
                  }
                  fn r#reportStkServiceIsRunning<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#reportStkServiceIsRunning(_arg_serial))
                  }
                  fn r#requestIccSimAuthentication<'a, 'l1, 'l2, >(&'a self, _arg_serial: i32, _arg_authContext: i32, _arg_authData: &'l1 str, _arg_aid: &'l2 str) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#requestIccSimAuthentication(_arg_serial, _arg_authContext, _arg_authData, _arg_aid))
                  }
                  fn r#responseAcknowledgement<'a, >(&'a self) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#responseAcknowledgement())
                  }
                  fn r#sendEnvelope<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_contents: &'l1 str) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#sendEnvelope(_arg_serial, _arg_contents))
                  }
                  fn r#sendEnvelopeWithStatus<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_contents: &'l1 str) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#sendEnvelopeWithStatus(_arg_serial, _arg_contents))
                  }
                  fn r#sendTerminalResponseToSim<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_contents: &'l1 str) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#sendTerminalResponseToSim(_arg_serial, _arg_contents))
                  }
                  fn r#setAllowedCarriers<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_carriers: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_CarrierRestrictions, _arg_multiSimPolicy: crate::mangled::_7_android_8_hardware_5_radio_3_sim_21_SimLockMultiSimPolicy) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#setAllowedCarriers(_arg_serial, _arg_carriers, _arg_multiSimPolicy))
                  }
                  fn r#setCarrierInfoForImsiEncryption<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_imsiEncryptionInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_18_ImsiEncryptionInfo) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#setCarrierInfoForImsiEncryption(_arg_serial, _arg_imsiEncryptionInfo))
                  }
                  fn r#setCdmaSubscriptionSource<'a, >(&'a self, _arg_serial: i32, _arg_cdmaSub: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#setCdmaSubscriptionSource(_arg_serial, _arg_cdmaSub))
                  }
                  fn r#setFacilityLockForApp<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_serial: i32, _arg_facility: &'l1 str, _arg_lockState: bool, _arg_password: &'l2 str, _arg_serviceClass: i32, _arg_appId: &'l3 str) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#setFacilityLockForApp(_arg_serial, _arg_facility, _arg_lockState, _arg_password, _arg_serviceClass, _arg_appId))
                  }
                  fn r#setResponseFunctions<'a, 'l1, 'l2, >(&'a self, _arg_radioSimResponse: &'l1 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_3_sim_17_IRadioSimResponse>, _arg_radioSimIndication: &'l2 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_IRadioSimIndication>) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#setResponseFunctions(_arg_radioSimResponse, _arg_radioSimIndication))
                  }
                  fn r#setSimCardPower<'a, >(&'a self, _arg_serial: i32, _arg_powerUp: crate::mangled::_7_android_8_hardware_5_radio_3_sim_14_CardPowerState) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#setSimCardPower(_arg_serial, _arg_powerUp))
                  }
                  fn r#setUiccSubscription<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_uiccSub: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_SelectUiccSub) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#setUiccSubscription(_arg_serial, _arg_uiccSub))
                  }
                  fn r#supplyIccPin2ForApp<'a, 'l1, 'l2, >(&'a self, _arg_serial: i32, _arg_pin2: &'l1 str, _arg_aid: &'l2 str) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#supplyIccPin2ForApp(_arg_serial, _arg_pin2, _arg_aid))
                  }
                  fn r#supplyIccPinForApp<'a, 'l1, 'l2, >(&'a self, _arg_serial: i32, _arg_pin: &'l1 str, _arg_aid: &'l2 str) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#supplyIccPinForApp(_arg_serial, _arg_pin, _arg_aid))
                  }
                  fn r#supplyIccPuk2ForApp<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_serial: i32, _arg_puk2: &'l1 str, _arg_pin2: &'l2 str, _arg_aid: &'l3 str) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#supplyIccPuk2ForApp(_arg_serial, _arg_puk2, _arg_pin2, _arg_aid))
                  }
                  fn r#supplyIccPukForApp<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_serial: i32, _arg_puk: &'l1 str, _arg_pin: &'l2 str, _arg_aid: &'l3 str) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#supplyIccPukForApp(_arg_serial, _arg_puk, _arg_pin, _arg_aid))
                  }
                  fn r#supplySimDepersonalization<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_persoType: crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_PersoSubstate, _arg_controlKey: &'l1 str) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#supplySimDepersonalization(_arg_serial, _arg_persoType, _arg_controlKey))
                  }
                  fn r#updateSimPhonebookRecords<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_recordInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_PhonebookRecordInfo) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#updateSimPhonebookRecords(_arg_serial, _arg_recordInfo))
                  }
                  fn r#iccCloseLogicalChannelWithSessionInfo<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_sessionInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_SessionInfo) -> binder::Result<()> {
                    self._rt.block_on(self._inner.r#iccCloseLogicalChannelWithSessionInfo(_arg_serial, _arg_sessionInfo))
                  }
                  fn try_as_async_server(&self) -> Option<&(dyn IRadioSimAsyncServer + Send + Sync)> {
                    Some(&self._inner)
                  }
                }
                let wrapped = Wrapper { _inner: inner, _rt: rt };
                Self::new_binder(wrapped, features)
              }
              pub fn try_into_local_async<P: binder::BinderAsyncPool + 'static>(_native: binder::binder_impl::Binder<Self>) -> Option<binder::Strong<dyn IRadioSimAsync<P>>> {
                struct Wrapper {
                  _native: binder::binder_impl::Binder<BnRadioSim>
                }
                impl binder::Interface for Wrapper {}
                impl<P: binder::BinderAsyncPool> IRadioSimAsync<P> for Wrapper {
                  fn r#areUiccApplicationsEnabled<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#areUiccApplicationsEnabled(_arg_serial))
                  }
                  fn r#changeIccPin2ForApp<'a, >(&'a self, _arg_serial: i32, _arg_oldPin2: &'a str, _arg_newPin2: &'a str, _arg_aid: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#changeIccPin2ForApp(_arg_serial, _arg_oldPin2, _arg_newPin2, _arg_aid))
                  }
                  fn r#changeIccPinForApp<'a, >(&'a self, _arg_serial: i32, _arg_oldPin: &'a str, _arg_newPin: &'a str, _arg_aid: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#changeIccPinForApp(_arg_serial, _arg_oldPin, _arg_newPin, _arg_aid))
                  }
                  fn r#enableUiccApplications<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#enableUiccApplications(_arg_serial, _arg_enable))
                  }
                  fn r#getAllowedCarriers<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#getAllowedCarriers(_arg_serial))
                  }
                  fn r#getCdmaSubscription<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#getCdmaSubscription(_arg_serial))
                  }
                  fn r#getCdmaSubscriptionSource<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#getCdmaSubscriptionSource(_arg_serial))
                  }
                  fn r#getFacilityLockForApp<'a, >(&'a self, _arg_serial: i32, _arg_facility: &'a str, _arg_password: &'a str, _arg_serviceClass: i32, _arg_appId: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#getFacilityLockForApp(_arg_serial, _arg_facility, _arg_password, _arg_serviceClass, _arg_appId))
                  }
                  fn r#getIccCardStatus<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#getIccCardStatus(_arg_serial))
                  }
                  fn r#getImsiForApp<'a, >(&'a self, _arg_serial: i32, _arg_aid: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#getImsiForApp(_arg_serial, _arg_aid))
                  }
                  fn r#getSimPhonebookCapacity<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#getSimPhonebookCapacity(_arg_serial))
                  }
                  fn r#getSimPhonebookRecords<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#getSimPhonebookRecords(_arg_serial))
                  }
                  fn r#iccCloseLogicalChannel<'a, >(&'a self, _arg_serial: i32, _arg_channelId: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#iccCloseLogicalChannel(_arg_serial, _arg_channelId))
                  }
                  fn r#iccIoForApp<'a, >(&'a self, _arg_serial: i32, _arg_iccIo: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_5_IccIo) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#iccIoForApp(_arg_serial, _arg_iccIo))
                  }
                  fn r#iccOpenLogicalChannel<'a, >(&'a self, _arg_serial: i32, _arg_aid: &'a str, _arg_p2: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#iccOpenLogicalChannel(_arg_serial, _arg_aid, _arg_p2))
                  }
                  fn r#iccTransmitApduBasicChannel<'a, >(&'a self, _arg_serial: i32, _arg_message: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_7_SimApdu) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#iccTransmitApduBasicChannel(_arg_serial, _arg_message))
                  }
                  fn r#iccTransmitApduLogicalChannel<'a, >(&'a self, _arg_serial: i32, _arg_message: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_7_SimApdu) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#iccTransmitApduLogicalChannel(_arg_serial, _arg_message))
                  }
                  fn r#reportStkServiceIsRunning<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#reportStkServiceIsRunning(_arg_serial))
                  }
                  fn r#requestIccSimAuthentication<'a, >(&'a self, _arg_serial: i32, _arg_authContext: i32, _arg_authData: &'a str, _arg_aid: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#requestIccSimAuthentication(_arg_serial, _arg_authContext, _arg_authData, _arg_aid))
                  }
                  fn r#responseAcknowledgement<'a, >(&'a self) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#responseAcknowledgement())
                  }
                  fn r#sendEnvelope<'a, >(&'a self, _arg_serial: i32, _arg_contents: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#sendEnvelope(_arg_serial, _arg_contents))
                  }
                  fn r#sendEnvelopeWithStatus<'a, >(&'a self, _arg_serial: i32, _arg_contents: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#sendEnvelopeWithStatus(_arg_serial, _arg_contents))
                  }
                  fn r#sendTerminalResponseToSim<'a, >(&'a self, _arg_serial: i32, _arg_contents: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#sendTerminalResponseToSim(_arg_serial, _arg_contents))
                  }
                  fn r#setAllowedCarriers<'a, >(&'a self, _arg_serial: i32, _arg_carriers: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_CarrierRestrictions, _arg_multiSimPolicy: crate::mangled::_7_android_8_hardware_5_radio_3_sim_21_SimLockMultiSimPolicy) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#setAllowedCarriers(_arg_serial, _arg_carriers, _arg_multiSimPolicy))
                  }
                  fn r#setCarrierInfoForImsiEncryption<'a, >(&'a self, _arg_serial: i32, _arg_imsiEncryptionInfo: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_18_ImsiEncryptionInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#setCarrierInfoForImsiEncryption(_arg_serial, _arg_imsiEncryptionInfo))
                  }
                  fn r#setCdmaSubscriptionSource<'a, >(&'a self, _arg_serial: i32, _arg_cdmaSub: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#setCdmaSubscriptionSource(_arg_serial, _arg_cdmaSub))
                  }
                  fn r#setFacilityLockForApp<'a, >(&'a self, _arg_serial: i32, _arg_facility: &'a str, _arg_lockState: bool, _arg_password: &'a str, _arg_serviceClass: i32, _arg_appId: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#setFacilityLockForApp(_arg_serial, _arg_facility, _arg_lockState, _arg_password, _arg_serviceClass, _arg_appId))
                  }
                  fn r#setResponseFunctions<'a, >(&'a self, _arg_radioSimResponse: &'a binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_3_sim_17_IRadioSimResponse>, _arg_radioSimIndication: &'a binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_IRadioSimIndication>) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#setResponseFunctions(_arg_radioSimResponse, _arg_radioSimIndication))
                  }
                  fn r#setSimCardPower<'a, >(&'a self, _arg_serial: i32, _arg_powerUp: crate::mangled::_7_android_8_hardware_5_radio_3_sim_14_CardPowerState) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#setSimCardPower(_arg_serial, _arg_powerUp))
                  }
                  fn r#setUiccSubscription<'a, >(&'a self, _arg_serial: i32, _arg_uiccSub: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_SelectUiccSub) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#setUiccSubscription(_arg_serial, _arg_uiccSub))
                  }
                  fn r#supplyIccPin2ForApp<'a, >(&'a self, _arg_serial: i32, _arg_pin2: &'a str, _arg_aid: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#supplyIccPin2ForApp(_arg_serial, _arg_pin2, _arg_aid))
                  }
                  fn r#supplyIccPinForApp<'a, >(&'a self, _arg_serial: i32, _arg_pin: &'a str, _arg_aid: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#supplyIccPinForApp(_arg_serial, _arg_pin, _arg_aid))
                  }
                  fn r#supplyIccPuk2ForApp<'a, >(&'a self, _arg_serial: i32, _arg_puk2: &'a str, _arg_pin2: &'a str, _arg_aid: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#supplyIccPuk2ForApp(_arg_serial, _arg_puk2, _arg_pin2, _arg_aid))
                  }
                  fn r#supplyIccPukForApp<'a, >(&'a self, _arg_serial: i32, _arg_puk: &'a str, _arg_pin: &'a str, _arg_aid: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#supplyIccPukForApp(_arg_serial, _arg_puk, _arg_pin, _arg_aid))
                  }
                  fn r#supplySimDepersonalization<'a, >(&'a self, _arg_serial: i32, _arg_persoType: crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_PersoSubstate, _arg_controlKey: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#supplySimDepersonalization(_arg_serial, _arg_persoType, _arg_controlKey))
                  }
                  fn r#updateSimPhonebookRecords<'a, >(&'a self, _arg_serial: i32, _arg_recordInfo: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_PhonebookRecordInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#updateSimPhonebookRecords(_arg_serial, _arg_recordInfo))
                  }
                  fn r#iccCloseLogicalChannelWithSessionInfo<'a, >(&'a self, _arg_serial: i32, _arg_sessionInfo: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_SessionInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
                    Box::pin(self._native.try_as_async_server().unwrap().r#iccCloseLogicalChannelWithSessionInfo(_arg_serial, _arg_sessionInfo))
                  }
                }
                if _native.try_as_async_server().is_some() {
                  Some(binder::Strong::new(Box::new(Wrapper { _native }) as Box<dyn IRadioSimAsync<P>>))
                } else {
                  None
                }
              }
            }
            pub mod transactions {
              pub const r#areUiccApplicationsEnabled: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 0;
              pub const r#changeIccPin2ForApp: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 1;
              pub const r#changeIccPinForApp: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 2;
              pub const r#enableUiccApplications: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 3;
              pub const r#getAllowedCarriers: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 4;
              pub const r#getCdmaSubscription: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 5;
              pub const r#getCdmaSubscriptionSource: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 6;
              pub const r#getFacilityLockForApp: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 7;
              pub const r#getIccCardStatus: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 8;
              pub const r#getImsiForApp: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 9;
              pub const r#getSimPhonebookCapacity: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 10;
              pub const r#getSimPhonebookRecords: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 11;
              pub const r#iccCloseLogicalChannel: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 12;
              pub const r#iccIoForApp: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 13;
              pub const r#iccOpenLogicalChannel: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 14;
              pub const r#iccTransmitApduBasicChannel: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 15;
              pub const r#iccTransmitApduLogicalChannel: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 16;
              pub const r#reportStkServiceIsRunning: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 17;
              pub const r#requestIccSimAuthentication: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 18;
              pub const r#responseAcknowledgement: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 19;
              pub const r#sendEnvelope: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 20;
              pub const r#sendEnvelopeWithStatus: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 21;
              pub const r#sendTerminalResponseToSim: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 22;
              pub const r#setAllowedCarriers: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 23;
              pub const r#setCarrierInfoForImsiEncryption: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 24;
              pub const r#setCdmaSubscriptionSource: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 25;
              pub const r#setFacilityLockForApp: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 26;
              pub const r#setResponseFunctions: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 27;
              pub const r#setSimCardPower: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 28;
              pub const r#setUiccSubscription: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 29;
              pub const r#supplyIccPin2ForApp: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 30;
              pub const r#supplyIccPinForApp: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 31;
              pub const r#supplyIccPuk2ForApp: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 32;
              pub const r#supplyIccPukForApp: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 33;
              pub const r#supplySimDepersonalization: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 34;
              pub const r#updateSimPhonebookRecords: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 35;
              pub const r#iccCloseLogicalChannelWithSessionInfo: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 36;
              pub const r#getInterfaceVersion: binder::binder_impl::TransactionCode = binder::binder_impl::FIRST_CALL_TRANSACTION + 16777214;
            }
            pub const VERSION: i32 = 3;
            impl BpRadioSim {
              fn build_parcel_areUiccApplicationsEnabled(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(&_arg_serial)?;
                Ok(aidl_data)
              }
              fn read_response_areUiccApplicationsEnabled(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_changeIccPin2ForApp(&self, _arg_serial: i32, _arg_oldPin2: &str, _arg_newPin2: &str, _arg_aid: &str) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(&_arg_serial)?;
                aidl_data.write(_arg_oldPin2)?;
                aidl_data.write(_arg_newPin2)?;
                aidl_data.write(_arg_aid)?;
                Ok(aidl_data)
              }
              fn read_response_changeIccPin2ForApp(&self, _arg_serial: i32, _arg_oldPin2: &str, _arg_newPin2: &str, _arg_aid: &str, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_changeIccPinForApp(&self, _arg_serial: i32, _arg_oldPin: &str, _arg_newPin: &str, _arg_aid: &str) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(&_arg_serial)?;
                aidl_data.write(_arg_oldPin)?;
                aidl_data.write(_arg_newPin)?;
                aidl_data.write(_arg_aid)?;
                Ok(aidl_data)
              }
              fn read_response_changeIccPinForApp(&self, _arg_serial: i32, _arg_oldPin: &str, _arg_newPin: &str, _arg_aid: &str, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_enableUiccApplications(&self, _arg_serial: i32, _arg_enable: bool) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(&_arg_serial)?;
                aidl_data.write(&_arg_enable)?;
                Ok(aidl_data)
              }
              fn read_response_enableUiccApplications(&self, _arg_serial: i32, _arg_enable: bool, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_getAllowedCarriers(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(&_arg_serial)?;
                Ok(aidl_data)
              }
              fn read_response_getAllowedCarriers(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_getCdmaSubscription(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(&_arg_serial)?;
                Ok(aidl_data)
              }
              fn read_response_getCdmaSubscription(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_getCdmaSubscriptionSource(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(&_arg_serial)?;
                Ok(aidl_data)
              }
              fn read_response_getCdmaSubscriptionSource(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_getFacilityLockForApp(&self, _arg_serial: i32, _arg_facility: &str, _arg_password: &str, _arg_serviceClass: i32, _arg_appId: &str) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(&_arg_serial)?;
                aidl_data.write(_arg_facility)?;
                aidl_data.write(_arg_password)?;
                aidl_data.write(&_arg_serviceClass)?;
                aidl_data.write(_arg_appId)?;
                Ok(aidl_data)
              }
              fn read_response_getFacilityLockForApp(&self, _arg_serial: i32, _arg_facility: &str, _arg_password: &str, _arg_serviceClass: i32, _arg_appId: &str, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_getIccCardStatus(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(&_arg_serial)?;
                Ok(aidl_data)
              }
              fn read_response_getIccCardStatus(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_getImsiForApp(&self, _arg_serial: i32, _arg_aid: &str) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(&_arg_serial)?;
                aidl_data.write(_arg_aid)?;
                Ok(aidl_data)
              }
              fn read_response_getImsiForApp(&self, _arg_serial: i32, _arg_aid: &str, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_getSimPhonebookCapacity(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(&_arg_serial)?;
                Ok(aidl_data)
              }
              fn read_response_getSimPhonebookCapacity(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_getSimPhonebookRecords(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(&_arg_serial)?;
                Ok(aidl_data)
              }
              fn read_response_getSimPhonebookRecords(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_iccCloseLogicalChannel(&self, _arg_serial: i32, _arg_channelId: i32) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(&_arg_serial)?;
                aidl_data.write(&_arg_channelId)?;
                Ok(aidl_data)
              }
              fn read_response_iccCloseLogicalChannel(&self, _arg_serial: i32, _arg_channelId: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_iccIoForApp(&self, _arg_serial: i32, _arg_iccIo: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_5_IccIo) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(&_arg_serial)?;
                aidl_data.write(_arg_iccIo)?;
                Ok(aidl_data)
              }
              fn read_response_iccIoForApp(&self, _arg_serial: i32, _arg_iccIo: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_5_IccIo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_iccOpenLogicalChannel(&self, _arg_serial: i32, _arg_aid: &str, _arg_p2: i32) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(&_arg_serial)?;
                aidl_data.write(_arg_aid)?;
                aidl_data.write(&_arg_p2)?;
                Ok(aidl_data)
              }
              fn read_response_iccOpenLogicalChannel(&self, _arg_serial: i32, _arg_aid: &str, _arg_p2: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_iccTransmitApduBasicChannel(&self, _arg_serial: i32, _arg_message: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_7_SimApdu) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(&_arg_serial)?;
                aidl_data.write(_arg_message)?;
                Ok(aidl_data)
              }
              fn read_response_iccTransmitApduBasicChannel(&self, _arg_serial: i32, _arg_message: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_7_SimApdu, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_iccTransmitApduLogicalChannel(&self, _arg_serial: i32, _arg_message: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_7_SimApdu) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(&_arg_serial)?;
                aidl_data.write(_arg_message)?;
                Ok(aidl_data)
              }
              fn read_response_iccTransmitApduLogicalChannel(&self, _arg_serial: i32, _arg_message: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_7_SimApdu, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_reportStkServiceIsRunning(&self, _arg_serial: i32) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(&_arg_serial)?;
                Ok(aidl_data)
              }
              fn read_response_reportStkServiceIsRunning(&self, _arg_serial: i32, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_requestIccSimAuthentication(&self, _arg_serial: i32, _arg_authContext: i32, _arg_authData: &str, _arg_aid: &str) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(&_arg_serial)?;
                aidl_data.write(&_arg_authContext)?;
                aidl_data.write(_arg_authData)?;
                aidl_data.write(_arg_aid)?;
                Ok(aidl_data)
              }
              fn read_response_requestIccSimAuthentication(&self, _arg_serial: i32, _arg_authContext: i32, _arg_authData: &str, _arg_aid: &str, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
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
              fn build_parcel_sendEnvelope(&self, _arg_serial: i32, _arg_contents: &str) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(&_arg_serial)?;
                aidl_data.write(_arg_contents)?;
                Ok(aidl_data)
              }
              fn read_response_sendEnvelope(&self, _arg_serial: i32, _arg_contents: &str, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_sendEnvelopeWithStatus(&self, _arg_serial: i32, _arg_contents: &str) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(&_arg_serial)?;
                aidl_data.write(_arg_contents)?;
                Ok(aidl_data)
              }
              fn read_response_sendEnvelopeWithStatus(&self, _arg_serial: i32, _arg_contents: &str, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_sendTerminalResponseToSim(&self, _arg_serial: i32, _arg_contents: &str) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(&_arg_serial)?;
                aidl_data.write(_arg_contents)?;
                Ok(aidl_data)
              }
              fn read_response_sendTerminalResponseToSim(&self, _arg_serial: i32, _arg_contents: &str, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_setAllowedCarriers(&self, _arg_serial: i32, _arg_carriers: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_CarrierRestrictions, _arg_multiSimPolicy: crate::mangled::_7_android_8_hardware_5_radio_3_sim_21_SimLockMultiSimPolicy) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(&_arg_serial)?;
                aidl_data.write(_arg_carriers)?;
                aidl_data.write(&_arg_multiSimPolicy)?;
                Ok(aidl_data)
              }
              fn read_response_setAllowedCarriers(&self, _arg_serial: i32, _arg_carriers: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_CarrierRestrictions, _arg_multiSimPolicy: crate::mangled::_7_android_8_hardware_5_radio_3_sim_21_SimLockMultiSimPolicy, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_setCarrierInfoForImsiEncryption(&self, _arg_serial: i32, _arg_imsiEncryptionInfo: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_18_ImsiEncryptionInfo) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(&_arg_serial)?;
                aidl_data.write(_arg_imsiEncryptionInfo)?;
                Ok(aidl_data)
              }
              fn read_response_setCarrierInfoForImsiEncryption(&self, _arg_serial: i32, _arg_imsiEncryptionInfo: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_18_ImsiEncryptionInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_setCdmaSubscriptionSource(&self, _arg_serial: i32, _arg_cdmaSub: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(&_arg_serial)?;
                aidl_data.write(&_arg_cdmaSub)?;
                Ok(aidl_data)
              }
              fn read_response_setCdmaSubscriptionSource(&self, _arg_serial: i32, _arg_cdmaSub: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_setFacilityLockForApp(&self, _arg_serial: i32, _arg_facility: &str, _arg_lockState: bool, _arg_password: &str, _arg_serviceClass: i32, _arg_appId: &str) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(&_arg_serial)?;
                aidl_data.write(_arg_facility)?;
                aidl_data.write(&_arg_lockState)?;
                aidl_data.write(_arg_password)?;
                aidl_data.write(&_arg_serviceClass)?;
                aidl_data.write(_arg_appId)?;
                Ok(aidl_data)
              }
              fn read_response_setFacilityLockForApp(&self, _arg_serial: i32, _arg_facility: &str, _arg_lockState: bool, _arg_password: &str, _arg_serviceClass: i32, _arg_appId: &str, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_setResponseFunctions(&self, _arg_radioSimResponse: &binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_3_sim_17_IRadioSimResponse>, _arg_radioSimIndication: &binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_IRadioSimIndication>) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(_arg_radioSimResponse)?;
                aidl_data.write(_arg_radioSimIndication)?;
                Ok(aidl_data)
              }
              fn read_response_setResponseFunctions(&self, _arg_radioSimResponse: &binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_3_sim_17_IRadioSimResponse>, _arg_radioSimIndication: &binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_IRadioSimIndication>, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_setSimCardPower(&self, _arg_serial: i32, _arg_powerUp: crate::mangled::_7_android_8_hardware_5_radio_3_sim_14_CardPowerState) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(&_arg_serial)?;
                aidl_data.write(&_arg_powerUp)?;
                Ok(aidl_data)
              }
              fn read_response_setSimCardPower(&self, _arg_serial: i32, _arg_powerUp: crate::mangled::_7_android_8_hardware_5_radio_3_sim_14_CardPowerState, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_setUiccSubscription(&self, _arg_serial: i32, _arg_uiccSub: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_SelectUiccSub) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(&_arg_serial)?;
                aidl_data.write(_arg_uiccSub)?;
                Ok(aidl_data)
              }
              fn read_response_setUiccSubscription(&self, _arg_serial: i32, _arg_uiccSub: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_SelectUiccSub, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_supplyIccPin2ForApp(&self, _arg_serial: i32, _arg_pin2: &str, _arg_aid: &str) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(&_arg_serial)?;
                aidl_data.write(_arg_pin2)?;
                aidl_data.write(_arg_aid)?;
                Ok(aidl_data)
              }
              fn read_response_supplyIccPin2ForApp(&self, _arg_serial: i32, _arg_pin2: &str, _arg_aid: &str, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_supplyIccPinForApp(&self, _arg_serial: i32, _arg_pin: &str, _arg_aid: &str) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(&_arg_serial)?;
                aidl_data.write(_arg_pin)?;
                aidl_data.write(_arg_aid)?;
                Ok(aidl_data)
              }
              fn read_response_supplyIccPinForApp(&self, _arg_serial: i32, _arg_pin: &str, _arg_aid: &str, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_supplyIccPuk2ForApp(&self, _arg_serial: i32, _arg_puk2: &str, _arg_pin2: &str, _arg_aid: &str) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(&_arg_serial)?;
                aidl_data.write(_arg_puk2)?;
                aidl_data.write(_arg_pin2)?;
                aidl_data.write(_arg_aid)?;
                Ok(aidl_data)
              }
              fn read_response_supplyIccPuk2ForApp(&self, _arg_serial: i32, _arg_puk2: &str, _arg_pin2: &str, _arg_aid: &str, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_supplyIccPukForApp(&self, _arg_serial: i32, _arg_puk: &str, _arg_pin: &str, _arg_aid: &str) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(&_arg_serial)?;
                aidl_data.write(_arg_puk)?;
                aidl_data.write(_arg_pin)?;
                aidl_data.write(_arg_aid)?;
                Ok(aidl_data)
              }
              fn read_response_supplyIccPukForApp(&self, _arg_serial: i32, _arg_puk: &str, _arg_pin: &str, _arg_aid: &str, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_supplySimDepersonalization(&self, _arg_serial: i32, _arg_persoType: crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_PersoSubstate, _arg_controlKey: &str) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(&_arg_serial)?;
                aidl_data.write(&_arg_persoType)?;
                aidl_data.write(_arg_controlKey)?;
                Ok(aidl_data)
              }
              fn read_response_supplySimDepersonalization(&self, _arg_serial: i32, _arg_persoType: crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_PersoSubstate, _arg_controlKey: &str, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_updateSimPhonebookRecords(&self, _arg_serial: i32, _arg_recordInfo: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_PhonebookRecordInfo) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(&_arg_serial)?;
                aidl_data.write(_arg_recordInfo)?;
                Ok(aidl_data)
              }
              fn read_response_updateSimPhonebookRecords(&self, _arg_serial: i32, _arg_recordInfo: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_PhonebookRecordInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
                let _aidl_reply = _aidl_reply?;
                Ok(())
              }
              fn build_parcel_iccCloseLogicalChannelWithSessionInfo(&self, _arg_serial: i32, _arg_sessionInfo: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_SessionInfo) -> binder::Result<binder::binder_impl::Parcel> {
                let mut aidl_data = self.binder.prepare_transact()?;
                aidl_data.write(&_arg_serial)?;
                aidl_data.write(_arg_sessionInfo)?;
                Ok(aidl_data)
              }
              fn read_response_iccCloseLogicalChannelWithSessionInfo(&self, _arg_serial: i32, _arg_sessionInfo: &crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_SessionInfo, _aidl_reply: core::result::Result<binder::binder_impl::Parcel, binder::StatusCode>) -> binder::Result<()> {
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
            impl IRadioSim for BpRadioSim {
              fn r#areUiccApplicationsEnabled<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_areUiccApplicationsEnabled(_arg_serial)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#areUiccApplicationsEnabled, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_areUiccApplicationsEnabled(_arg_serial, _aidl_reply)
              }
              fn r#changeIccPin2ForApp<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_serial: i32, _arg_oldPin2: &'l1 str, _arg_newPin2: &'l2 str, _arg_aid: &'l3 str) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_changeIccPin2ForApp(_arg_serial, _arg_oldPin2, _arg_newPin2, _arg_aid)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#changeIccPin2ForApp, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_changeIccPin2ForApp(_arg_serial, _arg_oldPin2, _arg_newPin2, _arg_aid, _aidl_reply)
              }
              fn r#changeIccPinForApp<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_serial: i32, _arg_oldPin: &'l1 str, _arg_newPin: &'l2 str, _arg_aid: &'l3 str) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_changeIccPinForApp(_arg_serial, _arg_oldPin, _arg_newPin, _arg_aid)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#changeIccPinForApp, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_changeIccPinForApp(_arg_serial, _arg_oldPin, _arg_newPin, _arg_aid, _aidl_reply)
              }
              fn r#enableUiccApplications<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_enableUiccApplications(_arg_serial, _arg_enable)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#enableUiccApplications, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_enableUiccApplications(_arg_serial, _arg_enable, _aidl_reply)
              }
              fn r#getAllowedCarriers<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_getAllowedCarriers(_arg_serial)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#getAllowedCarriers, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_getAllowedCarriers(_arg_serial, _aidl_reply)
              }
              fn r#getCdmaSubscription<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_getCdmaSubscription(_arg_serial)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#getCdmaSubscription, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_getCdmaSubscription(_arg_serial, _aidl_reply)
              }
              fn r#getCdmaSubscriptionSource<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_getCdmaSubscriptionSource(_arg_serial)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#getCdmaSubscriptionSource, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_getCdmaSubscriptionSource(_arg_serial, _aidl_reply)
              }
              fn r#getFacilityLockForApp<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_serial: i32, _arg_facility: &'l1 str, _arg_password: &'l2 str, _arg_serviceClass: i32, _arg_appId: &'l3 str) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_getFacilityLockForApp(_arg_serial, _arg_facility, _arg_password, _arg_serviceClass, _arg_appId)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#getFacilityLockForApp, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_getFacilityLockForApp(_arg_serial, _arg_facility, _arg_password, _arg_serviceClass, _arg_appId, _aidl_reply)
              }
              fn r#getIccCardStatus<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_getIccCardStatus(_arg_serial)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#getIccCardStatus, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_getIccCardStatus(_arg_serial, _aidl_reply)
              }
              fn r#getImsiForApp<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_aid: &'l1 str) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_getImsiForApp(_arg_serial, _arg_aid)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#getImsiForApp, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_getImsiForApp(_arg_serial, _arg_aid, _aidl_reply)
              }
              fn r#getSimPhonebookCapacity<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_getSimPhonebookCapacity(_arg_serial)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#getSimPhonebookCapacity, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_getSimPhonebookCapacity(_arg_serial, _aidl_reply)
              }
              fn r#getSimPhonebookRecords<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_getSimPhonebookRecords(_arg_serial)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#getSimPhonebookRecords, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_getSimPhonebookRecords(_arg_serial, _aidl_reply)
              }
              fn r#iccCloseLogicalChannel<'a, >(&'a self, _arg_serial: i32, _arg_channelId: i32) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_iccCloseLogicalChannel(_arg_serial, _arg_channelId)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#iccCloseLogicalChannel, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_iccCloseLogicalChannel(_arg_serial, _arg_channelId, _aidl_reply)
              }
              fn r#iccIoForApp<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_iccIo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_5_IccIo) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_iccIoForApp(_arg_serial, _arg_iccIo)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#iccIoForApp, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_iccIoForApp(_arg_serial, _arg_iccIo, _aidl_reply)
              }
              fn r#iccOpenLogicalChannel<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_aid: &'l1 str, _arg_p2: i32) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_iccOpenLogicalChannel(_arg_serial, _arg_aid, _arg_p2)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#iccOpenLogicalChannel, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_iccOpenLogicalChannel(_arg_serial, _arg_aid, _arg_p2, _aidl_reply)
              }
              fn r#iccTransmitApduBasicChannel<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_message: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_7_SimApdu) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_iccTransmitApduBasicChannel(_arg_serial, _arg_message)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#iccTransmitApduBasicChannel, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_iccTransmitApduBasicChannel(_arg_serial, _arg_message, _aidl_reply)
              }
              fn r#iccTransmitApduLogicalChannel<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_message: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_7_SimApdu) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_iccTransmitApduLogicalChannel(_arg_serial, _arg_message)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#iccTransmitApduLogicalChannel, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_iccTransmitApduLogicalChannel(_arg_serial, _arg_message, _aidl_reply)
              }
              fn r#reportStkServiceIsRunning<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_reportStkServiceIsRunning(_arg_serial)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#reportStkServiceIsRunning, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_reportStkServiceIsRunning(_arg_serial, _aidl_reply)
              }
              fn r#requestIccSimAuthentication<'a, 'l1, 'l2, >(&'a self, _arg_serial: i32, _arg_authContext: i32, _arg_authData: &'l1 str, _arg_aid: &'l2 str) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_requestIccSimAuthentication(_arg_serial, _arg_authContext, _arg_authData, _arg_aid)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#requestIccSimAuthentication, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_requestIccSimAuthentication(_arg_serial, _arg_authContext, _arg_authData, _arg_aid, _aidl_reply)
              }
              fn r#responseAcknowledgement<'a, >(&'a self) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_responseAcknowledgement()?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#responseAcknowledgement, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_responseAcknowledgement(_aidl_reply)
              }
              fn r#sendEnvelope<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_contents: &'l1 str) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_sendEnvelope(_arg_serial, _arg_contents)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#sendEnvelope, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_sendEnvelope(_arg_serial, _arg_contents, _aidl_reply)
              }
              fn r#sendEnvelopeWithStatus<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_contents: &'l1 str) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_sendEnvelopeWithStatus(_arg_serial, _arg_contents)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#sendEnvelopeWithStatus, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_sendEnvelopeWithStatus(_arg_serial, _arg_contents, _aidl_reply)
              }
              fn r#sendTerminalResponseToSim<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_contents: &'l1 str) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_sendTerminalResponseToSim(_arg_serial, _arg_contents)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#sendTerminalResponseToSim, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_sendTerminalResponseToSim(_arg_serial, _arg_contents, _aidl_reply)
              }
              fn r#setAllowedCarriers<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_carriers: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_CarrierRestrictions, _arg_multiSimPolicy: crate::mangled::_7_android_8_hardware_5_radio_3_sim_21_SimLockMultiSimPolicy) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_setAllowedCarriers(_arg_serial, _arg_carriers, _arg_multiSimPolicy)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#setAllowedCarriers, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_setAllowedCarriers(_arg_serial, _arg_carriers, _arg_multiSimPolicy, _aidl_reply)
              }
              fn r#setCarrierInfoForImsiEncryption<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_imsiEncryptionInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_18_ImsiEncryptionInfo) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_setCarrierInfoForImsiEncryption(_arg_serial, _arg_imsiEncryptionInfo)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#setCarrierInfoForImsiEncryption, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_setCarrierInfoForImsiEncryption(_arg_serial, _arg_imsiEncryptionInfo, _aidl_reply)
              }
              fn r#setCdmaSubscriptionSource<'a, >(&'a self, _arg_serial: i32, _arg_cdmaSub: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_setCdmaSubscriptionSource(_arg_serial, _arg_cdmaSub)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#setCdmaSubscriptionSource, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_setCdmaSubscriptionSource(_arg_serial, _arg_cdmaSub, _aidl_reply)
              }
              fn r#setFacilityLockForApp<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_serial: i32, _arg_facility: &'l1 str, _arg_lockState: bool, _arg_password: &'l2 str, _arg_serviceClass: i32, _arg_appId: &'l3 str) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_setFacilityLockForApp(_arg_serial, _arg_facility, _arg_lockState, _arg_password, _arg_serviceClass, _arg_appId)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#setFacilityLockForApp, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_setFacilityLockForApp(_arg_serial, _arg_facility, _arg_lockState, _arg_password, _arg_serviceClass, _arg_appId, _aidl_reply)
              }
              fn r#setResponseFunctions<'a, 'l1, 'l2, >(&'a self, _arg_radioSimResponse: &'l1 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_3_sim_17_IRadioSimResponse>, _arg_radioSimIndication: &'l2 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_IRadioSimIndication>) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_setResponseFunctions(_arg_radioSimResponse, _arg_radioSimIndication)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#setResponseFunctions, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_setResponseFunctions(_arg_radioSimResponse, _arg_radioSimIndication, _aidl_reply)
              }
              fn r#setSimCardPower<'a, >(&'a self, _arg_serial: i32, _arg_powerUp: crate::mangled::_7_android_8_hardware_5_radio_3_sim_14_CardPowerState) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_setSimCardPower(_arg_serial, _arg_powerUp)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#setSimCardPower, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_setSimCardPower(_arg_serial, _arg_powerUp, _aidl_reply)
              }
              fn r#setUiccSubscription<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_uiccSub: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_SelectUiccSub) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_setUiccSubscription(_arg_serial, _arg_uiccSub)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#setUiccSubscription, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_setUiccSubscription(_arg_serial, _arg_uiccSub, _aidl_reply)
              }
              fn r#supplyIccPin2ForApp<'a, 'l1, 'l2, >(&'a self, _arg_serial: i32, _arg_pin2: &'l1 str, _arg_aid: &'l2 str) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_supplyIccPin2ForApp(_arg_serial, _arg_pin2, _arg_aid)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#supplyIccPin2ForApp, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_supplyIccPin2ForApp(_arg_serial, _arg_pin2, _arg_aid, _aidl_reply)
              }
              fn r#supplyIccPinForApp<'a, 'l1, 'l2, >(&'a self, _arg_serial: i32, _arg_pin: &'l1 str, _arg_aid: &'l2 str) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_supplyIccPinForApp(_arg_serial, _arg_pin, _arg_aid)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#supplyIccPinForApp, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_supplyIccPinForApp(_arg_serial, _arg_pin, _arg_aid, _aidl_reply)
              }
              fn r#supplyIccPuk2ForApp<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_serial: i32, _arg_puk2: &'l1 str, _arg_pin2: &'l2 str, _arg_aid: &'l3 str) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_supplyIccPuk2ForApp(_arg_serial, _arg_puk2, _arg_pin2, _arg_aid)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#supplyIccPuk2ForApp, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_supplyIccPuk2ForApp(_arg_serial, _arg_puk2, _arg_pin2, _arg_aid, _aidl_reply)
              }
              fn r#supplyIccPukForApp<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_serial: i32, _arg_puk: &'l1 str, _arg_pin: &'l2 str, _arg_aid: &'l3 str) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_supplyIccPukForApp(_arg_serial, _arg_puk, _arg_pin, _arg_aid)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#supplyIccPukForApp, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_supplyIccPukForApp(_arg_serial, _arg_puk, _arg_pin, _arg_aid, _aidl_reply)
              }
              fn r#supplySimDepersonalization<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_persoType: crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_PersoSubstate, _arg_controlKey: &'l1 str) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_supplySimDepersonalization(_arg_serial, _arg_persoType, _arg_controlKey)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#supplySimDepersonalization, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_supplySimDepersonalization(_arg_serial, _arg_persoType, _arg_controlKey, _aidl_reply)
              }
              fn r#updateSimPhonebookRecords<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_recordInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_PhonebookRecordInfo) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_updateSimPhonebookRecords(_arg_serial, _arg_recordInfo)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#updateSimPhonebookRecords, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_updateSimPhonebookRecords(_arg_serial, _arg_recordInfo, _aidl_reply)
              }
              fn r#iccCloseLogicalChannelWithSessionInfo<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_sessionInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_SessionInfo) -> binder::Result<()> {
                let _aidl_data = self.build_parcel_iccCloseLogicalChannelWithSessionInfo(_arg_serial, _arg_sessionInfo)?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#iccCloseLogicalChannelWithSessionInfo, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL);
                self.read_response_iccCloseLogicalChannelWithSessionInfo(_arg_serial, _arg_sessionInfo, _aidl_reply)
              }
              fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> {
                let _aidl_version = self.cached_version.load(core::sync::atomic::Ordering::Relaxed);
                if _aidl_version != -1 { return Ok(_aidl_version); }
                let _aidl_data = self.build_parcel_getInterfaceVersion()?;
                let _aidl_reply = self.binder.submit_transact(transactions::r#getInterfaceVersion, _aidl_data, FLAG_PRIVATE_LOCAL);
                self.read_response_getInterfaceVersion(_aidl_reply)
              }
            }
            impl<P: binder::BinderAsyncPool> IRadioSimAsync<P> for BpRadioSim {
              fn r#areUiccApplicationsEnabled<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_areUiccApplicationsEnabled(_arg_serial) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#areUiccApplicationsEnabled, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_areUiccApplicationsEnabled(_arg_serial, _aidl_reply)
                  }
                )
              }
              fn r#changeIccPin2ForApp<'a, >(&'a self, _arg_serial: i32, _arg_oldPin2: &'a str, _arg_newPin2: &'a str, _arg_aid: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_changeIccPin2ForApp(_arg_serial, _arg_oldPin2, _arg_newPin2, _arg_aid) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#changeIccPin2ForApp, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_changeIccPin2ForApp(_arg_serial, _arg_oldPin2, _arg_newPin2, _arg_aid, _aidl_reply)
                  }
                )
              }
              fn r#changeIccPinForApp<'a, >(&'a self, _arg_serial: i32, _arg_oldPin: &'a str, _arg_newPin: &'a str, _arg_aid: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_changeIccPinForApp(_arg_serial, _arg_oldPin, _arg_newPin, _arg_aid) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#changeIccPinForApp, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_changeIccPinForApp(_arg_serial, _arg_oldPin, _arg_newPin, _arg_aid, _aidl_reply)
                  }
                )
              }
              fn r#enableUiccApplications<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_enableUiccApplications(_arg_serial, _arg_enable) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#enableUiccApplications, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_enableUiccApplications(_arg_serial, _arg_enable, _aidl_reply)
                  }
                )
              }
              fn r#getAllowedCarriers<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_getAllowedCarriers(_arg_serial) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#getAllowedCarriers, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_getAllowedCarriers(_arg_serial, _aidl_reply)
                  }
                )
              }
              fn r#getCdmaSubscription<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_getCdmaSubscription(_arg_serial) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#getCdmaSubscription, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_getCdmaSubscription(_arg_serial, _aidl_reply)
                  }
                )
              }
              fn r#getCdmaSubscriptionSource<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_getCdmaSubscriptionSource(_arg_serial) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#getCdmaSubscriptionSource, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_getCdmaSubscriptionSource(_arg_serial, _aidl_reply)
                  }
                )
              }
              fn r#getFacilityLockForApp<'a, >(&'a self, _arg_serial: i32, _arg_facility: &'a str, _arg_password: &'a str, _arg_serviceClass: i32, _arg_appId: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_getFacilityLockForApp(_arg_serial, _arg_facility, _arg_password, _arg_serviceClass, _arg_appId) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#getFacilityLockForApp, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_getFacilityLockForApp(_arg_serial, _arg_facility, _arg_password, _arg_serviceClass, _arg_appId, _aidl_reply)
                  }
                )
              }
              fn r#getIccCardStatus<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_getIccCardStatus(_arg_serial) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#getIccCardStatus, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_getIccCardStatus(_arg_serial, _aidl_reply)
                  }
                )
              }
              fn r#getImsiForApp<'a, >(&'a self, _arg_serial: i32, _arg_aid: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_getImsiForApp(_arg_serial, _arg_aid) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#getImsiForApp, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_getImsiForApp(_arg_serial, _arg_aid, _aidl_reply)
                  }
                )
              }
              fn r#getSimPhonebookCapacity<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_getSimPhonebookCapacity(_arg_serial) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#getSimPhonebookCapacity, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_getSimPhonebookCapacity(_arg_serial, _aidl_reply)
                  }
                )
              }
              fn r#getSimPhonebookRecords<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_getSimPhonebookRecords(_arg_serial) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#getSimPhonebookRecords, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_getSimPhonebookRecords(_arg_serial, _aidl_reply)
                  }
                )
              }
              fn r#iccCloseLogicalChannel<'a, >(&'a self, _arg_serial: i32, _arg_channelId: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_iccCloseLogicalChannel(_arg_serial, _arg_channelId) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#iccCloseLogicalChannel, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_iccCloseLogicalChannel(_arg_serial, _arg_channelId, _aidl_reply)
                  }
                )
              }
              fn r#iccIoForApp<'a, >(&'a self, _arg_serial: i32, _arg_iccIo: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_5_IccIo) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_iccIoForApp(_arg_serial, _arg_iccIo) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#iccIoForApp, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_iccIoForApp(_arg_serial, _arg_iccIo, _aidl_reply)
                  }
                )
              }
              fn r#iccOpenLogicalChannel<'a, >(&'a self, _arg_serial: i32, _arg_aid: &'a str, _arg_p2: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_iccOpenLogicalChannel(_arg_serial, _arg_aid, _arg_p2) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#iccOpenLogicalChannel, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_iccOpenLogicalChannel(_arg_serial, _arg_aid, _arg_p2, _aidl_reply)
                  }
                )
              }
              fn r#iccTransmitApduBasicChannel<'a, >(&'a self, _arg_serial: i32, _arg_message: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_7_SimApdu) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_iccTransmitApduBasicChannel(_arg_serial, _arg_message) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#iccTransmitApduBasicChannel, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_iccTransmitApduBasicChannel(_arg_serial, _arg_message, _aidl_reply)
                  }
                )
              }
              fn r#iccTransmitApduLogicalChannel<'a, >(&'a self, _arg_serial: i32, _arg_message: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_7_SimApdu) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_iccTransmitApduLogicalChannel(_arg_serial, _arg_message) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#iccTransmitApduLogicalChannel, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_iccTransmitApduLogicalChannel(_arg_serial, _arg_message, _aidl_reply)
                  }
                )
              }
              fn r#reportStkServiceIsRunning<'a, >(&'a self, _arg_serial: i32) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_reportStkServiceIsRunning(_arg_serial) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#reportStkServiceIsRunning, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_reportStkServiceIsRunning(_arg_serial, _aidl_reply)
                  }
                )
              }
              fn r#requestIccSimAuthentication<'a, >(&'a self, _arg_serial: i32, _arg_authContext: i32, _arg_authData: &'a str, _arg_aid: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_requestIccSimAuthentication(_arg_serial, _arg_authContext, _arg_authData, _arg_aid) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#requestIccSimAuthentication, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_requestIccSimAuthentication(_arg_serial, _arg_authContext, _arg_authData, _arg_aid, _aidl_reply)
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
              fn r#sendEnvelope<'a, >(&'a self, _arg_serial: i32, _arg_contents: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_sendEnvelope(_arg_serial, _arg_contents) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#sendEnvelope, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_sendEnvelope(_arg_serial, _arg_contents, _aidl_reply)
                  }
                )
              }
              fn r#sendEnvelopeWithStatus<'a, >(&'a self, _arg_serial: i32, _arg_contents: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_sendEnvelopeWithStatus(_arg_serial, _arg_contents) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#sendEnvelopeWithStatus, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_sendEnvelopeWithStatus(_arg_serial, _arg_contents, _aidl_reply)
                  }
                )
              }
              fn r#sendTerminalResponseToSim<'a, >(&'a self, _arg_serial: i32, _arg_contents: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_sendTerminalResponseToSim(_arg_serial, _arg_contents) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#sendTerminalResponseToSim, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_sendTerminalResponseToSim(_arg_serial, _arg_contents, _aidl_reply)
                  }
                )
              }
              fn r#setAllowedCarriers<'a, >(&'a self, _arg_serial: i32, _arg_carriers: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_CarrierRestrictions, _arg_multiSimPolicy: crate::mangled::_7_android_8_hardware_5_radio_3_sim_21_SimLockMultiSimPolicy) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_setAllowedCarriers(_arg_serial, _arg_carriers, _arg_multiSimPolicy) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#setAllowedCarriers, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_setAllowedCarriers(_arg_serial, _arg_carriers, _arg_multiSimPolicy, _aidl_reply)
                  }
                )
              }
              fn r#setCarrierInfoForImsiEncryption<'a, >(&'a self, _arg_serial: i32, _arg_imsiEncryptionInfo: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_18_ImsiEncryptionInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_setCarrierInfoForImsiEncryption(_arg_serial, _arg_imsiEncryptionInfo) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#setCarrierInfoForImsiEncryption, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_setCarrierInfoForImsiEncryption(_arg_serial, _arg_imsiEncryptionInfo, _aidl_reply)
                  }
                )
              }
              fn r#setCdmaSubscriptionSource<'a, >(&'a self, _arg_serial: i32, _arg_cdmaSub: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_setCdmaSubscriptionSource(_arg_serial, _arg_cdmaSub) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#setCdmaSubscriptionSource, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_setCdmaSubscriptionSource(_arg_serial, _arg_cdmaSub, _aidl_reply)
                  }
                )
              }
              fn r#setFacilityLockForApp<'a, >(&'a self, _arg_serial: i32, _arg_facility: &'a str, _arg_lockState: bool, _arg_password: &'a str, _arg_serviceClass: i32, _arg_appId: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_setFacilityLockForApp(_arg_serial, _arg_facility, _arg_lockState, _arg_password, _arg_serviceClass, _arg_appId) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#setFacilityLockForApp, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_setFacilityLockForApp(_arg_serial, _arg_facility, _arg_lockState, _arg_password, _arg_serviceClass, _arg_appId, _aidl_reply)
                  }
                )
              }
              fn r#setResponseFunctions<'a, >(&'a self, _arg_radioSimResponse: &'a binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_3_sim_17_IRadioSimResponse>, _arg_radioSimIndication: &'a binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_IRadioSimIndication>) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_setResponseFunctions(_arg_radioSimResponse, _arg_radioSimIndication) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#setResponseFunctions, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_setResponseFunctions(_arg_radioSimResponse, _arg_radioSimIndication, _aidl_reply)
                  }
                )
              }
              fn r#setSimCardPower<'a, >(&'a self, _arg_serial: i32, _arg_powerUp: crate::mangled::_7_android_8_hardware_5_radio_3_sim_14_CardPowerState) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_setSimCardPower(_arg_serial, _arg_powerUp) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#setSimCardPower, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_setSimCardPower(_arg_serial, _arg_powerUp, _aidl_reply)
                  }
                )
              }
              fn r#setUiccSubscription<'a, >(&'a self, _arg_serial: i32, _arg_uiccSub: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_SelectUiccSub) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_setUiccSubscription(_arg_serial, _arg_uiccSub) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#setUiccSubscription, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_setUiccSubscription(_arg_serial, _arg_uiccSub, _aidl_reply)
                  }
                )
              }
              fn r#supplyIccPin2ForApp<'a, >(&'a self, _arg_serial: i32, _arg_pin2: &'a str, _arg_aid: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_supplyIccPin2ForApp(_arg_serial, _arg_pin2, _arg_aid) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#supplyIccPin2ForApp, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_supplyIccPin2ForApp(_arg_serial, _arg_pin2, _arg_aid, _aidl_reply)
                  }
                )
              }
              fn r#supplyIccPinForApp<'a, >(&'a self, _arg_serial: i32, _arg_pin: &'a str, _arg_aid: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_supplyIccPinForApp(_arg_serial, _arg_pin, _arg_aid) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#supplyIccPinForApp, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_supplyIccPinForApp(_arg_serial, _arg_pin, _arg_aid, _aidl_reply)
                  }
                )
              }
              fn r#supplyIccPuk2ForApp<'a, >(&'a self, _arg_serial: i32, _arg_puk2: &'a str, _arg_pin2: &'a str, _arg_aid: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_supplyIccPuk2ForApp(_arg_serial, _arg_puk2, _arg_pin2, _arg_aid) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#supplyIccPuk2ForApp, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_supplyIccPuk2ForApp(_arg_serial, _arg_puk2, _arg_pin2, _arg_aid, _aidl_reply)
                  }
                )
              }
              fn r#supplyIccPukForApp<'a, >(&'a self, _arg_serial: i32, _arg_puk: &'a str, _arg_pin: &'a str, _arg_aid: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_supplyIccPukForApp(_arg_serial, _arg_puk, _arg_pin, _arg_aid) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#supplyIccPukForApp, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_supplyIccPukForApp(_arg_serial, _arg_puk, _arg_pin, _arg_aid, _aidl_reply)
                  }
                )
              }
              fn r#supplySimDepersonalization<'a, >(&'a self, _arg_serial: i32, _arg_persoType: crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_PersoSubstate, _arg_controlKey: &'a str) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_supplySimDepersonalization(_arg_serial, _arg_persoType, _arg_controlKey) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#supplySimDepersonalization, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_supplySimDepersonalization(_arg_serial, _arg_persoType, _arg_controlKey, _aidl_reply)
                  }
                )
              }
              fn r#updateSimPhonebookRecords<'a, >(&'a self, _arg_serial: i32, _arg_recordInfo: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_PhonebookRecordInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_updateSimPhonebookRecords(_arg_serial, _arg_recordInfo) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#updateSimPhonebookRecords, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_updateSimPhonebookRecords(_arg_serial, _arg_recordInfo, _aidl_reply)
                  }
                )
              }
              fn r#iccCloseLogicalChannelWithSessionInfo<'a, >(&'a self, _arg_serial: i32, _arg_sessionInfo: &'a crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_SessionInfo) -> binder::BoxFuture<'a, binder::Result<()>> {
                let _aidl_data = match self.build_parcel_iccCloseLogicalChannelWithSessionInfo(_arg_serial, _arg_sessionInfo) {
                  Ok(_aidl_data) => _aidl_data,
                  Err(err) => return Box::pin(core::future::ready(Err(err))),
                };
                let binder = self.binder.clone();
                P::spawn(
                  move || binder.submit_transact(transactions::r#iccCloseLogicalChannelWithSessionInfo, _aidl_data, binder::binder_impl::FLAG_ONEWAY | FLAG_PRIVATE_LOCAL),
                  move |_aidl_reply| async move {
                    self.read_response_iccCloseLogicalChannelWithSessionInfo(_arg_serial, _arg_sessionInfo, _aidl_reply)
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
            impl IRadioSim for binder::binder_impl::Binder<BnRadioSim> {
              fn r#areUiccApplicationsEnabled<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#areUiccApplicationsEnabled(_arg_serial) }
              fn r#changeIccPin2ForApp<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_serial: i32, _arg_oldPin2: &'l1 str, _arg_newPin2: &'l2 str, _arg_aid: &'l3 str) -> binder::Result<()> { self.0.r#changeIccPin2ForApp(_arg_serial, _arg_oldPin2, _arg_newPin2, _arg_aid) }
              fn r#changeIccPinForApp<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_serial: i32, _arg_oldPin: &'l1 str, _arg_newPin: &'l2 str, _arg_aid: &'l3 str) -> binder::Result<()> { self.0.r#changeIccPinForApp(_arg_serial, _arg_oldPin, _arg_newPin, _arg_aid) }
              fn r#enableUiccApplications<'a, >(&'a self, _arg_serial: i32, _arg_enable: bool) -> binder::Result<()> { self.0.r#enableUiccApplications(_arg_serial, _arg_enable) }
              fn r#getAllowedCarriers<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#getAllowedCarriers(_arg_serial) }
              fn r#getCdmaSubscription<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#getCdmaSubscription(_arg_serial) }
              fn r#getCdmaSubscriptionSource<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#getCdmaSubscriptionSource(_arg_serial) }
              fn r#getFacilityLockForApp<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_serial: i32, _arg_facility: &'l1 str, _arg_password: &'l2 str, _arg_serviceClass: i32, _arg_appId: &'l3 str) -> binder::Result<()> { self.0.r#getFacilityLockForApp(_arg_serial, _arg_facility, _arg_password, _arg_serviceClass, _arg_appId) }
              fn r#getIccCardStatus<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#getIccCardStatus(_arg_serial) }
              fn r#getImsiForApp<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_aid: &'l1 str) -> binder::Result<()> { self.0.r#getImsiForApp(_arg_serial, _arg_aid) }
              fn r#getSimPhonebookCapacity<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#getSimPhonebookCapacity(_arg_serial) }
              fn r#getSimPhonebookRecords<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#getSimPhonebookRecords(_arg_serial) }
              fn r#iccCloseLogicalChannel<'a, >(&'a self, _arg_serial: i32, _arg_channelId: i32) -> binder::Result<()> { self.0.r#iccCloseLogicalChannel(_arg_serial, _arg_channelId) }
              fn r#iccIoForApp<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_iccIo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_5_IccIo) -> binder::Result<()> { self.0.r#iccIoForApp(_arg_serial, _arg_iccIo) }
              fn r#iccOpenLogicalChannel<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_aid: &'l1 str, _arg_p2: i32) -> binder::Result<()> { self.0.r#iccOpenLogicalChannel(_arg_serial, _arg_aid, _arg_p2) }
              fn r#iccTransmitApduBasicChannel<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_message: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_7_SimApdu) -> binder::Result<()> { self.0.r#iccTransmitApduBasicChannel(_arg_serial, _arg_message) }
              fn r#iccTransmitApduLogicalChannel<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_message: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_7_SimApdu) -> binder::Result<()> { self.0.r#iccTransmitApduLogicalChannel(_arg_serial, _arg_message) }
              fn r#reportStkServiceIsRunning<'a, >(&'a self, _arg_serial: i32) -> binder::Result<()> { self.0.r#reportStkServiceIsRunning(_arg_serial) }
              fn r#requestIccSimAuthentication<'a, 'l1, 'l2, >(&'a self, _arg_serial: i32, _arg_authContext: i32, _arg_authData: &'l1 str, _arg_aid: &'l2 str) -> binder::Result<()> { self.0.r#requestIccSimAuthentication(_arg_serial, _arg_authContext, _arg_authData, _arg_aid) }
              fn r#responseAcknowledgement<'a, >(&'a self) -> binder::Result<()> { self.0.r#responseAcknowledgement() }
              fn r#sendEnvelope<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_contents: &'l1 str) -> binder::Result<()> { self.0.r#sendEnvelope(_arg_serial, _arg_contents) }
              fn r#sendEnvelopeWithStatus<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_contents: &'l1 str) -> binder::Result<()> { self.0.r#sendEnvelopeWithStatus(_arg_serial, _arg_contents) }
              fn r#sendTerminalResponseToSim<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_contents: &'l1 str) -> binder::Result<()> { self.0.r#sendTerminalResponseToSim(_arg_serial, _arg_contents) }
              fn r#setAllowedCarriers<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_carriers: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_CarrierRestrictions, _arg_multiSimPolicy: crate::mangled::_7_android_8_hardware_5_radio_3_sim_21_SimLockMultiSimPolicy) -> binder::Result<()> { self.0.r#setAllowedCarriers(_arg_serial, _arg_carriers, _arg_multiSimPolicy) }
              fn r#setCarrierInfoForImsiEncryption<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_imsiEncryptionInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_18_ImsiEncryptionInfo) -> binder::Result<()> { self.0.r#setCarrierInfoForImsiEncryption(_arg_serial, _arg_imsiEncryptionInfo) }
              fn r#setCdmaSubscriptionSource<'a, >(&'a self, _arg_serial: i32, _arg_cdmaSub: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource) -> binder::Result<()> { self.0.r#setCdmaSubscriptionSource(_arg_serial, _arg_cdmaSub) }
              fn r#setFacilityLockForApp<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_serial: i32, _arg_facility: &'l1 str, _arg_lockState: bool, _arg_password: &'l2 str, _arg_serviceClass: i32, _arg_appId: &'l3 str) -> binder::Result<()> { self.0.r#setFacilityLockForApp(_arg_serial, _arg_facility, _arg_lockState, _arg_password, _arg_serviceClass, _arg_appId) }
              fn r#setResponseFunctions<'a, 'l1, 'l2, >(&'a self, _arg_radioSimResponse: &'l1 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_3_sim_17_IRadioSimResponse>, _arg_radioSimIndication: &'l2 binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_IRadioSimIndication>) -> binder::Result<()> { self.0.r#setResponseFunctions(_arg_radioSimResponse, _arg_radioSimIndication) }
              fn r#setSimCardPower<'a, >(&'a self, _arg_serial: i32, _arg_powerUp: crate::mangled::_7_android_8_hardware_5_radio_3_sim_14_CardPowerState) -> binder::Result<()> { self.0.r#setSimCardPower(_arg_serial, _arg_powerUp) }
              fn r#setUiccSubscription<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_uiccSub: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_SelectUiccSub) -> binder::Result<()> { self.0.r#setUiccSubscription(_arg_serial, _arg_uiccSub) }
              fn r#supplyIccPin2ForApp<'a, 'l1, 'l2, >(&'a self, _arg_serial: i32, _arg_pin2: &'l1 str, _arg_aid: &'l2 str) -> binder::Result<()> { self.0.r#supplyIccPin2ForApp(_arg_serial, _arg_pin2, _arg_aid) }
              fn r#supplyIccPinForApp<'a, 'l1, 'l2, >(&'a self, _arg_serial: i32, _arg_pin: &'l1 str, _arg_aid: &'l2 str) -> binder::Result<()> { self.0.r#supplyIccPinForApp(_arg_serial, _arg_pin, _arg_aid) }
              fn r#supplyIccPuk2ForApp<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_serial: i32, _arg_puk2: &'l1 str, _arg_pin2: &'l2 str, _arg_aid: &'l3 str) -> binder::Result<()> { self.0.r#supplyIccPuk2ForApp(_arg_serial, _arg_puk2, _arg_pin2, _arg_aid) }
              fn r#supplyIccPukForApp<'a, 'l1, 'l2, 'l3, >(&'a self, _arg_serial: i32, _arg_puk: &'l1 str, _arg_pin: &'l2 str, _arg_aid: &'l3 str) -> binder::Result<()> { self.0.r#supplyIccPukForApp(_arg_serial, _arg_puk, _arg_pin, _arg_aid) }
              fn r#supplySimDepersonalization<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_persoType: crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_PersoSubstate, _arg_controlKey: &'l1 str) -> binder::Result<()> { self.0.r#supplySimDepersonalization(_arg_serial, _arg_persoType, _arg_controlKey) }
              fn r#updateSimPhonebookRecords<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_recordInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_PhonebookRecordInfo) -> binder::Result<()> { self.0.r#updateSimPhonebookRecords(_arg_serial, _arg_recordInfo) }
              fn r#iccCloseLogicalChannelWithSessionInfo<'a, 'l1, >(&'a self, _arg_serial: i32, _arg_sessionInfo: &'l1 crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_SessionInfo) -> binder::Result<()> { self.0.r#iccCloseLogicalChannelWithSessionInfo(_arg_serial, _arg_sessionInfo) }
              fn r#getInterfaceVersion<'a, >(&'a self) -> binder::Result<i32> { self.0.r#getInterfaceVersion() }
            }
            fn on_transact(_aidl_service: &dyn IRadioSim, _aidl_code: binder::binder_impl::TransactionCode, _aidl_data: &binder::binder_impl::BorrowedParcel<'_>, _aidl_reply: &mut binder::binder_impl::BorrowedParcel<'_>) -> core::result::Result<(), binder::StatusCode> {
              match _aidl_code {
                transactions::r#areUiccApplicationsEnabled => {
                  let _arg_serial: i32 = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#areUiccApplicationsEnabled(_arg_serial);
                  Ok(())
                }
                transactions::r#changeIccPin2ForApp => {
                  let _arg_serial: i32 = _aidl_data.read()?;
                  let _arg_oldPin2: alloc::string::String = _aidl_data.read()?;
                  let _arg_newPin2: alloc::string::String = _aidl_data.read()?;
                  let _arg_aid: alloc::string::String = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#changeIccPin2ForApp(_arg_serial, &_arg_oldPin2, &_arg_newPin2, &_arg_aid);
                  Ok(())
                }
                transactions::r#changeIccPinForApp => {
                  let _arg_serial: i32 = _aidl_data.read()?;
                  let _arg_oldPin: alloc::string::String = _aidl_data.read()?;
                  let _arg_newPin: alloc::string::String = _aidl_data.read()?;
                  let _arg_aid: alloc::string::String = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#changeIccPinForApp(_arg_serial, &_arg_oldPin, &_arg_newPin, &_arg_aid);
                  Ok(())
                }
                transactions::r#enableUiccApplications => {
                  let _arg_serial: i32 = _aidl_data.read()?;
                  let _arg_enable: bool = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#enableUiccApplications(_arg_serial, _arg_enable);
                  Ok(())
                }
                transactions::r#getAllowedCarriers => {
                  let _arg_serial: i32 = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#getAllowedCarriers(_arg_serial);
                  Ok(())
                }
                transactions::r#getCdmaSubscription => {
                  let _arg_serial: i32 = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#getCdmaSubscription(_arg_serial);
                  Ok(())
                }
                transactions::r#getCdmaSubscriptionSource => {
                  let _arg_serial: i32 = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#getCdmaSubscriptionSource(_arg_serial);
                  Ok(())
                }
                transactions::r#getFacilityLockForApp => {
                  let _arg_serial: i32 = _aidl_data.read()?;
                  let _arg_facility: alloc::string::String = _aidl_data.read()?;
                  let _arg_password: alloc::string::String = _aidl_data.read()?;
                  let _arg_serviceClass: i32 = _aidl_data.read()?;
                  let _arg_appId: alloc::string::String = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#getFacilityLockForApp(_arg_serial, &_arg_facility, &_arg_password, _arg_serviceClass, &_arg_appId);
                  Ok(())
                }
                transactions::r#getIccCardStatus => {
                  let _arg_serial: i32 = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#getIccCardStatus(_arg_serial);
                  Ok(())
                }
                transactions::r#getImsiForApp => {
                  let _arg_serial: i32 = _aidl_data.read()?;
                  let _arg_aid: alloc::string::String = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#getImsiForApp(_arg_serial, &_arg_aid);
                  Ok(())
                }
                transactions::r#getSimPhonebookCapacity => {
                  let _arg_serial: i32 = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#getSimPhonebookCapacity(_arg_serial);
                  Ok(())
                }
                transactions::r#getSimPhonebookRecords => {
                  let _arg_serial: i32 = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#getSimPhonebookRecords(_arg_serial);
                  Ok(())
                }
                transactions::r#iccCloseLogicalChannel => {
                  let _arg_serial: i32 = _aidl_data.read()?;
                  let _arg_channelId: i32 = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#iccCloseLogicalChannel(_arg_serial, _arg_channelId);
                  Ok(())
                }
                transactions::r#iccIoForApp => {
                  let _arg_serial: i32 = _aidl_data.read()?;
                  let _arg_iccIo: crate::mangled::_7_android_8_hardware_5_radio_3_sim_5_IccIo = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#iccIoForApp(_arg_serial, &_arg_iccIo);
                  Ok(())
                }
                transactions::r#iccOpenLogicalChannel => {
                  let _arg_serial: i32 = _aidl_data.read()?;
                  let _arg_aid: alloc::string::String = _aidl_data.read()?;
                  let _arg_p2: i32 = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#iccOpenLogicalChannel(_arg_serial, &_arg_aid, _arg_p2);
                  Ok(())
                }
                transactions::r#iccTransmitApduBasicChannel => {
                  let _arg_serial: i32 = _aidl_data.read()?;
                  let _arg_message: crate::mangled::_7_android_8_hardware_5_radio_3_sim_7_SimApdu = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#iccTransmitApduBasicChannel(_arg_serial, &_arg_message);
                  Ok(())
                }
                transactions::r#iccTransmitApduLogicalChannel => {
                  let _arg_serial: i32 = _aidl_data.read()?;
                  let _arg_message: crate::mangled::_7_android_8_hardware_5_radio_3_sim_7_SimApdu = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#iccTransmitApduLogicalChannel(_arg_serial, &_arg_message);
                  Ok(())
                }
                transactions::r#reportStkServiceIsRunning => {
                  let _arg_serial: i32 = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#reportStkServiceIsRunning(_arg_serial);
                  Ok(())
                }
                transactions::r#requestIccSimAuthentication => {
                  let _arg_serial: i32 = _aidl_data.read()?;
                  let _arg_authContext: i32 = _aidl_data.read()?;
                  let _arg_authData: alloc::string::String = _aidl_data.read()?;
                  let _arg_aid: alloc::string::String = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#requestIccSimAuthentication(_arg_serial, _arg_authContext, &_arg_authData, &_arg_aid);
                  Ok(())
                }
                transactions::r#responseAcknowledgement => {
                  let _aidl_return = _aidl_service.r#responseAcknowledgement();
                  Ok(())
                }
                transactions::r#sendEnvelope => {
                  let _arg_serial: i32 = _aidl_data.read()?;
                  let _arg_contents: alloc::string::String = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#sendEnvelope(_arg_serial, &_arg_contents);
                  Ok(())
                }
                transactions::r#sendEnvelopeWithStatus => {
                  let _arg_serial: i32 = _aidl_data.read()?;
                  let _arg_contents: alloc::string::String = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#sendEnvelopeWithStatus(_arg_serial, &_arg_contents);
                  Ok(())
                }
                transactions::r#sendTerminalResponseToSim => {
                  let _arg_serial: i32 = _aidl_data.read()?;
                  let _arg_contents: alloc::string::String = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#sendTerminalResponseToSim(_arg_serial, &_arg_contents);
                  Ok(())
                }
                transactions::r#setAllowedCarriers => {
                  let _arg_serial: i32 = _aidl_data.read()?;
                  let _arg_carriers: crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_CarrierRestrictions = _aidl_data.read()?;
                  let _arg_multiSimPolicy: crate::mangled::_7_android_8_hardware_5_radio_3_sim_21_SimLockMultiSimPolicy = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#setAllowedCarriers(_arg_serial, &_arg_carriers, _arg_multiSimPolicy);
                  Ok(())
                }
                transactions::r#setCarrierInfoForImsiEncryption => {
                  let _arg_serial: i32 = _aidl_data.read()?;
                  let _arg_imsiEncryptionInfo: crate::mangled::_7_android_8_hardware_5_radio_3_sim_18_ImsiEncryptionInfo = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#setCarrierInfoForImsiEncryption(_arg_serial, &_arg_imsiEncryptionInfo);
                  Ok(())
                }
                transactions::r#setCdmaSubscriptionSource => {
                  let _arg_serial: i32 = _aidl_data.read()?;
                  let _arg_cdmaSub: crate::mangled::_7_android_8_hardware_5_radio_3_sim_22_CdmaSubscriptionSource = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#setCdmaSubscriptionSource(_arg_serial, _arg_cdmaSub);
                  Ok(())
                }
                transactions::r#setFacilityLockForApp => {
                  let _arg_serial: i32 = _aidl_data.read()?;
                  let _arg_facility: alloc::string::String = _aidl_data.read()?;
                  let _arg_lockState: bool = _aidl_data.read()?;
                  let _arg_password: alloc::string::String = _aidl_data.read()?;
                  let _arg_serviceClass: i32 = _aidl_data.read()?;
                  let _arg_appId: alloc::string::String = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#setFacilityLockForApp(_arg_serial, &_arg_facility, _arg_lockState, &_arg_password, _arg_serviceClass, &_arg_appId);
                  Ok(())
                }
                transactions::r#setResponseFunctions => {
                  let _arg_radioSimResponse: binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_3_sim_17_IRadioSimResponse> = _aidl_data.read()?;
                  let _arg_radioSimIndication: binder::Strong<dyn crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_IRadioSimIndication> = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#setResponseFunctions(&_arg_radioSimResponse, &_arg_radioSimIndication);
                  Ok(())
                }
                transactions::r#setSimCardPower => {
                  let _arg_serial: i32 = _aidl_data.read()?;
                  let _arg_powerUp: crate::mangled::_7_android_8_hardware_5_radio_3_sim_14_CardPowerState = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#setSimCardPower(_arg_serial, _arg_powerUp);
                  Ok(())
                }
                transactions::r#setUiccSubscription => {
                  let _arg_serial: i32 = _aidl_data.read()?;
                  let _arg_uiccSub: crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_SelectUiccSub = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#setUiccSubscription(_arg_serial, &_arg_uiccSub);
                  Ok(())
                }
                transactions::r#supplyIccPin2ForApp => {
                  let _arg_serial: i32 = _aidl_data.read()?;
                  let _arg_pin2: alloc::string::String = _aidl_data.read()?;
                  let _arg_aid: alloc::string::String = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#supplyIccPin2ForApp(_arg_serial, &_arg_pin2, &_arg_aid);
                  Ok(())
                }
                transactions::r#supplyIccPinForApp => {
                  let _arg_serial: i32 = _aidl_data.read()?;
                  let _arg_pin: alloc::string::String = _aidl_data.read()?;
                  let _arg_aid: alloc::string::String = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#supplyIccPinForApp(_arg_serial, &_arg_pin, &_arg_aid);
                  Ok(())
                }
                transactions::r#supplyIccPuk2ForApp => {
                  let _arg_serial: i32 = _aidl_data.read()?;
                  let _arg_puk2: alloc::string::String = _aidl_data.read()?;
                  let _arg_pin2: alloc::string::String = _aidl_data.read()?;
                  let _arg_aid: alloc::string::String = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#supplyIccPuk2ForApp(_arg_serial, &_arg_puk2, &_arg_pin2, &_arg_aid);
                  Ok(())
                }
                transactions::r#supplyIccPukForApp => {
                  let _arg_serial: i32 = _aidl_data.read()?;
                  let _arg_puk: alloc::string::String = _aidl_data.read()?;
                  let _arg_pin: alloc::string::String = _aidl_data.read()?;
                  let _arg_aid: alloc::string::String = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#supplyIccPukForApp(_arg_serial, &_arg_puk, &_arg_pin, &_arg_aid);
                  Ok(())
                }
                transactions::r#supplySimDepersonalization => {
                  let _arg_serial: i32 = _aidl_data.read()?;
                  let _arg_persoType: crate::mangled::_7_android_8_hardware_5_radio_3_sim_13_PersoSubstate = _aidl_data.read()?;
                  let _arg_controlKey: alloc::string::String = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#supplySimDepersonalization(_arg_serial, _arg_persoType, &_arg_controlKey);
                  Ok(())
                }
                transactions::r#updateSimPhonebookRecords => {
                  let _arg_serial: i32 = _aidl_data.read()?;
                  let _arg_recordInfo: crate::mangled::_7_android_8_hardware_5_radio_3_sim_19_PhonebookRecordInfo = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#updateSimPhonebookRecords(_arg_serial, &_arg_recordInfo);
                  Ok(())
                }
                transactions::r#iccCloseLogicalChannelWithSessionInfo => {
                  let _arg_serial: i32 = _aidl_data.read()?;
                  let _arg_sessionInfo: crate::mangled::_7_android_8_hardware_5_radio_3_sim_11_SessionInfo = _aidl_data.read()?;
                  let _aidl_return = _aidl_service.r#iccCloseLogicalChannelWithSessionInfo(_arg_serial, &_arg_sessionInfo);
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
             pub use super::r#IRadioSim as _7_android_8_hardware_5_radio_3_sim_9_IRadioSim;
            }
          }
          pub mod PbReceivedStatus {
            /*
             * This file is auto-generated.  DO NOT MODIFY.
             * Using: /home/vlw/project/mainline/out/host/linux-x86/bin/aidl --lang=rust --structured --stability=vintf --version=3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio/3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.config/3 -o /tmp/aidl_v3_android_hardware_radio_sim /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/AppStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CardPowerState.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CardStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/Carrier.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CarrierInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CarrierRestrictions.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CdmaSubscriptionSource.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IccIo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IccIoResult.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/ImsiEncryptionInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSim.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSimIndication.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSimResponse.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PbReceivedStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PersoSubstate.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PhonebookCapacity.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PhonebookRecordInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PinState.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/Plmn.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SelectUiccSub.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SessionInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimApdu.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimLockMultiSimPolicy.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimRefreshResult.aidl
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
              #[repr(align(1))]
              r#PbReceivedStatus : [i8; 4] {
                r#PB_RECEIVED_OK = 1,
                r#PB_RECEIVED_ERROR = 2,
                r#PB_RECEIVED_ABORT = 3,
                r#PB_RECEIVED_FINAL = 4,
              }
            }
            pub(crate) mod mangled {
             pub use super::r#PbReceivedStatus as _7_android_8_hardware_5_radio_3_sim_16_PbReceivedStatus;
            }
          }
          pub mod PersoSubstate {
            /*
             * This file is auto-generated.  DO NOT MODIFY.
             * Using: /home/vlw/project/mainline/out/host/linux-x86/bin/aidl --lang=rust --structured --stability=vintf --version=3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio/3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.config/3 -o /tmp/aidl_v3_android_hardware_radio_sim /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/AppStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CardPowerState.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CardStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/Carrier.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CarrierInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CarrierRestrictions.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CdmaSubscriptionSource.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IccIo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IccIoResult.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/ImsiEncryptionInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSim.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSimIndication.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSimResponse.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PbReceivedStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PersoSubstate.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PhonebookCapacity.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PhonebookRecordInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PinState.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/Plmn.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SelectUiccSub.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SessionInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimApdu.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimLockMultiSimPolicy.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimRefreshResult.aidl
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
              r#PersoSubstate : [i32; 35] {
                r#UNKNOWN = 0,
                r#IN_PROGRESS = 1,
                r#READY = 2,
                r#SIM_NETWORK = 3,
                r#SIM_NETWORK_SUBSET = 4,
                r#SIM_CORPORATE = 5,
                r#SIM_SERVICE_PROVIDER = 6,
                r#SIM_SIM = 7,
                r#SIM_NETWORK_PUK = 8,
                r#SIM_NETWORK_SUBSET_PUK = 9,
                r#SIM_CORPORATE_PUK = 10,
                r#SIM_SERVICE_PROVIDER_PUK = 11,
                r#SIM_SIM_PUK = 12,
                r#RUIM_NETWORK1 = 13,
                r#RUIM_NETWORK2 = 14,
                r#RUIM_HRPD = 15,
                r#RUIM_CORPORATE = 16,
                r#RUIM_SERVICE_PROVIDER = 17,
                r#RUIM_RUIM = 18,
                r#RUIM_NETWORK1_PUK = 19,
                r#RUIM_NETWORK2_PUK = 20,
                r#RUIM_HRPD_PUK = 21,
                r#RUIM_CORPORATE_PUK = 22,
                r#RUIM_SERVICE_PROVIDER_PUK = 23,
                r#RUIM_RUIM_PUK = 24,
                r#SIM_SPN = 25,
                r#SIM_SPN_PUK = 26,
                r#SIM_SP_EHPLMN = 27,
                r#SIM_SP_EHPLMN_PUK = 28,
                r#SIM_ICCID = 29,
                r#SIM_ICCID_PUK = 30,
                r#SIM_IMPI = 31,
                r#SIM_IMPI_PUK = 32,
                r#SIM_NS_SP = 33,
                r#SIM_NS_SP_PUK = 34,
              }
            }
            pub(crate) mod mangled {
             pub use super::r#PersoSubstate as _7_android_8_hardware_5_radio_3_sim_13_PersoSubstate;
            }
          }
          pub mod PhonebookCapacity {
            /*
             * This file is auto-generated.  DO NOT MODIFY.
             * Using: /home/vlw/project/mainline/out/host/linux-x86/bin/aidl --lang=rust --structured --stability=vintf --version=3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio/3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.config/3 -o /tmp/aidl_v3_android_hardware_radio_sim /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/AppStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CardPowerState.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CardStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/Carrier.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CarrierInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CarrierRestrictions.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CdmaSubscriptionSource.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IccIo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IccIoResult.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/ImsiEncryptionInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSim.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSimIndication.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSimResponse.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PbReceivedStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PersoSubstate.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PhonebookCapacity.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PhonebookRecordInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PinState.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/Plmn.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SelectUiccSub.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SessionInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimApdu.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimLockMultiSimPolicy.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimRefreshResult.aidl
             *
             * DO NOT CHECK THIS FILE INTO A CODE TREE (e.g. git, etc..).
             * ALWAYS GENERATE THIS FILE FROM UPDATED AIDL COMPILER
             * AS A BUILD INTERMEDIATE ONLY. THIS IS NOT SOURCE CODE.
             */
            #![forbid(unsafe_code)]
            #![cfg_attr(rustfmt, rustfmt_skip)]
            use alloc::boxed::Box;
            #[derive(Debug, Clone)]
            pub struct r#PhonebookCapacity {
              pub r#maxAdnRecords: i32,
              pub r#usedAdnRecords: i32,
              pub r#maxEmailRecords: i32,
              pub r#usedEmailRecords: i32,
              pub r#maxAdditionalNumberRecords: i32,
              pub r#usedAdditionalNumberRecords: i32,
              pub r#maxNameLen: i32,
              pub r#maxNumberLen: i32,
              pub r#maxEmailLen: i32,
              pub r#maxAdditionalNumberLen: i32,
            }
            impl Default for r#PhonebookCapacity {
              fn default() -> Self {
                Self {
                  r#maxAdnRecords: 0,
                  r#usedAdnRecords: 0,
                  r#maxEmailRecords: 0,
                  r#usedEmailRecords: 0,
                  r#maxAdditionalNumberRecords: 0,
                  r#usedAdditionalNumberRecords: 0,
                  r#maxNameLen: 0,
                  r#maxNumberLen: 0,
                  r#maxEmailLen: 0,
                  r#maxAdditionalNumberLen: 0,
                }
              }
            }
            impl binder::Parcelable for r#PhonebookCapacity {
              fn write_to_parcel(&self, parcel: &mut binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
                parcel.sized_write(|subparcel| {
                  subparcel.write(&self.r#maxAdnRecords)?;
                  subparcel.write(&self.r#usedAdnRecords)?;
                  subparcel.write(&self.r#maxEmailRecords)?;
                  subparcel.write(&self.r#usedEmailRecords)?;
                  subparcel.write(&self.r#maxAdditionalNumberRecords)?;
                  subparcel.write(&self.r#usedAdditionalNumberRecords)?;
                  subparcel.write(&self.r#maxNameLen)?;
                  subparcel.write(&self.r#maxNumberLen)?;
                  subparcel.write(&self.r#maxEmailLen)?;
                  subparcel.write(&self.r#maxAdditionalNumberLen)?;
                  Ok(())
                })
              }
              fn read_from_parcel(&mut self, parcel: &binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
                parcel.sized_read(|subparcel| {
                  if subparcel.has_more_data() {
                    self.r#maxAdnRecords = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#usedAdnRecords = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#maxEmailRecords = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#usedEmailRecords = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#maxAdditionalNumberRecords = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#usedAdditionalNumberRecords = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#maxNameLen = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#maxNumberLen = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#maxEmailLen = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#maxAdditionalNumberLen = subparcel.read()?;
                  }
                  Ok(())
                })
              }
            }
            binder::impl_serialize_for_parcelable!(r#PhonebookCapacity);
            binder::impl_deserialize_for_parcelable!(r#PhonebookCapacity);
            impl binder::binder_impl::ParcelableMetadata for r#PhonebookCapacity {
              fn get_descriptor() -> &'static str { "android.hardware.radio.sim.PhonebookCapacity" }
              fn get_stability(&self) -> binder::binder_impl::Stability { binder::binder_impl::Stability::Vintf }
            }
            pub(crate) mod mangled {
             pub use super::r#PhonebookCapacity as _7_android_8_hardware_5_radio_3_sim_17_PhonebookCapacity;
            }
          }
          pub mod PhonebookRecordInfo {
            /*
             * This file is auto-generated.  DO NOT MODIFY.
             * Using: /home/vlw/project/mainline/out/host/linux-x86/bin/aidl --lang=rust --structured --stability=vintf --version=3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio/3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.config/3 -o /tmp/aidl_v3_android_hardware_radio_sim /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/AppStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CardPowerState.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CardStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/Carrier.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CarrierInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CarrierRestrictions.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CdmaSubscriptionSource.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IccIo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IccIoResult.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/ImsiEncryptionInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSim.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSimIndication.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSimResponse.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PbReceivedStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PersoSubstate.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PhonebookCapacity.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PhonebookRecordInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PinState.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/Plmn.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SelectUiccSub.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SessionInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimApdu.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimLockMultiSimPolicy.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimRefreshResult.aidl
             *
             * DO NOT CHECK THIS FILE INTO A CODE TREE (e.g. git, etc..).
             * ALWAYS GENERATE THIS FILE FROM UPDATED AIDL COMPILER
             * AS A BUILD INTERMEDIATE ONLY. THIS IS NOT SOURCE CODE.
             */
            #![forbid(unsafe_code)]
            #![cfg_attr(rustfmt, rustfmt_skip)]
            use alloc::boxed::Box;
            #[derive(Debug, Clone)]
            pub struct r#PhonebookRecordInfo {
              pub r#recordId: i32,
              pub r#name: alloc::string::String,
              pub r#number: alloc::string::String,
              pub r#emails: alloc::vec::Vec<alloc::string::String>,
              pub r#additionalNumbers: alloc::vec::Vec<alloc::string::String>,
            }
            impl Default for r#PhonebookRecordInfo {
              fn default() -> Self {
                Self {
                  r#recordId: 0,
                  r#name: Default::default(),
                  r#number: Default::default(),
                  r#emails: Default::default(),
                  r#additionalNumbers: Default::default(),
                }
              }
            }
            impl binder::Parcelable for r#PhonebookRecordInfo {
              fn write_to_parcel(&self, parcel: &mut binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
                parcel.sized_write(|subparcel| {
                  subparcel.write(&self.r#recordId)?;
                  subparcel.write(&self.r#name)?;
                  subparcel.write(&self.r#number)?;
                  subparcel.write(&self.r#emails)?;
                  subparcel.write(&self.r#additionalNumbers)?;
                  Ok(())
                })
              }
              fn read_from_parcel(&mut self, parcel: &binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
                parcel.sized_read(|subparcel| {
                  if subparcel.has_more_data() {
                    self.r#recordId = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#name = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#number = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#emails = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#additionalNumbers = subparcel.read()?;
                  }
                  Ok(())
                })
              }
            }
            binder::impl_serialize_for_parcelable!(r#PhonebookRecordInfo);
            binder::impl_deserialize_for_parcelable!(r#PhonebookRecordInfo);
            impl binder::binder_impl::ParcelableMetadata for r#PhonebookRecordInfo {
              fn get_descriptor() -> &'static str { "android.hardware.radio.sim.PhonebookRecordInfo" }
              fn get_stability(&self) -> binder::binder_impl::Stability { binder::binder_impl::Stability::Vintf }
            }
            pub(crate) mod mangled {
             pub use super::r#PhonebookRecordInfo as _7_android_8_hardware_5_radio_3_sim_19_PhonebookRecordInfo;
            }
          }
          pub mod PinState {
            /*
             * This file is auto-generated.  DO NOT MODIFY.
             * Using: /home/vlw/project/mainline/out/host/linux-x86/bin/aidl --lang=rust --structured --stability=vintf --version=3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio/3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.config/3 -o /tmp/aidl_v3_android_hardware_radio_sim /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/AppStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CardPowerState.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CardStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/Carrier.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CarrierInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CarrierRestrictions.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CdmaSubscriptionSource.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IccIo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IccIoResult.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/ImsiEncryptionInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSim.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSimIndication.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSimResponse.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PbReceivedStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PersoSubstate.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PhonebookCapacity.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PhonebookRecordInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PinState.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/Plmn.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SelectUiccSub.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SessionInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimApdu.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimLockMultiSimPolicy.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimRefreshResult.aidl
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
              r#PinState : [i32; 6] {
                r#UNKNOWN = 0,
                r#ENABLED_NOT_VERIFIED = 1,
                r#ENABLED_VERIFIED = 2,
                r#DISABLED = 3,
                r#ENABLED_BLOCKED = 4,
                r#ENABLED_PERM_BLOCKED = 5,
              }
            }
            pub(crate) mod mangled {
             pub use super::r#PinState as _7_android_8_hardware_5_radio_3_sim_8_PinState;
            }
          }
          pub mod Plmn {
            /*
             * This file is auto-generated.  DO NOT MODIFY.
             * Using: /home/vlw/project/mainline/out/host/linux-x86/bin/aidl --lang=rust --structured --stability=vintf --version=3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio/3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.config/3 -o /tmp/aidl_v3_android_hardware_radio_sim /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/AppStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CardPowerState.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CardStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/Carrier.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CarrierInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CarrierRestrictions.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CdmaSubscriptionSource.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IccIo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IccIoResult.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/ImsiEncryptionInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSim.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSimIndication.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSimResponse.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PbReceivedStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PersoSubstate.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PhonebookCapacity.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PhonebookRecordInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PinState.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/Plmn.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SelectUiccSub.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SessionInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimApdu.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimLockMultiSimPolicy.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimRefreshResult.aidl
             *
             * DO NOT CHECK THIS FILE INTO A CODE TREE (e.g. git, etc..).
             * ALWAYS GENERATE THIS FILE FROM UPDATED AIDL COMPILER
             * AS A BUILD INTERMEDIATE ONLY. THIS IS NOT SOURCE CODE.
             */
            #![forbid(unsafe_code)]
            #![cfg_attr(rustfmt, rustfmt_skip)]
            use alloc::boxed::Box;
            #[derive(Debug, Clone)]
            pub struct r#Plmn {
              pub r#mcc: alloc::string::String,
              pub r#mnc: alloc::string::String,
            }
            impl Default for r#Plmn {
              fn default() -> Self {
                Self {
                  r#mcc: Default::default(),
                  r#mnc: Default::default(),
                }
              }
            }
            impl binder::Parcelable for r#Plmn {
              fn write_to_parcel(&self, parcel: &mut binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
                parcel.sized_write(|subparcel| {
                  subparcel.write(&self.r#mcc)?;
                  subparcel.write(&self.r#mnc)?;
                  Ok(())
                })
              }
              fn read_from_parcel(&mut self, parcel: &binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
                parcel.sized_read(|subparcel| {
                  if subparcel.has_more_data() {
                    self.r#mcc = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#mnc = subparcel.read()?;
                  }
                  Ok(())
                })
              }
            }
            binder::impl_serialize_for_parcelable!(r#Plmn);
            binder::impl_deserialize_for_parcelable!(r#Plmn);
            impl binder::binder_impl::ParcelableMetadata for r#Plmn {
              fn get_descriptor() -> &'static str { "android.hardware.radio.sim.Plmn" }
              fn get_stability(&self) -> binder::binder_impl::Stability { binder::binder_impl::Stability::Vintf }
            }
            pub(crate) mod mangled {
             pub use super::r#Plmn as _7_android_8_hardware_5_radio_3_sim_4_Plmn;
            }
          }
          pub mod SelectUiccSub {
            /*
             * This file is auto-generated.  DO NOT MODIFY.
             * Using: /home/vlw/project/mainline/out/host/linux-x86/bin/aidl --lang=rust --structured --stability=vintf --version=3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio/3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.config/3 -o /tmp/aidl_v3_android_hardware_radio_sim /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/AppStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CardPowerState.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CardStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/Carrier.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CarrierInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CarrierRestrictions.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CdmaSubscriptionSource.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IccIo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IccIoResult.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/ImsiEncryptionInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSim.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSimIndication.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSimResponse.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PbReceivedStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PersoSubstate.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PhonebookCapacity.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PhonebookRecordInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PinState.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/Plmn.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SelectUiccSub.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SessionInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimApdu.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimLockMultiSimPolicy.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimRefreshResult.aidl
             *
             * DO NOT CHECK THIS FILE INTO A CODE TREE (e.g. git, etc..).
             * ALWAYS GENERATE THIS FILE FROM UPDATED AIDL COMPILER
             * AS A BUILD INTERMEDIATE ONLY. THIS IS NOT SOURCE CODE.
             */
            #![forbid(unsafe_code)]
            #![cfg_attr(rustfmt, rustfmt_skip)]
            use alloc::boxed::Box;
            #[derive(Debug, Clone)]
            pub struct r#SelectUiccSub {
              pub r#slot: i32,
              pub r#appIndex: i32,
              pub r#subType: i32,
              pub r#actStatus: i32,
            }
            pub const r#SUBSCRIPTION_TYPE_1: i32 = 0;
            pub const r#SUBSCRIPTION_TYPE_2: i32 = 1;
            pub const r#SUBSCRIPTION_TYPE_3: i32 = 2;
            pub const r#ACT_STATUS_DEACTIVATE: i32 = 0;
            pub const r#ACT_STATUS_ACTIVATE: i32 = 1;
            impl Default for r#SelectUiccSub {
              fn default() -> Self {
                Self {
                  r#slot: 0,
                  r#appIndex: 0,
                  r#subType: 0,
                  r#actStatus: 0,
                }
              }
            }
            impl binder::Parcelable for r#SelectUiccSub {
              fn write_to_parcel(&self, parcel: &mut binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
                parcel.sized_write(|subparcel| {
                  subparcel.write(&self.r#slot)?;
                  subparcel.write(&self.r#appIndex)?;
                  subparcel.write(&self.r#subType)?;
                  subparcel.write(&self.r#actStatus)?;
                  Ok(())
                })
              }
              fn read_from_parcel(&mut self, parcel: &binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
                parcel.sized_read(|subparcel| {
                  if subparcel.has_more_data() {
                    self.r#slot = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#appIndex = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#subType = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#actStatus = subparcel.read()?;
                  }
                  Ok(())
                })
              }
            }
            binder::impl_serialize_for_parcelable!(r#SelectUiccSub);
            binder::impl_deserialize_for_parcelable!(r#SelectUiccSub);
            impl binder::binder_impl::ParcelableMetadata for r#SelectUiccSub {
              fn get_descriptor() -> &'static str { "android.hardware.radio.sim.SelectUiccSub" }
              fn get_stability(&self) -> binder::binder_impl::Stability { binder::binder_impl::Stability::Vintf }
            }
            pub(crate) mod mangled {
             pub use super::r#SelectUiccSub as _7_android_8_hardware_5_radio_3_sim_13_SelectUiccSub;
            }
          }
          pub mod SessionInfo {
            /*
             * This file is auto-generated.  DO NOT MODIFY.
             * Using: /home/vlw/project/mainline/out/host/linux-x86/bin/aidl --lang=rust --structured --stability=vintf --version=3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio/3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.config/3 -o /tmp/aidl_v3_android_hardware_radio_sim /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/AppStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CardPowerState.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CardStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/Carrier.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CarrierInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CarrierRestrictions.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CdmaSubscriptionSource.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IccIo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IccIoResult.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/ImsiEncryptionInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSim.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSimIndication.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSimResponse.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PbReceivedStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PersoSubstate.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PhonebookCapacity.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PhonebookRecordInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PinState.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/Plmn.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SelectUiccSub.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SessionInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimApdu.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimLockMultiSimPolicy.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimRefreshResult.aidl
             *
             * DO NOT CHECK THIS FILE INTO A CODE TREE (e.g. git, etc..).
             * ALWAYS GENERATE THIS FILE FROM UPDATED AIDL COMPILER
             * AS A BUILD INTERMEDIATE ONLY. THIS IS NOT SOURCE CODE.
             */
            #![forbid(unsafe_code)]
            #![cfg_attr(rustfmt, rustfmt_skip)]
            use alloc::boxed::Box;
            #[derive(Debug, Clone)]
            pub struct r#SessionInfo {
              pub r#sessionId: i32,
              pub r#isEs10: bool,
            }
            impl Default for r#SessionInfo {
              fn default() -> Self {
                Self {
                  r#sessionId: 0,
                  r#isEs10: false,
                }
              }
            }
            impl binder::Parcelable for r#SessionInfo {
              fn write_to_parcel(&self, parcel: &mut binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
                parcel.sized_write(|subparcel| {
                  subparcel.write(&self.r#sessionId)?;
                  subparcel.write(&self.r#isEs10)?;
                  Ok(())
                })
              }
              fn read_from_parcel(&mut self, parcel: &binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
                parcel.sized_read(|subparcel| {
                  if subparcel.has_more_data() {
                    self.r#sessionId = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#isEs10 = subparcel.read()?;
                  }
                  Ok(())
                })
              }
            }
            binder::impl_serialize_for_parcelable!(r#SessionInfo);
            binder::impl_deserialize_for_parcelable!(r#SessionInfo);
            impl binder::binder_impl::ParcelableMetadata for r#SessionInfo {
              fn get_descriptor() -> &'static str { "android.hardware.radio.sim.SessionInfo" }
              fn get_stability(&self) -> binder::binder_impl::Stability { binder::binder_impl::Stability::Vintf }
            }
            pub(crate) mod mangled {
             pub use super::r#SessionInfo as _7_android_8_hardware_5_radio_3_sim_11_SessionInfo;
            }
          }
          pub mod SimApdu {
            /*
             * This file is auto-generated.  DO NOT MODIFY.
             * Using: /home/vlw/project/mainline/out/host/linux-x86/bin/aidl --lang=rust --structured --stability=vintf --version=3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio/3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.config/3 -o /tmp/aidl_v3_android_hardware_radio_sim /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/AppStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CardPowerState.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CardStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/Carrier.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CarrierInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CarrierRestrictions.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CdmaSubscriptionSource.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IccIo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IccIoResult.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/ImsiEncryptionInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSim.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSimIndication.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSimResponse.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PbReceivedStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PersoSubstate.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PhonebookCapacity.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PhonebookRecordInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PinState.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/Plmn.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SelectUiccSub.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SessionInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimApdu.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimLockMultiSimPolicy.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimRefreshResult.aidl
             *
             * DO NOT CHECK THIS FILE INTO A CODE TREE (e.g. git, etc..).
             * ALWAYS GENERATE THIS FILE FROM UPDATED AIDL COMPILER
             * AS A BUILD INTERMEDIATE ONLY. THIS IS NOT SOURCE CODE.
             */
            #![forbid(unsafe_code)]
            #![cfg_attr(rustfmt, rustfmt_skip)]
            use alloc::boxed::Box;
            #[derive(Debug, Clone)]
            pub struct r#SimApdu {
              pub r#sessionId: i32,
              pub r#cla: i32,
              pub r#instruction: i32,
              pub r#p1: i32,
              pub r#p2: i32,
              pub r#p3: i32,
              pub r#data: alloc::string::String,
              pub r#isEs10: bool,
            }
            impl Default for r#SimApdu {
              fn default() -> Self {
                Self {
                  r#sessionId: 0,
                  r#cla: 0,
                  r#instruction: 0,
                  r#p1: 0,
                  r#p2: 0,
                  r#p3: 0,
                  r#data: Default::default(),
                  r#isEs10: false,
                }
              }
            }
            impl binder::Parcelable for r#SimApdu {
              fn write_to_parcel(&self, parcel: &mut binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
                parcel.sized_write(|subparcel| {
                  subparcel.write(&self.r#sessionId)?;
                  subparcel.write(&self.r#cla)?;
                  subparcel.write(&self.r#instruction)?;
                  subparcel.write(&self.r#p1)?;
                  subparcel.write(&self.r#p2)?;
                  subparcel.write(&self.r#p3)?;
                  subparcel.write(&self.r#data)?;
                  subparcel.write(&self.r#isEs10)?;
                  Ok(())
                })
              }
              fn read_from_parcel(&mut self, parcel: &binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
                parcel.sized_read(|subparcel| {
                  if subparcel.has_more_data() {
                    self.r#sessionId = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#cla = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#instruction = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#p1 = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#p2 = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#p3 = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#data = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#isEs10 = subparcel.read()?;
                  }
                  Ok(())
                })
              }
            }
            binder::impl_serialize_for_parcelable!(r#SimApdu);
            binder::impl_deserialize_for_parcelable!(r#SimApdu);
            impl binder::binder_impl::ParcelableMetadata for r#SimApdu {
              fn get_descriptor() -> &'static str { "android.hardware.radio.sim.SimApdu" }
              fn get_stability(&self) -> binder::binder_impl::Stability { binder::binder_impl::Stability::Vintf }
            }
            pub(crate) mod mangled {
             pub use super::r#SimApdu as _7_android_8_hardware_5_radio_3_sim_7_SimApdu;
            }
          }
          pub mod SimLockMultiSimPolicy {
            /*
             * This file is auto-generated.  DO NOT MODIFY.
             * Using: /home/vlw/project/mainline/out/host/linux-x86/bin/aidl --lang=rust --structured --stability=vintf --version=3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio/3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.config/3 -o /tmp/aidl_v3_android_hardware_radio_sim /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/AppStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CardPowerState.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CardStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/Carrier.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CarrierInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CarrierRestrictions.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CdmaSubscriptionSource.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IccIo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IccIoResult.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/ImsiEncryptionInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSim.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSimIndication.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSimResponse.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PbReceivedStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PersoSubstate.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PhonebookCapacity.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PhonebookRecordInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PinState.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/Plmn.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SelectUiccSub.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SessionInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimApdu.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimLockMultiSimPolicy.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimRefreshResult.aidl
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
              r#SimLockMultiSimPolicy : [i32; 9] {
                r#NO_MULTISIM_POLICY = 0,
                r#ONE_VALID_SIM_MUST_BE_PRESENT = 1,
                r#APPLY_TO_ALL_SLOTS = 2,
                r#APPLY_TO_ONLY_SLOT_1 = 3,
                r#VALID_SIM_MUST_PRESENT_ON_SLOT_1 = 4,
                r#ACTIVE_SERVICE_ON_SLOT_1_TO_UNBLOCK_OTHER_SLOTS = 5,
                r#ACTIVE_SERVICE_ON_ANY_SLOT_TO_UNBLOCK_OTHER_SLOTS = 6,
                r#ALL_SIMS_MUST_BE_VALID = 7,
                r#SLOT_POLICY_OTHER = 8,
              }
            }
            pub(crate) mod mangled {
             pub use super::r#SimLockMultiSimPolicy as _7_android_8_hardware_5_radio_3_sim_21_SimLockMultiSimPolicy;
            }
          }
          pub mod SimRefreshResult {
            /*
             * This file is auto-generated.  DO NOT MODIFY.
             * Using: /home/vlw/project/mainline/out/host/linux-x86/bin/aidl --lang=rust --structured --stability=vintf --version=3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio/3 -I /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.config/3 -o /tmp/aidl_v3_android_hardware_radio_sim /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/AppStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CardPowerState.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CardStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/Carrier.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CarrierInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CarrierRestrictions.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/CdmaSubscriptionSource.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IccIo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IccIoResult.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/ImsiEncryptionInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSim.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSimIndication.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/IRadioSimResponse.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PbReceivedStatus.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PersoSubstate.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PhonebookCapacity.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PhonebookRecordInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/PinState.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/Plmn.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SelectUiccSub.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SessionInfo.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimApdu.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimLockMultiSimPolicy.aidl /home/vlw/project/mainline/hardware/interfaces/radio/aidl/aidl_api/android.hardware.radio.sim/3/android/hardware/radio/sim/SimRefreshResult.aidl
             *
             * DO NOT CHECK THIS FILE INTO A CODE TREE (e.g. git, etc..).
             * ALWAYS GENERATE THIS FILE FROM UPDATED AIDL COMPILER
             * AS A BUILD INTERMEDIATE ONLY. THIS IS NOT SOURCE CODE.
             */
            #![forbid(unsafe_code)]
            #![cfg_attr(rustfmt, rustfmt_skip)]
            use alloc::boxed::Box;
            #[derive(Debug, Clone)]
            pub struct r#SimRefreshResult {
              pub r#type: i32,
              pub r#efId: i32,
              pub r#aid: alloc::string::String,
            }
            pub const r#TYPE_SIM_FILE_UPDATE: i32 = 0;
            pub const r#TYPE_SIM_INIT: i32 = 1;
            pub const r#TYPE_SIM_RESET: i32 = 2;
            impl Default for r#SimRefreshResult {
              fn default() -> Self {
                Self {
                  r#type: 0,
                  r#efId: 0,
                  r#aid: Default::default(),
                }
              }
            }
            impl binder::Parcelable for r#SimRefreshResult {
              fn write_to_parcel(&self, parcel: &mut binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
                parcel.sized_write(|subparcel| {
                  subparcel.write(&self.r#type)?;
                  subparcel.write(&self.r#efId)?;
                  subparcel.write(&self.r#aid)?;
                  Ok(())
                })
              }
              fn read_from_parcel(&mut self, parcel: &binder::binder_impl::BorrowedParcel) -> core::result::Result<(), binder::StatusCode> {
                parcel.sized_read(|subparcel| {
                  if subparcel.has_more_data() {
                    self.r#type = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#efId = subparcel.read()?;
                  }
                  if subparcel.has_more_data() {
                    self.r#aid = subparcel.read()?;
                  }
                  Ok(())
                })
              }
            }
            binder::impl_serialize_for_parcelable!(r#SimRefreshResult);
            binder::impl_deserialize_for_parcelable!(r#SimRefreshResult);
            impl binder::binder_impl::ParcelableMetadata for r#SimRefreshResult {
              fn get_descriptor() -> &'static str { "android.hardware.radio.sim.SimRefreshResult" }
              fn get_stability(&self) -> binder::binder_impl::Stability { binder::binder_impl::Stability::Vintf }
            }
            pub(crate) mod mangled {
             pub use super::r#SimRefreshResult as _7_android_8_hardware_5_radio_3_sim_16_SimRefreshResult;
            }
          }
        }
      }
    }
  }
}
pub mod mangled {
  pub use android_hardware_radio_config::mangled::*;
  pub use android_hardware_radio::mangled::*;
  pub use super::aidl::android::hardware::radio::sim::AppStatus::mangled::*;
  pub use super::aidl::android::hardware::radio::sim::CardPowerState::mangled::*;
  pub use super::aidl::android::hardware::radio::sim::CardStatus::mangled::*;
  pub use super::aidl::android::hardware::radio::sim::CarrierInfo::mangled::*;
  pub use super::aidl::android::hardware::radio::sim::CarrierRestrictions::mangled::*;
  pub use super::aidl::android::hardware::radio::sim::Carrier::mangled::*;
  pub use super::aidl::android::hardware::radio::sim::CdmaSubscriptionSource::mangled::*;
  pub use super::aidl::android::hardware::radio::sim::IccIoResult::mangled::*;
  pub use super::aidl::android::hardware::radio::sim::IccIo::mangled::*;
  pub use super::aidl::android::hardware::radio::sim::ImsiEncryptionInfo::mangled::*;
  pub use super::aidl::android::hardware::radio::sim::IRadioSimIndication::mangled::*;
  pub use super::aidl::android::hardware::radio::sim::IRadioSimResponse::mangled::*;
  pub use super::aidl::android::hardware::radio::sim::IRadioSim::mangled::*;
  pub use super::aidl::android::hardware::radio::sim::PbReceivedStatus::mangled::*;
  pub use super::aidl::android::hardware::radio::sim::PersoSubstate::mangled::*;
  pub use super::aidl::android::hardware::radio::sim::PhonebookCapacity::mangled::*;
  pub use super::aidl::android::hardware::radio::sim::PhonebookRecordInfo::mangled::*;
  pub use super::aidl::android::hardware::radio::sim::PinState::mangled::*;
  pub use super::aidl::android::hardware::radio::sim::Plmn::mangled::*;
  pub use super::aidl::android::hardware::radio::sim::SelectUiccSub::mangled::*;
  pub use super::aidl::android::hardware::radio::sim::SessionInfo::mangled::*;
  pub use super::aidl::android::hardware::radio::sim::SimApdu::mangled::*;
  pub use super::aidl::android::hardware::radio::sim::SimLockMultiSimPolicy::mangled::*;
  pub use super::aidl::android::hardware::radio::sim::SimRefreshResult::mangled::*;
}
