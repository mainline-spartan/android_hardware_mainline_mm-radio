/*
 * mm-radio HAL (https://github.com/GloDroid/mm-radio)
 *
 * SPDX-License-Identifier: GPL-3.0-only
 * Copyright (C) 2023 The GloDroid Project
 */

use crate::utils::error::Error;

pub(crate) struct Timestamp {
    year: u16,
    month: u8,
    day: u8,
    hour: u8,
    minute: u8,
    second: u8,
    tz: i8,
}

impl Timestamp {
    pub(crate) fn from_mm_format(timestamp: &str) -> Result<Timestamp, Error> {
        // ModemManager returns ISO 8601. TS 23.040 encodes a signed
        // count of quarter hours, including non-integral offsets like IST.
        let bad = || Error::new("Invalid SMS timestamp");
        let b = timestamp.as_bytes();
        if !timestamp.is_ascii() || b.len() < 20 || b[4] != b'-' || b[7] != b'-'
            || !matches!(b[10], b'T' | b' ') || b[13] != b':' || b[16] != b':'
        {
            return Err(bad());
        }
        fn number(s: &str) -> Result<u8, Error> {
            if !s.as_bytes().iter().all(u8::is_ascii_digit) {
                return Err(Error::new("Invalid timestamp number"));
            }
            Ok(s.parse::<u8>()?)
        }
        let year = u16::from(number(&timestamp[..2])?) * 100
            + u16::from(number(&timestamp[2..4])?);
        let month = number(&timestamp[5..7])?;
        let day = number(&timestamp[8..10])?;
        let hour = number(&timestamp[11..13])?;
        let minute = number(&timestamp[14..16])?;
        let second = number(&timestamp[17..19])?;
        let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
        let days = match month {
            2 => if leap { 29 } else { 28 },
            4 | 6 | 9 | 11 => 30,
            1..=12 => 31,
            _ => return Err(bad()),
        };
        if day == 0 || day > days || hour > 23 || minute > 59 || second > 59 {
            return Err(bad());
        }
        let mut zone = &timestamp[19..];
        if let Some(fraction) = zone.strip_prefix('.') {
            zone = fraction.trim_start_matches(|c: char| c.is_ascii_digit());
            if zone.len() == fraction.len() { return Err(bad()); }
        }
        let tz = if zone == "Z" {
            0
        } else {
            let sign = match zone.as_bytes().first() {
                Some(b'+') => 1,
                Some(b'-') => -1,
                _ => return Err(bad()),
            };
            let mins = match zone.len() {
                3 => 0,
                5 => number(&zone[3..])?,
                6 if zone.as_bytes()[3] == b':' => number(&zone[4..])?,
                _ => return Err(bad()),
            };
            let hrs = number(&zone[1..3])?;
            if hrs > 14 || mins >= 60 || mins % 15 != 0 || (hrs == 14 && mins > 0) {
                return Err(bad());
            }
            sign * (hrs * 4 + mins / 15) as i8
        };
        Ok(Timestamp { year, month, day, hour, minute, second, tz })
    }

    pub(crate) fn to_pdu(&self) -> String {
        let mut pdu = String::with_capacity(14);
        for field in [ (self.year % 100) as u8, self.month, self.day,
                       self.hour, self.minute, self.second, self.tz.unsigned_abs() ] {
            pdu.push_str(&format!("{}{}", field % 10, field / 10));
        }
        if self.tz < 0 {
            pdu.pop();
            pdu.push_str(&format!("{:X}", (self.tz.unsigned_abs() / 10) | 8));
        }
        pdu
    }
}

#[test]
fn test_timestamps() {
    for (suffix, encoded) in [("Z", "00"), ("+02", "80"), ("+05:30", "22"),
            ("-05:30", "2A"), ("-0330", "49"), (".123+05:45", "32")] {
        let stamp = Timestamp::from_mm_format(&format!("2023-01-17T00:33:51{suffix}")).unwrap();
        assert_eq!(stamp.to_pdu(), format!("321071003315{encoded}"));
    }
    for invalid in ["", "é", "2026-02-29T00:00:00Z", "2026-02-27T00:00:00+05:31"] {
        assert!(Timestamp::from_mm_format(invalid).is_err());
    }
}
