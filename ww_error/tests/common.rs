//! `CommonError`: the bytes on the wire, its messages, names, the owned form and typed details.

use core::convert::Infallible;
use shrink_wrap::prelude::*;
use ww_error::{
    CommonError, CommonErrorOwned, Detail, DetailOwned, RawCommonError, RawCommonErrorOwned,
    RawDetail,
};
use ww_si::Index;

/// A device's detail type: who holds a pin.
#[derive_shrink_wrap(
    borrowed,
    owned,
    display,
    derive(Debug, PartialEq, Eq, Clone),
    ww_repr = unib32
)]
pub enum Holder {
    /// the USB port
    Usb,
    /// LED {index}
    Led { index: u8 },
}

fn bytes<T: SerializeShrinkWrap>(value: &T) -> Vec<u8> {
    let mut buf = [0u8; 128];
    value.to_ww_bytes(&mut buf).unwrap().to_vec()
}

#[test]
fn wire() {
    let e: CommonError = CommonError::InUse {
        by: Detail::text("USART2"),
    };
    let bytes = bytes(&e);
    // discriminant of InUse (2), Text (0), the string, its size at the back
    assert_eq!(bytes, b"\x20USART2\x06");
    assert_eq!(CommonError::from_ww_bytes(&bytes).unwrap(), e);
    let owned = CommonErrorOwned::<Infallible>::from_ww_bytes_owned(&bytes).unwrap();
    assert_eq!(
        owned,
        CommonErrorOwned::InUse {
            by: DetailOwned::text("USART2")
        }
    );
}

#[test]
fn display() {
    let s = |e: CommonError<'_>| e.to_string();
    assert_eq!(s(CommonError::Unsupported), "Not supported by this device");
    assert_eq!(
        s(CommonError::InvalidArgument {
            arg: Index::new(1),
            reason: Detail::text("out of range")
        }),
        "Argument number 1 is invalid: out of range"
    );
    assert_eq!(
        s(CommonError::InvalidArgument {
            arg: Index::new(0),
            reason: Detail::none()
        }),
        "Argument number 0 is invalid"
    );
    assert_eq!(
        s(CommonError::InUse {
            by: Detail::text("USART2")
        }),
        "In use by USART2"
    );
    assert_eq!(
        s(CommonError::NoPower {
            rail: Detail::none()
        }),
        "No power"
    );
    assert_eq!(s(CommonError::Fault { code: 0x2a }), "Hardware fault 0x2a");
    assert_eq!(
        s(CommonError::Unknown(12)),
        "Common error 12 from a newer version"
    );
    assert_eq!(
        CommonErrorOwned::<Infallible>::Refused {
            reason: DetailOwned::text("locked")
        }
        .to_string(),
        "Refused: locked"
    );
}

#[test]
fn make_owned() {
    let e: CommonError = CommonError::InUse {
        by: Detail::text("USART2"),
    };
    assert_eq!(
        e.make_owned(),
        CommonErrorOwned::InUse {
            by: DetailOwned::text("USART2")
        }
    );
    let fault: CommonError = CommonError::Fault { code: 3 };
    assert_eq!(fault.make_owned(), CommonErrorOwned::Fault { code: 3 });
}

/// Every variant is in `DOCS`, in discriminant order, and `name()` finds it there.
#[test]
fn names_and_docs() {
    let all: [CommonError; 9] = [
        CommonError::Unsupported,
        CommonError::InvalidArgument {
            arg: Index::new(0),
            reason: Detail::none(),
        },
        CommonError::InUse { by: Detail::none() },
        CommonError::Busy,
        CommonError::WrongState {
            reason: Detail::none(),
        },
        CommonError::NoPower {
            rail: Detail::none(),
        },
        CommonError::Refused {
            reason: Detail::none(),
        },
        CommonError::Timeout,
        CommonError::Fault { code: 0 },
    ];
    assert_eq!(all.len(), CommonError::DOCS.len());
    for e in &all {
        let (name, doc) = CommonError::DOCS[e.discriminant() as usize];
        assert_eq!(e.name(), name);
        assert_eq!(e.make_owned().name(), name);
        assert!(!doc.is_empty(), "{name} has no doc line");
        // the names are the variants' Rust names
        assert!(format!("{e:?}").starts_with(name), "{e:?} vs {name}");
    }
    assert_eq!(CommonError::<Infallible>::Unknown(12).name(), "Unknown");
    assert_eq!(
        CommonError::DOCS[3],
        ("Busy", "Busy with another operation, try again later")
    );
}

/// A text longer than the bound is cut at a char boundary.
#[test]
fn text_is_cut_to_its_bound() {
    let long = "é".repeat(40); // 80 bytes
    let Detail::<Holder>::Text(text) = Detail::text(&long) else {
        panic!("Detail::text builds a Text")
    };
    assert_eq!(text.len(), 64);
    assert_eq!(*text, &long[..64]);
    let odd = format!("a{long}"); // byte 64 is inside a char
    let Detail::<Holder>::Text(text) = Detail::text(&odd) else {
        panic!("Detail::text builds a Text")
    };
    assert_eq!(text.len(), 63);
}

#[test]
fn typed_detail_on_the_wire() {
    let usb: CommonError<'_, Holder> = CommonError::InUse {
        by: Detail::Typed(Holder::Usb),
    };
    assert_eq!(bytes(&usb), [0x21, 0x00, 0x01]);
    let led: CommonError<'_, Holder> = CommonError::Refused {
        reason: Detail::Typed(Holder::Led { index: 9 }),
    };
    assert_eq!(bytes(&led), [0x61, 0x10, 0x09, 0x02]);
    assert_eq!(CommonError::from_ww_bytes(&bytes(&led)).unwrap(), led);
    assert_eq!(led.to_string(), "Refused: LED 9");
    assert_eq!(usb.to_string(), "In use by the USB port");
}

/// The protocol's raw form has the bytes of the typed one, written through `as_raw` and read back as bytes.
#[test]
fn raw_detail_is_the_same_bytes() {
    let typed: CommonError<'_, Holder> = CommonError::InUse {
        by: Detail::Typed(Holder::Led { index: 3 }),
    };
    let sent = bytes(&typed.as_raw());
    assert_eq!(sent, bytes(&typed));

    let raw = RawCommonError::from_ww_bytes(&sent).unwrap();
    let CommonError::InUse {
        by: Detail::Typed(RawDetail::Bytes(value)),
    } = raw
    else {
        panic!("expected a typed InUse, got {raw:?}")
    };
    assert_eq!(value.decode::<Holder>().unwrap(), Holder::Led { index: 3 });
    // a relay writes the bytes on unchanged
    assert_eq!(bytes(&raw), sent);
    assert_eq!(raw.to_string(), "In use by typed detail [10, 03]");

    let owned = RawCommonErrorOwned::from_ww_bytes_owned(&sent).unwrap();
    assert_eq!(owned.typed::<Holder>().unwrap(), typed.make_owned());
    assert_eq!(
        raw.try_make_owned_with(RawDetail::make_owned).unwrap(),
        owned
    );
    assert_eq!(
        typed
            .as_raw()
            .try_make_owned_with(RawDetail::make_owned)
            .unwrap(),
        owned
    );
}

/// A value waiting to be written prints no detail of its own: `WriteDetail` has no `Debug` to call.
#[test]
fn raw_value_prints_without_the_detail_type() {
    let typed: CommonError<'_, Holder> = CommonError::InUse {
        by: Detail::Typed(Holder::Usb),
    };
    let raw = typed.as_raw();
    assert_eq!(raw.to_string(), "In use by typed detail");
    assert!(format!("{raw:?}").contains("typed detail"));
}

/// A text detail is the same through the raw form.
#[test]
fn raw_text_detail() {
    let text: CommonError = CommonError::WrongState {
        reason: Detail::text("on"),
    };
    let sent = bytes(&text.as_raw());
    assert_eq!(sent, bytes(&text));
    let owned = RawCommonErrorOwned::from_ww_bytes_owned(&sent).unwrap();
    assert_eq!(owned.typed::<Infallible>().unwrap(), text.make_owned());
    assert_eq!(owned.to_string(), "Not possible in the current state: on");
}

/// A device without a detail type can't read a typed one: `Infallible` refuses it.
#[test]
fn no_detail_type_refuses_a_typed_detail() {
    let typed: CommonError<'_, Holder> = CommonError::InUse {
        by: Detail::Typed(Holder::Usb),
    };
    assert_eq!(
        CommonError::<Infallible>::from_ww_bytes(&bytes(&typed)),
        Err(ShrinkWrapError::EnumFutureVersionOrMalformedData)
    );
    let owned = RawCommonErrorOwned::from_ww_bytes_owned(&bytes(&typed)).unwrap();
    assert!(owned.typed::<Infallible>().is_err());
}

#[test]
fn map_detail() {
    let helper: CommonError = CommonError::Busy;
    let device: CommonError<'_, Holder> = helper.with_detail_type();
    assert_eq!(device, CommonError::Busy);
    let typed: CommonError<'_, Holder> = CommonError::NoPower {
        rail: Detail::Typed(Holder::Usb),
    };
    let mapped = typed.map_detail(|_| Holder::Led { index: 1 });
    assert_eq!(mapped.to_string(), "No power on LED 1");
    assert_eq!(
        mapped.detail(),
        Some(&Detail::Typed(Holder::Led { index: 1 }))
    );
}

/// What a host keeps goes back to the protocol's form: a typed owned error as bytes, then borrowed to write on.
#[test]
fn owned_to_raw() {
    let typed: CommonErrorOwned<Holder> = CommonErrorOwned::InUse {
        by: DetailOwned::Typed(Holder::Led { index: 4 }),
    };
    let raw = typed.to_raw().unwrap();
    assert_eq!(raw.typed::<Holder>().unwrap(), typed);
    let device: CommonError<'_, Holder> = CommonError::InUse {
        by: Detail::Typed(Holder::Led { index: 4 }),
    };
    assert_eq!(bytes(&raw.as_raw()), bytes(&device));
    let text = CommonErrorOwned::<Infallible>::Refused {
        reason: DetailOwned::text("locked"),
    };
    assert_eq!(
        text.as_borrowed_with(|never| match *never {}),
        CommonError::Refused {
            reason: Detail::text("locked")
        }
    );
}
