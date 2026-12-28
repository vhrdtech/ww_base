//! The wire hash of `NumericValue` is the same with any number types enabled (STD-150): `just test` runs this with all of
//! them and with a few.

use shrink_wrap::wire_hash::{WireHash, named};
use ww_numeric::NumericValue;

const VARIANTS: &[(&str, u32)] = &[
    ("Nibble", 0),
    ("U8", 1),
    ("U16", 2),
    ("U32", 3),
    ("UNib32", 4),
    ("U64", 5),
    ("I32", 6),
    ("F32", 7),
    ("UN", 8),
    ("IN", 9),
    ("U128", 10),
    ("I8", 11),
    ("I16", 12),
    ("I64", 13),
    ("I128", 14),
    ("F64", 15),
    ("UVlq32", 16),
    ("UVlq64", 17),
    ("INib32", 18),
];

#[test]
fn the_hash_counts_every_variant_in_every_build() {
    let variants = VARIANTS
        .iter()
        .map(|(name, number)| format!(" {name}={number}"));
    let text = format!("NumericValue{}", variants.collect::<String>());
    assert_eq!(<NumericValue as WireHash>::WIRE_HASH, named(&text));
}

/// The numbers above are those on the wire.
#[test]
#[cfg(feature = "all")]
fn the_hash_has_the_numbers_of_the_variants() {
    use shrink_wrap::prelude::*;

    for (name, number) in VARIANTS {
        let mut buf = [0; 32];
        let mut wr = BufWriter::new(&mut buf);
        wr.write(&UNib32(*number)).unwrap();
        // zeros are a value of every number type, `UN` and `IN` need a length
        let mut bytes = wr.finish().unwrap().to_vec();
        bytes.resize(32, 0);
        match NumericValue::from_ww_bytes(&bytes) {
            Ok(value) => assert_eq!(format!("{value:?}").split('(').next(), Some(*name)),
            Err(error) => panic!("{name}: {error:?}"),
        }
    }
    let next = VARIANTS.len() as u32;
    let mut buf = [0; 32];
    let mut wr = BufWriter::new(&mut buf);
    wr.write(&UNib32(next)).unwrap();
    assert!(NumericValue::from_ww_bytes(&buf).is_err(), "a new variant");
}
