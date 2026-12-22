/*
 * mm-radio HAL (https://github.com/GloDroid/mm-radio)
 *
 * SPDX-License-Identifier: GPL-3.0-only
 * Copyright (C) 2023 The GloDroid Project
 */

// Ref: http://www.sendsms.cn/download/SMS_PDU-mode.PDF
// Ref: https://en.wikipedia.org/wiki/Concatenated_SMS
// Ref: 3GPP TS 23.040

use crate::utils::pdu_helpers::address::address_from_pdu;
use crate::utils::pdu_helpers::div_round_up;
use crate::utils::pdu_helpers::gsm7::gsm7_pdu_to_string_with_offset;

use super::error::Error;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SmsConcatInfo {
    pub ref_num: u16,
    pub total_parts: u8,
    pub seq_num: u8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DecodedSmsSubmit {
    pub destination: String,
    pub text: String,
    pub data: Option<Vec<u8>>,
    pub delivery_report_request: bool,
    pub concat: Option<SmsConcatInfo>,
}

fn parse_udh(pdu: &str) -> Result<(usize, Option<SmsConcatInfo>), Error> {
    if pdu.len() < 2 {
        return Err(Error::new("UDH truncated"));
    }
    let udhl = usize::from_str_radix(&pdu[..2], 16)?;
    let udh_bytes = 1 + udhl;
    if pdu.len() < udh_bytes * 2 {
        return Err(Error::new("UDH extends past PDU"));
    }

    let mut concat = None;
    let mut pos = 1usize; // byte offset inside UDH
    while pos + 2 <= udh_bytes {
        let iei = u8::from_str_radix(&pdu[pos * 2..pos * 2 + 2], 16)?;
        let iedl = usize::from_str_radix(&pdu[pos * 2 + 2..pos * 2 + 4], 16)?;
        pos += 2;
        if pos + iedl > udh_bytes {
            return Err(Error::new("Truncated SMS header element"));
        }
        // ModemManager reconstructs the TPDU from text/data. Dropping an
        // application port or language table would silently change meaning.
        if !matches!(iei, 0 | 8) {
            return Err(Error::new("Unsupported SMS header element"));
        }
        if concat.is_some() || iedl != if iei == 0 { 3 } else { 4 } {
            return Err(Error::new("Invalid concatenation header"));
        }
        if iei == 0x00 && iedl == 3 {
            // 8-bit concatenated SMS reference
            let ref_num = u8::from_str_radix(&pdu[pos * 2..pos * 2 + 2], 16)? as u16;
            let total_parts = u8::from_str_radix(&pdu[pos * 2 + 2..pos * 2 + 4], 16)?;
            let seq_num = u8::from_str_radix(&pdu[pos * 2 + 4..pos * 2 + 6], 16)?;
            if total_parts > 0 && seq_num > 0 && seq_num <= total_parts {
                concat = Some(SmsConcatInfo { ref_num, total_parts, seq_num });
            }
        } else if iei == 0x08 && iedl == 4 {
            // 16-bit concatenated SMS reference
            let ref_num = u16::from_str_radix(&pdu[pos * 2..pos * 2 + 4], 16)?;
            let total_parts = u8::from_str_radix(&pdu[pos * 2 + 4..pos * 2 + 6], 16)?;
            let seq_num = u8::from_str_radix(&pdu[pos * 2 + 6..pos * 2 + 8], 16)?;
            if total_parts > 0 && seq_num > 0 && seq_num <= total_parts {
                concat = Some(SmsConcatInfo { ref_num, total_parts, seq_num });
            }
        }
        if concat.is_none() {
            return Err(Error::new("Invalid segment sequence"));
        }
        pos += iedl;
    }

    if pos != udh_bytes { return Err(Error::new("Trailing UDH byte")); }
    Ok((udh_bytes, concat))
}

pub(crate) fn sms_submit_decode(in_pdu: &str) -> Result<DecodedSmsSubmit, Error> {
    let mut pdu = in_pdu;
    if pdu.len() % 2 != 0 || !pdu.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(Error::new("Malformed SMS-SUBMIT hex"));
    }
    if pdu.len() < 4 {
        return Err(Error::new("SMS-SUBMIT PDU too short"));
    }

    let first_octet = u8::from_str_radix(&pdu[..2], 16)?;
    // bits 0-1: TP-MTI (message type indicator)
    let tp_mti = first_octet & 0b0000_0011;
    // bits 3-4: TP-VPF (validity period format)
    let tp_vpf = (first_octet & 0b0001_1000) >> 3;
    // bit 5: TP-SRR (status report request)
    let tp_srr = (first_octet & 0b0010_0000) != 0;
    // bit 6: TP-UDHI (user data header indicator)
    let tp_udhi = (first_octet & 0b0100_0000) != 0;

    if tp_mti != 0b0000_0001 {
        return Err(Error::new("Not a SMS-SUBMIT"));
    }

    pdu = &pdu[2..];
    // TP-MR (message reference)
    let _tp_mr = u8::from_str_radix(&pdu[..2], 16)?;
    pdu = &pdu[2..];

    // TP-DA
    let (destination, addr_len) = address_from_pdu(pdu, false)?;
    pdu = &pdu[addr_len..];

    if pdu.len() < 6 {
        return Err(Error::new("SMS-SUBMIT PDU truncated before PID/DCS/UDL"));
    }

    // TP-PID (protocol identifier)
    let tp_pid = u8::from_str_radix(&pdu[..2], 16)?;
    pdu = &pdu[2..];

    // TP-DCS (data coding scheme)
    let tp_dcs = u8::from_str_radix(&pdu[..2], 16)?;
    pdu = &pdu[2..];

    // TP-VP (validity period): 0b00 = absent, 0b10 = 1 octet (relative), 0b01/0b11 = 7 octets
    let vp_octets = match tp_vpf {
        0b00 => 0,
        0b10 => 1,
        _ => 7,
    };
    if pdu.len() < vp_octets * 2 + 2 {
        return Err(Error::new("SMS-SUBMIT PDU truncated in VP/UDL"));
    }
    pdu = &pdu[vp_octets * 2..];

    // TP-UDL (septets for GSM-7, octets for 8-bit/UCS-2)
    let tp_udl = usize::from_str_radix(&pdu[..2], 16)?;
    pdu = &pdu[2..];

    // bits 2-3 of TP-DCS: 00 = GSM-7, 01 = 8-bit data, 10 = UCS-2 (UTF-16BE)
    let tp_dcs_encoding = (tp_dcs & 0b0000_1100) >> 2;
    let encoding_is_gsm7 = tp_dcs_encoding == 0b00;
    let encoding_is_8bit = tp_dcs_encoding == 0b01;
    let encoding_is_ucs2 = tp_dcs_encoding == 0b10;

    if !matches!(tp_dcs, 0 | 4 | 8) || tp_pid != 0 || pdu.len() > 280 {
        return Err(Error::new("Unsupported SMS coding, protocol or length"));
    }
    let (udh_bytes, concat) = if tp_udhi { parse_udh(pdu)? } else { (0, None) };

    let mut text = String::new();
    let mut data = None;

    if encoding_is_gsm7 {
        let total_ud_bytes = div_round_up(tp_udl * 7, 8);
        if pdu.len() < total_ud_bytes * 2 {
            return Err(Error::new("GSM-7 user data truncated"));
        }
        let udh_septets = div_round_up(udh_bytes * 8, 7);
        let fill_bits = udh_septets * 7 - udh_bytes * 8;
        let text_septets = tp_udl.checked_sub(udh_septets)
            .ok_or(Error::new("GSM-7 header exceeds user data"))?;
        if udh_bytes <= total_ud_bytes && text_septets > 0 {
            let payload_hex = &pdu[udh_bytes * 2..total_ud_bytes * 2];
            text = gsm7_pdu_to_string_with_offset(payload_hex, fill_bits, text_septets)?;
        }
        pdu = &pdu[total_ud_bytes * 2..];
    } else if encoding_is_ucs2 {
        if pdu.len() < tp_udl * 2 || tp_udl < udh_bytes {
            return Err(Error::new("UCS-2 user data truncated"));
        }
        let payload_bytes = tp_udl - udh_bytes;
        if payload_bytes % 2 != 0 { return Err(Error::new("Odd UCS-2 length")); }
        let payload_hex = &pdu[udh_bytes * 2..tp_udl * 2];
        let mut units = Vec::with_capacity(payload_bytes / 2);
        for i in 0..payload_bytes / 2 {
            let u = u16::from_str_radix(&payload_hex[i * 4..i * 4 + 4], 16)?;
            units.push(u);
        }
        text = String::from_utf16(&units)
            .map_err(|_| Error::new("Invalid UCS-2 message"))?;
        pdu = &pdu[tp_udl * 2..];
    } else if encoding_is_8bit {
        if pdu.len() < tp_udl * 2 || tp_udl < udh_bytes {
            return Err(Error::new("8-bit user data truncated"));
        }
        let payload_hex = &pdu[udh_bytes * 2..tp_udl * 2];
        let mut bytes = Vec::with_capacity(tp_udl - udh_bytes);
        for i in 0..(tp_udl - udh_bytes) {
            bytes.push(u8::from_str_radix(&payload_hex[i * 2..i * 2 + 2], 16)?);
        }
        data = Some(bytes);
        pdu = &pdu[tp_udl * 2..];
    } else {
        return Err(Error::new("Unsupported encoding"));
    }

    if !pdu.is_empty() {
        return Err(Error::new("PDU was not fully parsed"));
    }

    Ok(DecodedSmsSubmit {
        destination,
        text,
        data,
        delivery_report_request: tp_srr,
        concat,
    })
}

#[cfg(test)]
mod tests {
    #[warn(clippy::unwrap_used, clippy::expect_used)]
    use super::*;

    #[test]
    fn test_sms_submit_decode() {
        let d = sms_submit_decode(
            "01000C9183103254769800001DD4F29C0E6A97E7F3F0B90C32BFE5A076BB250F93D36F1032C804",
        )
        .unwrap();
        assert_eq!(d.destination, "+380123456789");
        assert_eq!(d.text, "Test message for mm-radio HAL");
        assert!(d.concat.is_none());

        let d = sms_submit_decode(
            "01000C918310325476980008460422043504410442043E043204350020043F043E043204560434043E043C043B0435043D043D044F0020044300200444043E0440043C04300442045600200055004300530032"
        ).unwrap();
        assert_eq!(d.destination, "+380123456789");
        assert_eq!(d.text, "Тестове повідомлення у форматі UCS2");

        let d = sms_submit_decode("0100038146F3000003D3F61C").unwrap();
        assert_eq!(d.destination, "643");
        assert_eq!(d.text, "Sms");

        let d = sms_submit_decode("01000A812143658709000007C434393D469701").unwrap();
        assert_eq!(d.destination, "1234567890");
        assert_eq!(d.text, "Didiche");

        let d = sms_submit_decode("0100038188F8000002C802").unwrap();
        assert_eq!(d.destination, "888");
        assert_eq!(d.text, "Hé");

        // VTS lowercase hex test
        let d = sms_submit_decode("01000b916105770203f3000006d4f29c3e9b01").unwrap();
        assert_eq!(d.destination, "+16507720303");
        assert_eq!(d.text, "Test33");
    }

    #[test]
    fn test_sms_submit_decode_ucs2_multipart_and_emoji() {
        // first_octet=0x41 (SMS-SUBMIT + TP-UDHI), MR=0x00, DA=+375297811640, PID=0x00, DCS=0x08 (UCS-2)
        // UDH: 05 00 03 2A 02 01 (ref=0x2A, total=2, seq=1) -> 6 bytes
        // Text: "Привет 😀" -> 041F 0440 0438 0432 0435 0442 0020 D83D DE00 (18 bytes)
        // UDL = 6 + 18 = 24 = 0x18
        let pdu = "41000C917325791861040008180500032A0201041F044004380432043504420020D83DDE00";
        let d = sms_submit_decode(pdu).unwrap();
        assert_eq!(d.destination, "+375297811640");
        assert_eq!(d.text, "Привет 😀");
        assert_eq!(
            d.concat,
            Some(SmsConcatInfo { ref_num: 0x2A, total_parts: 2, seq_num: 1 })
        );
    }

    #[test]
    fn test_sms_submit_decode_gsm7_multipart_udh() {
        // first_octet=0x41 (SMS-SUBMIT + TP-UDHI), MR=0x00, DA=888, PID=0x00, DCS=0x00 (GSM-7)
        // UDH: 05 00 03 01 02 01 (6 bytes = 48 bits -> 7 septets, 1 fill bit)
        // Text: "Hello" (5 septets) -> UDL = 7 + 5 = 12 (0x0C)
        // "Hello" in GSM-7: H(0x48), e(0x65), l(0x6C), l(0x6C), o(0x6F)
        // Packed with 1 leading fill bit:
        // bit 0: 0
        // bits 1..7:   H = 1001000 -> byte0 = 0b1001000_0 = 0x90
        // bits 8..14:  e = 1100101 -> byte1 = 0b0_1100101 = 0x65 (Wait: bit15 is LSB of l=0)
        // Let's verify:
        // byte0: fill(0) | (0x48 << 1) = 0x90
        // byte1: (0x65 << 0) | ((0x6C & 1) << 7) = 0x65
        // byte2: (0x6C >> 1) | ((0x6C & 3) << 6) = 0x36 | 0x00 = 0x36
        // byte3: (0x6C >> 2) | ((0x6F & 7) << 5) = 0x1B | 0xE0 = 0xFB
        // byte4: (0x6F >> 3) = 0x0D
        let pdu = "4100038188F800000C050003010201906536FB0D";
        let d = sms_submit_decode(pdu).unwrap();
        assert_eq!(d.destination, "888");
        assert_eq!(d.text, "Hello");
        assert_eq!(
            d.concat,
            Some(SmsConcatInfo { ref_num: 1, total_parts: 2, seq_num: 1 })
        );
    }
}
