//! The examples of the Advanced pages on `ww_date_time` (`docs/ww_date_time.md`, `date_time_sizes.md`): the code the
//! pages include and the bytes a reader sees, in golden files (`docs/generated/ww_date_time/`).

use shrink_wrap::prelude::*;
use std::fmt::Write as _;
use ww_date_time::{DateTime, NaiveDate, NaiveTime, OtherTimezone, Timezone, Year};

fn hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| format!("{b:02X}"))
        .collect::<Vec<_>>()
        .join(" ")
}

#[test]
fn construction() {
    // --8<-- [start:construct]
    // a build timestamp can be a const: UTC is the preferred zone
    const BUILT: DateTime = match DateTime::from_ymd_hms_utc_opt(2025, 5, 30, 14, 0, 0, 0) {
        Some(dt) => dt,
        None => panic!("not a date"),
    };
    assert_eq!(BUILT.timezone, Timezone::UTC);
    // a time with no zone at all
    let naive = DateTime::from_ymd_hms_naive_opt(2025, 5, 30, 14, 0, 0, 0).unwrap();
    assert_eq!(naive.timezone, Timezone::Other(OtherTimezone::Naive));
    // an out-of-range month, day, hour, minute, second or nanosecond is None
    assert!(DateTime::from_ymd_hms_utc_opt(2025, 13, 1, 0, 0, 0, 0).is_none());
    // --8<-- [end:construct]
}

#[test]
fn book_output_debug() {
    let utc = DateTime::from_ymd_hms_utc_opt(2025, 5, 30, 14, 0, 0, 0).unwrap();
    let fine = DateTime::from_ymd_hms_naive_opt(2025, 5, 30, 14, 0, 0, 123_000_000).unwrap();
    let mut out = String::new();
    writeln!(out, "{:?}", utc.date).unwrap();
    writeln!(out, "{:?}", utc.time).unwrap();
    writeln!(out, "{utc:?}").unwrap();
    writeln!(out, "{:?}", fine.time).unwrap();
    book_outputs::check("ww_date_time/debug.txt", &out);
}

#[test]
fn book_output_sizes() {
    let mut out = String::from("| Date and time | Bytes | Count |\n| --- | --- | --- |\n");
    let mut row = |name: &str, dt: DateTime| {
        let mut buf = [0u8; 16];
        let bytes = dt.to_ww_bytes(&mut buf).unwrap();
        writeln!(out, "| {name} | `{}` | {} |", hex(bytes), bytes.len()).unwrap();
    };
    let utc = |y, ns| DateTime::from_ymd_hms_utc_opt(y, 5, 30, 14, 0, 0, ns).unwrap();
    let naive = |y, ns| DateTime::from_ymd_hms_naive_opt(y, 5, 30, 14, 0, 0, ns).unwrap();
    row("2025-05-30 14:00 UTC", utc(2025, 0));
    row("2032, UTC", utc(2032, 0));
    row("2033, UTC", utc(2033, 0));
    row("2089, UTC", utc(2089, 0));
    row("2020, UTC, before 2025", utc(2020, 0));
    row("1900, UTC, before 2025", utc(1900, 0));
    row("2025, no zone", naive(2025, 0));
    row("2025, UTC, with nanoseconds", utc(2025, 123_456_789));
    row("2025, no zone, with nanoseconds", naive(2025, 123_456_789));
    book_outputs::check("ww_date_time/sizes.md", &out);
}

#[test]
fn year_and_parts() {
    // the narrowest year costs the fewest nibbles
    let mut buf = [0u8; 8];
    assert!(
        Year::new(2025)
            .unwrap()
            .to_ww_bytes(&mut buf)
            .unwrap()
            .len()
            <= 1
    );
    assert_eq!(Year::new(-262_142).unwrap().year(), -262_142);
    assert!(Year::new(262_142).is_none());
    assert!(NaiveDate::from_ymd_opt(2025, 1, 32).is_none());
    assert!(NaiveTime::from_hms_opt(23, 59, 59, 1_999_999_999).is_some());
    assert!(NaiveTime::from_hms_opt(23, 59, 58, 1_999_999_999).is_none());
}

#[cfg(feature = "chrono")]
#[test]
fn chrono_interop() {
    // --8<-- [start:chrono]
    use ww_date_time::chrono::{self, TimeZone};
    // host code builds a DateTime from what chrono has, without touching the wire form
    let now = chrono::Utc.with_ymd_and_hms(2025, 5, 30, 14, 0, 0).unwrap();
    let dt = DateTime::from(now);
    assert_eq!(
        dt,
        DateTime::from_ymd_hms_utc_opt(2025, 5, 30, 14, 0, 0, 0).unwrap()
    );
    // the other way, a naive one
    let naive = chrono::NaiveDateTime::from(
        DateTime::from_ymd_hms_naive_opt(2025, 5, 30, 14, 0, 0, 0).unwrap(),
    );
    assert_eq!(naive.to_string(), "2025-05-30 14:00:00");
    // --8<-- [end:chrono]
}
