//! The examples of the Basic page on common errors (`docs/ww_error.md`): the code the page includes, in marked
//! sections, and the output a reader sees, in golden files (`docs/generated/ww_error/`).

use core::convert::Infallible;
use shrink_wrap::prelude::*;
use std::fmt::Write as _;
use ww_error::{CommonError, Detail};
use ww_si::Index;

#[test]
fn book_output_messages() {
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => { writeln!(out, $($t)*).unwrap() };
    }
    // --8<-- [start:messages]
    let errors: [CommonError; 9] = [
        CommonError::Unsupported,
        CommonError::InvalidArgument {
            arg: Index::new(1),
            reason: Detail::text("out of range"),
        },
        CommonError::InUse {
            by: Detail::text("USART2"),
        },
        CommonError::Busy,
        CommonError::WrongState {
            reason: Detail::text("the output is on"),
        },
        CommonError::NoPower {
            rail: Detail::text("VIO"),
        },
        CommonError::Refused {
            reason: Detail::text("locked"),
        },
        CommonError::Timeout,
        CommonError::Fault { code: 0x2a },
    ];
    for error in &errors {
        println!("{:<16}{error}", error.name());
    }
    // --8<-- [end:messages]
    book_outputs::check("ww_error/messages.txt", &out);
}

#[test]
fn book_output_empty_strings() {
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => { writeln!(out, $($t)*).unwrap() };
    }
    // --8<-- [start:empty]
    // a device that saves flash sends an empty string, and the message leaves that part out
    let refused: CommonError = CommonError::Refused {
        reason: Detail::text(""),
    };
    println!("{refused}");
    // --8<-- [end:empty]
    book_outputs::check("ww_error/empty.txt", &out);
}

#[test]
fn common_errors_on_the_wire() {
    // --8<-- [start:wire]
    let mut buf = [0u8; 32];
    let in_use: CommonError = CommonError::InUse {
        by: Detail::text("USART2"),
    };
    // the variant's number (2), the string, then the string's length at the back
    assert_eq!(in_use.to_ww_bytes(&mut buf).unwrap(), b"\x20USART2\x06");
    assert_eq!(
        CommonError::<Infallible>::Busy
            .to_ww_bytes(&mut buf)
            .unwrap(),
        [0x30]
    );
    // --8<-- [end:wire]
}

#[test]
fn a_variant_of_a_newer_version_is_unknown() {
    // --8<-- [start:unknown]
    // a host built with this ww_error reads a variant a later ww_error added as `Unknown(n)`, not as a decode error
    let from_the_future: CommonError = CommonError::from_ww_bytes(&[0xc1]).unwrap();
    assert_eq!(from_the_future, CommonError::Unknown(12));
    assert_eq!(
        from_the_future.to_string(),
        "Common error 12 from a newer version"
    );
    // --8<-- [end:unknown]
}

// --8<-- [start:typed_type]
/// Who holds a pin: this device's detail type.
#[derive_shrink_wrap(borrowed, display, derive(Debug, PartialEq, Eq, Clone), ww_repr = unib32)]
pub enum Holder {
    /// the USB port
    Usb,
    /// LED {index}
    Led { index: u8 },
}
// --8<-- [end:typed_type]

#[test]
fn book_output_typed_details() {
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => { writeln!(out, $($t)*).unwrap() };
    }
    // --8<-- [start:typed]
    let mut buf = [0u8; 32];
    let in_use: CommonError<'_, Holder> = CommonError::InUse {
        by: Detail::Typed(Holder::Led { index: 3 }),
    };
    println!("{in_use}");
    // the variant's number (2), the detail's tag (1: typed), the value's bytes, their length at the back
    println!("{:02x?}", in_use.to_ww_bytes(&mut buf).unwrap());
    // --8<-- [end:typed]
    book_outputs::check("ww_error/typed.txt", &out);
}
