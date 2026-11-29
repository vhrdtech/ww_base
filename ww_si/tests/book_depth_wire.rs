//! The examples of the Advanced pages on points, indices, magnitudes and rounding (`docs/points_and_origins.md`,
//! `indices.md`, `magnitude.md` and `rounding.md`): the code the pages include and the bytes a reader sees, in golden
//! files (`docs/generated/ww_si/`).
#![cfg(feature = "std")]

use shrink_wrap::prelude::*;
use std::fmt::Write as _;
use ww_si::exact_units::{Magnitude, Overflow, Repr, Requantizer, Rounding, StorageKind};
use ww_si::units::{Frame, Sample};
use ww_si::{Index, IndexFrom1, Offset, Seq};

fn hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<Vec<_>>()
        .join(" ")
}

fn bytes_of<T: SerializeShrinkWrap>(value: &T) -> Vec<u8> {
    let mut buf = [0u8; 128];
    let mut writer = BufWriter::new(&mut buf);
    value.ser_shrink_wrap(&mut writer).unwrap();
    writer.finish_and_take().unwrap().to_vec()
}

fn table_row(out: &mut String, value: &str, bytes: &[u8]) {
    writeln!(out, "| {value} | `{}` | {} |", hex(bytes), bytes.len()).unwrap();
}

#[test]
fn book_output_offsets() {
    let mut out = String::from("| Offset | Bytes | Count |\n| --- | --- | --- |\n");
    table_row(&mut out, "zero", &bytes_of(&Offset::ZERO));
    table_row(&mut out, "273.15", &bytes_of(&Offset::decimal(27315, -2)));
    table_row(&mut out, "−40", &bytes_of(&Offset::int(-40)));
    table_row(&mut out, "45967/180", &bytes_of(&Offset::ratio(45967, 180)));
    book_outputs::check("ww_si/offsets.md", &out);
}

#[test]
fn indices_on_the_wire() {
    // --8<-- [start:indices]
    let mut buf = [0u8; 8];
    // an index and a bare u8: the index is exactly its number
    #[derive_shrink_wrap(borrowed, derive(Debug), final_structure)]
    struct Cursor {
        sample: Index<Sample, u32>,
        flags: u8,
    }
    let cursor = Cursor {
        sample: Index::new(1000),
        flags: 7,
    };
    assert_eq!(
        cursor.to_ww_bytes(&mut buf).unwrap(),
        [0xe8, 0x03, 0x00, 0x00, 0x07]
    );
    // two nibble sequence numbers share a byte: 15, then the one after it
    #[derive_shrink_wrap(borrowed, final_structure)]
    struct Pair {
        last: Seq<Frame, Nibble>,
        next: Seq<Frame, Nibble>,
    }
    let last = Seq::<Frame, Nibble>::new(Nibble::new(15).unwrap());
    let pair = Pair {
        last,
        next: last.next(),
    };
    assert_eq!(pair.to_ww_bytes(&mut buf).unwrap(), [0xf0]);
    // a position counted from 1 refuses 0 on decode
    assert!(IndexFrom1::<Sample, u8>::from_ww_bytes(&[0]).is_err());
    // --8<-- [end:indices]
}

#[test]
fn book_output_magnitudes() {
    let mut out = String::from("| Magnitude | Bytes | Count |\n| --- | --- | --- |\n");
    use ww_si::Prefix;
    use ww_si::Unit;
    use ww_si::units::Degree;
    table_row(&mut out, "one", &bytes_of(&Magnitude::ONE));
    for (name, prefix) in [("milli", Prefix::Milli), ("kibi", Prefix::Kibi)] {
        table_row(&mut out, name, &bytes_of(&prefix.magnitude().unwrap()));
    }
    table_row(
        &mut out,
        "a degree (π/180)",
        &bytes_of(&Degree::EXPR.magnitude().unwrap()),
    );
    table_row(
        &mut out,
        "1/65535",
        &bytes_of(&Magnitude::new(1, 65535, 0, 0, 0)),
    );
    book_outputs::check("ww_si/magnitudes.md", &out);
}

#[test]
fn requantize() {
    // --8<-- [start:requantize]
    // mV to dV in an i8: the factor is 10⁻²
    let to_decivolts = Requantizer::new(
        &Magnitude::pow10(-2),
        StorageKind::Int {
            bits: 8,
            signed: true,
        },
        Rounding::NearestEven,
        Overflow::Checked,
    );
    assert_eq!(to_decivolts.apply(Repr::Int(1250)), Some(Repr::Int(12)));
    // 200 dV doesn't fit an i8: Checked gives None
    assert_eq!(to_decivolts.apply(Repr::Int(20_000)), None);
    // --8<-- [end:requantize]
}
