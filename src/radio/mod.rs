/*
 * mm-radio HAL (https://github.com/GloDroid/mm-radio)
 *
 * SPDX-License-Identifier: GPL-3.0-only
 * Copyright (C) 2023 The GloDroid Project
 */

pub(crate) mod fake_icc_profile;
pub(crate) mod qmi_uim;
pub(crate) mod radio_config;
pub(crate) mod radio_data;
pub(crate) mod radio_messaging;
pub(crate) mod radio_modem;
pub(crate) mod radio_network;
pub(crate) mod radio_sim;
pub(crate) mod radio_voice;
pub(crate) mod rtnl;

pub(crate) mod network_modes {
    //! Translate Android RAF bitmaps and ModemManager (allowed, preferred) pairs.
    use android_hardware_radio::aidl::android::hardware::radio::RadioAccessFamily::RadioAccessFamily as Raf;

    pub(crate) const G2: u32 = 1 << 1;
    pub(crate) const G3: u32 = 1 << 2;
    pub(crate) const G4: u32 = 1 << 3;
    pub(crate) const G5: u32 = 1 << 4;
    const MASK: u32 = G2 | G3 | G4 | G5;
    const GROUPS: [(u32, i32); 4] = [
        (G2, Raf::GSM.0 | Raf::GPRS.0 | Raf::EDGE.0),
        (G3, Raf::UMTS.0 | Raf::HSDPA.0 | Raf::HSUPA.0 | Raf::HSPA.0 | Raf::HSPAP.0),
        (G4, Raf::LTE.0),
        (G5, Raf::NR.0),
    ];

    pub(crate) fn to_raf(modes: u32) -> i32 {
        GROUPS.iter().fold(0, |raf, &(bit, group)| {
            if modes & bit != 0 { raf | group } else { raf }
        })
    }

    pub(crate) fn from_raf(raf: i32) -> u32 {
        let normalized = if raf & Raf::LTE_CA.0 != 0 { raf | Raf::LTE.0 } else { raf };
        GROUPS.iter().fold(0, |modes, &(bit, group)| {
            if normalized & group != 0 { modes | bit } else { modes }
        })
    }

    pub(crate) fn supported(pairs: &[(u32, u32)], caps: u32) -> u32 {
        // A wildcard is not proof of NR support. MM_MODEM_CAPABILITY_5GNR is bit 6.
        let modes = pairs.iter().filter(|p| p.0 != u32::MAX)
            .fold(0, |m, p| m | (p.0 & MASK));
        if modes != 0 && !pairs.iter().any(|p| p.0 == u32::MAX) {
            return modes;
        }
        let legacy = G2 | G3 | G4;
        let nr = caps != u32::MAX && caps & (1 << 6) != 0;
        modes | legacy | if nr { G5 } else { 0 }
    }

    pub(crate) fn choose(raf: i32, pairs: &[(u32, u32)], caps: u32) -> Option<(u32, u32)> {
        let wanted = from_raf(raf) & supported(pairs, caps);
        if wanted == 0 { return None; }
        // Keep LTE fallback whenever requested. Never expand an Android mask,
        // even if the modem supports only combinations that include GSM.
        let required = if wanted & G4 != 0 { G4 } else { wanted & G5 };
        let best = pairs.iter().copied().filter(|&(allowed, pref)| {
            allowed != 0 && allowed & !wanted == 0 && allowed & required == required
                && (pref == 0 || (pref.is_power_of_two() && allowed & pref != 0))
        }).max_by_key(|&(allowed, pref)| {
            let top = 1u32 << (31 - allowed.leading_zeros());
            (allowed & G5 != 0, allowed.count_ones(), pref == top, pref == 0, pref)
        });
        if pairs.is_empty() || pairs.iter().any(|p| p.0 == u32::MAX) {
            if best.is_none_or(|p| p.0 != wanted) {
                return Some((wanted, 0));
            }
        }
        best
    }
}
