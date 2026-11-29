//! The examples of the Advanced pages on `ww_version` (`docs/ww_version.md`, `version_on_the_wire.md`): the code the
//! pages include and the bytes a reader sees, in golden files (`docs/generated/ww_version/`).
#![cfg(feature = "std")]

use shrink_wrap::prelude::*;
use std::fmt::Write as _;
use std::str::FromStr;
use ww_version::{CompactVersion, FullVersion, GlobalTypeId, Version, VersionTriplet, WireVersion};

fn hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| format!("{b:02X}"))
        .collect::<Vec<_>>()
        .join(" ")
}

#[test]
fn compatibility() {
    // --8<-- [start:compatible]
    // from 1.0 on the major version is the breaking position
    assert!(Version::new(1, 2, 0).is_protocol_compatible(&Version::new(1, 9, 3)));
    assert!(!Version::new(1, 2, 0).is_protocol_compatible(&Version::new(2, 0, 0)));
    // before 1.0 the minor version is
    assert!(Version::new(0, 2, 0).is_protocol_compatible(&Version::new(0, 2, 7)));
    assert!(!Version::new(0, 2, 0).is_protocol_compatible(&Version::new(0, 3, 0)));
    // a pre-release is not compared: the rule asks whether two can talk, not whether they are one build
    let beta = Version::full(0, 2, 0, Some("beta.1"), None);
    assert!(beta.is_protocol_compatible(&Version::new(0, 2, 0)));
    // a crate version carries its crate's name, and the compact form its id
    let a = FullVersion::new("thermo_api", Version::new(0, 2, 0));
    assert!(!a.is_protocol_compatible(&FullVersion::new("fan_api", Version::new(0, 2, 0))));
    let id = GlobalTypeId::new(3);
    assert!(
        CompactVersion::new(id, 0, 2, 0).is_protocol_compatible(&CompactVersion::new(id, 0, 2, 1))
    );
    // --8<-- [end:compatible]
}

#[test]
fn wire_version() {
    // --8<-- [start:wire]
    // an API's wire version: line 2, revision 3
    let wire = WireVersion::new(2, 3);
    assert_eq!(wire.to_string(), "w2.3");
    assert!(wire.same_line(&WireVersion::new(2, 0)));
    assert_eq!(wire.next_revision(), WireVersion::new(2, 4));
    assert_eq!(wire.next_line(), WireVersion::new(3, 0));
    assert!(WireVersion::new(0, 5).is_design_line());
    // only the form w2.3 is read: a crate version pasted by mistake is refused, with a reason
    assert_eq!(WireVersion::from_str("w2.3"), Ok(wire));
    assert!(WireVersion::from_str("0.2.0").is_err());
    // --8<-- [end:wire]
}

#[test]
fn book_output_wire_version_errors() {
    let mut out = String::new();
    for text in ["2.3", "w2.3.0", "0.2.0", "W2.3", ""] {
        let reason = WireVersion::from_str(text).unwrap_err();
        writeln!(out, "{text:?}: {reason}").unwrap();
    }
    book_outputs::check("ww_version/wire_version_errors.txt", &out);
}

#[test]
fn book_output_bytes() {
    let mut out = String::from("| Value | Bytes | Count |\n| --- | --- | --- |\n");
    let mut row = |name: &str, bytes: &[u8]| {
        writeln!(out, "| {name} | `{}` | {} |", hex(bytes), bytes.len()).unwrap();
    };
    let mut buf = [0u8; 64];
    row(
        "`Version` 0.1.2",
        Version::new(0, 1, 2).to_ww_bytes(&mut buf).unwrap(),
    );
    row(
        "`Version` 8.0.0, past one nibble",
        Version::new(8, 0, 0).to_ww_bytes(&mut buf).unwrap(),
    );
    row(
        "`Version` 1.0.0-beta.1+zstd.1.5.0",
        Version::full(1, 0, 0, Some("beta.1"), Some("zstd.1.5.0"))
            .to_ww_bytes(&mut buf)
            .unwrap(),
    );
    row(
        "`VersionTriplet` 0.1.2",
        VersionTriplet::new(0, 1, 2).to_ww_bytes(&mut buf).unwrap(),
    );
    row(
        "`FullVersion` `thermo_api` 0.2.0",
        FullVersion::new("thermo_api", Version::new(0, 2, 0))
            .to_ww_bytes(&mut buf)
            .unwrap(),
    );
    row(
        "`CompactVersion` of id 3, 0.2.0",
        CompactVersion::new(GlobalTypeId::new(3), 0, 2, 0)
            .to_ww_bytes(&mut buf)
            .unwrap(),
    );
    row(
        "`WireVersion` w2.3",
        WireVersion::new(2, 3).to_ww_bytes(&mut buf).unwrap(),
    );
    book_outputs::check("ww_version/bytes.md", &out);
}
