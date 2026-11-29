//! The examples of the Advanced pages on `ww_numeric` (`docs/ww_numeric.md`, `numeric_integers.md`): the code the
//! pages include and the bytes a reader sees, in golden files (`docs/generated/ww_numeric/`).
#![cfg(feature = "all")]

use shrink_wrap::prelude::*;
use std::fmt::Write as _;
use ww_numeric::{INib32, Integer, NumericBaseType, NumericValue, UVlq32, UVlq64};

fn hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| format!("{b:02X}"))
        .collect::<Vec<_>>()
        .join(" ")
}

fn row(out: &mut String, name: &str, value: NumericValue) {
    let mut buf = [0u8; 16];
    let bytes = value.to_ww_bytes(&mut buf).unwrap();
    writeln!(out, "| {name} | `{}` | {} |", hex(bytes), bytes.len()).unwrap();
}

#[test]
fn book_output_variable_length() {
    let mut out = String::from("| Number | Bytes | Count |\n| --- | --- | --- |\n");
    row(&mut out, "`UNib32` 5", NumericValue::UNib32(UNib32(5)));
    row(&mut out, "`UNib32` 300", NumericValue::UNib32(UNib32(300)));
    row(&mut out, "`INib32` −3", NumericValue::INib32(INib32(-3)));
    row(&mut out, "`UVlq32` 5", NumericValue::UVlq32(UVlq32(5)));
    row(&mut out, "`UVlq32` 300", NumericValue::UVlq32(UVlq32(300)));
    row(&mut out, "`UVlq64` 5", NumericValue::UVlq64(UVlq64(5)));
    row(
        &mut out,
        "`UVlq64` `u64::MAX`",
        NumericValue::UVlq64(UVlq64(u64::MAX)),
    );
    row(
        &mut out,
        "`U16` 300, for comparison",
        NumericValue::U16(300),
    );
    book_outputs::check("ww_numeric/variable_length.md", &out);
}

#[test]
fn exact_integers() {
    // --8<-- [start:integer]
    // a u32 and an i32 compared and added exactly, with no wider type in between
    let a = NumericValue::U32(3300).to_integer().unwrap();
    let b = NumericValue::I32(-3).to_integer().unwrap();
    assert!(a > b);
    assert_eq!(a.checked_add(b), Some(Integer::from(3297u16)));
    // back into a number type: exact, or None when it doesn't fit
    assert_eq!(NumericBaseType::U8.from_integer(a), None);
    assert_eq!(
        NumericBaseType::U16.from_integer(a),
        Some(NumericValue::U16(3300))
    );
    // saturating and wrapping, for a counter that must stay in its type
    assert_eq!(
        NumericBaseType::U8.from_integer_saturating(a),
        Some(NumericValue::U8(255))
    );
    assert_eq!(
        NumericBaseType::U8.from_integer_wrapping(a),
        Some(NumericValue::U8(228))
    );
    // a counter that wraps at its width
    let counter = NumericValue::U32(u32::MAX);
    assert_eq!(
        counter.wrapping_add(Integer::from(2u8)),
        Some(NumericValue::U32(1))
    );
    // --8<-- [end:integer]
}

#[test]
fn value_size() {
    // the size of the biggest variant, `u128`, on a 64-bit host
    if cfg!(target_pointer_width = "64") {
        assert_eq!(core::mem::size_of::<NumericValue>(), 32);
    }
}
