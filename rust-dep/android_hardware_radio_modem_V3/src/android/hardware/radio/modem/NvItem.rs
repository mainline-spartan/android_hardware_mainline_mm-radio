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
use binder::declare_binder_enum;
declare_binder_enum! {
  #[deprecated = "NV APIs are deprecated starting from Android U."]
  #[repr(align(4))]
  r#NvItem : [i32; 41] {
    r#CDMA_MEID = 1,
    r#CDMA_MIN = 2,
    r#CDMA_MDN = 3,
    r#CDMA_ACCOLC = 4,
    r#DEVICE_MSL = 11,
    r#RTN_RECONDITIONED_STATUS = 12,
    r#RTN_ACTIVATION_DATE = 13,
    r#RTN_LIFE_TIMER = 14,
    r#RTN_LIFE_CALLS = 15,
    r#RTN_LIFE_DATA_TX = 16,
    r#RTN_LIFE_DATA_RX = 17,
    r#OMADM_HFA_LEVEL = 18,
    r#MIP_PROFILE_NAI = 31,
    r#MIP_PROFILE_HOME_ADDRESS = 32,
    r#MIP_PROFILE_AAA_AUTH = 33,
    r#MIP_PROFILE_HA_AUTH = 34,
    r#MIP_PROFILE_PRI_HA_ADDR = 35,
    r#MIP_PROFILE_SEC_HA_ADDR = 36,
    r#MIP_PROFILE_REV_TUN_PREF = 37,
    r#MIP_PROFILE_HA_SPI = 38,
    r#MIP_PROFILE_AAA_SPI = 39,
    r#MIP_PROFILE_MN_HA_SS = 40,
    r#MIP_PROFILE_MN_AAA_SS = 41,
    r#CDMA_PRL_VERSION = 51,
    r#CDMA_BC10 = 52,
    r#CDMA_BC14 = 53,
    r#CDMA_SO68 = 54,
    r#CDMA_SO73_COP0 = 55,
    r#CDMA_SO73_COP1TO7 = 56,
    r#CDMA_1X_ADVANCED_ENABLED = 57,
    r#CDMA_EHRPD_ENABLED = 58,
    r#CDMA_EHRPD_FORCED = 59,
    r#LTE_BAND_ENABLE_25 = 71,
    r#LTE_BAND_ENABLE_26 = 72,
    r#LTE_BAND_ENABLE_41 = 73,
    r#LTE_SCAN_PRIORITY_25 = 74,
    r#LTE_SCAN_PRIORITY_26 = 75,
    r#LTE_SCAN_PRIORITY_41 = 76,
    r#LTE_HIDDEN_BAND_PRIORITY_25 = 77,
    r#LTE_HIDDEN_BAND_PRIORITY_26 = 78,
    r#LTE_HIDDEN_BAND_PRIORITY_41 = 79,
  }
}
pub(crate) mod mangled {
 pub use super::r#NvItem as _7_android_8_hardware_5_radio_5_modem_6_NvItem;
}
