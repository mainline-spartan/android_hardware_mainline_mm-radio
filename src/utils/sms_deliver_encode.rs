/*
 * mm-radio HAL (https://github.com/GloDroid/mm-radio)
 *
 * SPDX-License-Identifier: GPL-3.0-only
 * Copyright (C) 2023 The GloDroid Project
 */

// Ref: http://www.sendsms.cn/download/SMS_PDU-mode.PDF
// Ref: 3GPP TS 23.040, 3GPP TS 23.041

use std::sync::atomic::{AtomicU8, Ordering};

use crate::utils::pdu_helpers::address::address_to_pdu;
use crate::utils::pdu_helpers::time::Timestamp;

use super::error::Error;

static CONCAT_REF: AtomicU8 = AtomicU8::new(1);

const MAX_UCS2_SINGLE_UNITS: usize = 70; // 140 octets
const MAX_UCS2_CONCAT_UNITS: usize = 67; // 134 octets + 6-octet UDH = 140 octets

fn split_utf16_chunks(units: &[u16], max_units: usize) -> Vec<&[u16]> {
    let mut chunks = Vec::new();
    let mut start = 0;
    while start < units.len() {
        let mut end = std::cmp::min(start + max_units, units.len());
        // Never split a UTF-16 surrogate pair across segments
        if end < units.len() && (0xD800..=0xDBFF).contains(&units[end - 1]) && end - start > 1 {
            end -= 1;
        }
        chunks.push(&units[start..end]);
        start = end;
    }
    chunks
}

pub(crate) fn sms_deliver_encode(
    address: &str,
    text: &str,
    timestamp: &str,
) -> Result<Vec<String>, Error> {
    let addr_pdu = address_to_pdu(address, false)?;
    let ts_pdu = Timestamp::from_mm_format(timestamp)?.to_pdu();
    let units: Vec<u16> = text.encode_utf16().collect();

    if units.len() <= MAX_UCS2_SINGLE_UNITS {
        let mut pdu = String::new();
        // SMS-DELIVER (TP-MTI=00, TP-UDHI=0)
        pdu.push_str("00");
        pdu.push_str(&addr_pdu);
        pdu.push_str("00"); // TP-PID
        pdu.push_str("08"); // TP-DCS (UCS-2 / UTF-16BE)
        pdu.push_str(&ts_pdu);
        pdu.push_str(&format!("{:02X}", units.len() * 2));
        for u in units {
            pdu.push_str(&format!("{u:04X}"));
        }
        return Ok(vec![pdu]);
    }

    let chunks = split_utf16_chunks(&units, MAX_UCS2_CONCAT_UNITS);
    let total = u8::try_from(chunks.len()).map_err(|_| Error::new("Too many SMS segments"))?;
    let ref_num = CONCAT_REF.fetch_add(1, Ordering::Relaxed);
    let mut pdus = Vec::with_capacity(total as usize);

    for (idx, chunk) in chunks.into_iter().take(total as usize).enumerate() {
        let seq = (idx + 1) as u8;
        let mut pdu = String::new();
        // SMS-DELIVER with TP-UDHI=1 (0x40)
        pdu.push_str("40");
        pdu.push_str(&addr_pdu);
        pdu.push_str("00"); // TP-PID
        pdu.push_str("08"); // TP-DCS (UCS-2 / UTF-16BE)
        pdu.push_str(&ts_pdu);
        // UDL = 6 bytes UDH + chunk bytes
        let udl = 6 + chunk.len() * 2;
        pdu.push_str(&format!("{udl:02X}"));
        // 8-bit concat UDH: UDHL=05, IEI=00, IEDL=03, ref, total, seq
        pdu.push_str(&format!("050003{ref_num:02X}{total:02X}{seq:02X}"));
        for &u in chunk {
            pdu.push_str(&format!("{u:04X}"));
        }
        pdus.push(pdu);
    }

    Ok(pdus)
}

pub(crate) fn sms_status_report_encode(
    message_ref: u8,
    address: &str,
    timestamp: &str,
    discharge_timestamp: &str,
    status: u8,
) -> Result<String, Error> {
    let mut pdu = String::new();
    // SMS-STATUS-REPORT (TP-MTI = 0b10)
    pdu.push_str("02");
    pdu.push_str(&format!("{message_ref:02X}"));
    pdu.push_str(&address_to_pdu(address, false)?);
    pdu.push_str(&Timestamp::from_mm_format(timestamp)?.to_pdu());
    let discharge = if discharge_timestamp.is_empty() { timestamp } else { discharge_timestamp };
    pdu.push_str(&Timestamp::from_mm_format(discharge)?.to_pdu());
    pdu.push_str(&format!("{status:02X}"));
    Ok(pdu)
}

/// Encode a GSM Cell Broadcast message into standard 88-byte 3GPP TS 23.041 pages (UCS-2).
pub(crate) fn cbm_pdu_encode(
    channel: u16,
    message_code: u16,
    update: u8,
    text: &str,
) -> Vec<Vec<u8>> {
    // 88 bytes total: 6-byte header + 82-byte payload (41 UTF-16BE code units)
    let units: Vec<u16> = text.encode_utf16().collect();
    let chunks = if units.is_empty() { vec![&[][..]] } else { split_utf16_chunks(&units, 41) };
    let total = std::cmp::min(chunks.len(), 15) as u8;
    // Serial Number: GS=00 (cell wide immediate) | Message Code (10 bits) | Update Number (4 bits)
    let serial: u16 = ((message_code & 0x03FF) << 4) | ((update & 0x0F) as u16);

    let mut pages = Vec::with_capacity(total as usize);
    for (idx, chunk) in chunks.into_iter().take(total as usize).enumerate() {
        let page_num = (idx + 1) as u8;
        let mut pdu = vec![0x00u8; 88];
        pdu[0] = (serial >> 8) as u8;
        pdu[1] = (serial & 0xFF) as u8;
        pdu[2] = (channel >> 8) as u8;
        pdu[3] = (channel & 0xFF) as u8;
        pdu[4] = 0x48; // DCS: uncompressed UCS-2
        pdu[5] = (page_num << 4) | (total & 0x0F);
        for (i, &u) in chunk.iter().enumerate() {
            pdu[6 + i * 2] = (u >> 8) as u8;
            pdu[6 + i * 2 + 1] = (u & 0xFF) as u8;
        }
        // Pad remaining bytes with CR (0x000D) per 3GPP TS 23.041
        for i in chunk.len()..41 {
            pdu[6 + i * 2] = 0x00;
            pdu[6 + i * 2 + 1] = 0x0D;
        }
        pages.push(pdu);
    }
    pages
}

#[cfg(test)]
mod tests {
    #[warn(clippy::unwrap_used, clippy::expect_used)]
    use super::*;

    #[test]
    fn test_sms_deliver_encode_single() {
        let pdus = sms_deliver_encode("diafaan", "diafaan.com", "2011-01-11 13:25:41+00").unwrap();
        assert_eq!(pdus.len(), 1);
        assert_eq!(
            pdus[0],
            "000DD0E474D81C0EBB0100081110113152140016006400690061006600610061006E002E0063006F006D"
        );

        let text = "Послуга тимчасово недоступна. Спробуйте будь ласка пізніше.";
        let pdus = sms_deliver_encode("+123456789", text, "2019-02-15 21:52:19+00").unwrap();
        assert_eq!(pdus.len(), 1);
        assert_eq!(pdus[0], "00099121436587F900089120511225910076041F043E0441043B044304330430002004420438043C044704300441043E0432043E0020043D04350434043E044104420443043F043D0430002E00200421043F0440043E043104430439044204350020043104430434044C0020043B04300441043A04300020043F04560437043D045604480435002E");
    }

    #[test]
    fn test_sms_deliver_encode_multipart_and_emoji_boundary() {
        // 66 ASCII chars + 1 emoji (2 UTF-16 units) + 10 more chars = 78 UTF-16 units -> 2 parts
        // Surrogate pair starts at index 66 (would split at 67), so part 1 must take 66 units and part 2 gets emoji + 10
        let text = format!("{}😀{}", "A".repeat(66), "Б".repeat(10));
        let pdus = sms_deliver_encode("+375297811640", &text, "2026-11-30 00:10:00+03").unwrap();
        assert_eq!(pdus.len(), 2);
        assert!(pdus[0].starts_with("40"));
        assert!(pdus[1].starts_with("40"));
        // Verify part 2 contains the intact surrogate pair D83DDE00
        assert!(pdus[1].contains("D83DDE00"));
        assert!(!pdus[0].contains("D83D"));
    }

    #[test]
    fn test_cbm_pdu_encode() {
        let pages = cbm_pdu_encode(4370, 12, 1, "Экстренное оповещение!");
        assert_eq!(pages.len(), 1);
        assert_eq!(pages[0].len(), 88);
        assert_eq!(pages[0][2..4], [0x11, 0x12]); // 4370 = 0x1112
        assert_eq!(pages[0][4], 0x48); // UCS-2
        assert_eq!(pages[0][5], 0x11); // page 1 of 1
    }
}
