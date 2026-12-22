/*
 * mm-radio HAL (https://github.com/GloDroid/mm-radio)
 *
 * SPDX-License-Identifier: GPL-3.0-only
 * Copyright (C) 2023 The GloDroid Project
 */

use android_hardware_radio_sim::aidl::android::hardware::radio::sim::IccIo::IccIo;
use android_hardware_radio_sim::aidl::android::hardware::radio::sim::IccIoResult::IccIoResult;

fn to_iccio_result(sw1: i32, sw2: i32, payload: &str) -> IccIoResult {
    IccIoResult { sw1, sw2, simResponse: payload.to_string() }
}

pub(crate) fn is_iccid_read(input: &IccIo) -> bool {
    input.command == 0xb0 && input.fileId == 0x2fe2 && input.path.eq_ignore_ascii_case("3F00")
}

// EF_ICCID is a ten-byte transparent file. Decimal digits are stored low
// nibble first. ModemManager may omit the terminating filler nibble.
fn encode_iccid(identifier: &str) -> Option<String> {
    let digits = identifier.trim_end_matches(['F', 'f']);
    if identifier.len() > 20 || !(18..=20).contains(&digits.len())
        || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let mut bytes = [b'F'; 20];
    for (i, digit) in digits.bytes().enumerate() {
        bytes[i ^ 1] = digit;
    }
    String::from_utf8(bytes.to_vec()).ok()
}

pub(crate) fn get_default_sim_io(input: &IccIo, identifier: Option<&str>) -> IccIoResult {
    if input.fileId != 0x2fe2 || !input.path.eq_ignore_ascii_case("3F00") {
        return to_iccio_result(0x6a, 0x82, "");
    }
    if input.command == 0xc0 && input.p1 == 0 && input.p2 == 0 {
        let metadata = "0000000a2fe204000fa0aa01020000";
        let n = input.p3.clamp(0, 15) as usize;
        return to_iccio_result(0x90, 0, &metadata[..2 * n]);
    }
    if !is_iccid_read(input) {
        return to_iccio_result(0x6a, 0x82, "");
    }
    if input.p1 != 0 || !(0..10).contains(&input.p2) {
        return to_iccio_result(0x6b, 0, "");
    }
    if !(1..=10 - input.p2).contains(&input.p3) {
        return to_iccio_result(0x67, 0, "");
    }
    let Some(data) = identifier.and_then(encode_iccid) else {
        return to_iccio_result(0x6a, 0x82, "");
    };
    let start = input.p2 as usize * 2;
    to_iccio_result(0x90, 0, &data[start..start + input.p3 as usize * 2])
}
