#![cfg_attr(not(feature = "std"), no_std)]
//! Errors every WireWeaver API can return (STD-16), with typed details (STD-138).
//!
//! [CommonError] is not part of any API's error enum: a handler returns it beside the API's own error and the
//! protocol carries it on its own (`ww_client_server::ErrorKind::Common`), so every client sees the same type
//! whatever the API. An API's error enum keeps only what is specific to it:
//!
//! ```
//! use shrink_wrap::prelude::*;
//! use ww_error::{CommonError, Detail};
//!
//! #[derive_shrink_wrap(borrowed, derive(Debug, PartialEq, Eq, Clone), ww_repr = unib32)]
//! pub enum I2cError {
//!     /// The address or a data byte was not acknowledged.
//!     Nack,
//! }
//!
//! // a helper returns `CommonError`; a handler's `?` turns it into the runtime's `Error<I2cError>`
//! fn check_power(on: bool) -> Result<(), CommonError<'static>> {
//!     if on { Ok(()) } else { Err(CommonError::NoPower { rail: Detail::text("VIO") }) }
//! }
//! let e = check_power(false).unwrap_err();
//! assert_eq!(e.to_string(), "No power on VIO");
//! assert_eq!(e.name(), "NoPower");
//! ```
//!
//! The fields that say who or why (`reason`, `by`, `rail`) are a [Detail]: a bounded text, or a value of the
//! detail type `D` that the device declares once. A text may be empty: a device that saves flash sends `""`. A
//! typed detail keeps the text out of the device's flash, and a host prints it from the type's `Display`.

#[cfg(feature = "std")]
mod owned;
mod raw;

use core::convert::Infallible;
use core::fmt;
use shrink_wrap::prelude::*;
use ww_si::{Index, units::Argument};

pub use raw::{RawCommonError, RawDetail, WriteDetail};
#[cfg(feature = "std")]
pub use raw::{RawCommonErrorOwned, RawDetailOwned};

/// Bytes a [Detail::Text] holds at most.
pub const DETAIL_TEXT_BYTES_MAX: usize = 64;
const _: () = assert!(
    DETAIL_TEXT_BYTES_MAX == 64,
    "DETAIL_TEXT_BYTES_MAX is the bound of Detail::Text"
);

/// Who or why, in a field of a [CommonError]: a text, or a value of the device's own detail type `D`.
///
/// `D` is an `Unsized` type (an evolvable enum or struct, the default for both), checked where a typed detail is
/// written ([CommonError::as_raw]) or read back from raw bytes. Its `Display` gives the text a host prints,
/// usually from its doc lines (the derive's `display`). [Infallible], the default, means no detail type: only
/// [Text](Detail::Text) can be built.
#[derive_shrink_wrap(
    owned(feature = "std"),
    derive(Debug, PartialEq, Eq, Clone),
    cfg_attr_borrowed(feature = "defmt", derive(defmt::Format)),
    final_structure,
    ww_repr = unib32
)]
pub enum Detail<'i, D = Infallible> {
    /// Free text, at most [DETAIL_TEXT_BYTES_MAX] bytes; may be empty.
    Text(MaxLen<&'i str, 64>),
    /// A value of the detail type the device declares (`#[ww_api_root(detail = D)]`).
    Typed(D),
}

impl<'i, D> Detail<'i, D> {
    /// A [Text](Detail::Text) detail: `text` cut at a char boundary to [DETAIL_TEXT_BYTES_MAX] bytes.
    /// `const`, for an error kept in a `const`.
    pub const fn text(text: &'i str) -> Self {
        let mut end = if text.len() < DETAIL_TEXT_BYTES_MAX {
            text.len()
        } else {
            DETAIL_TEXT_BYTES_MAX
        };
        // `split_at_checked`: the panic of a string slice links `core::fmt` and its Unicode tables, 4.5 KB
        loop {
            if let Some((text, _)) = text.split_at_checked(end) {
                return Detail::Text(MaxLen::new_unchecked(text));
            }
            end -= 1;
        }
    }

    /// The empty text, which a message leaves out.
    pub const fn none() -> Self {
        Detail::Text(MaxLen::new_unchecked(""))
    }

    /// Whether this is the empty text.
    pub fn is_empty(&self) -> bool {
        matches!(self, Detail::Text(text) if text.is_empty())
    }

    /// The text, `None` for a typed detail.
    pub fn as_text(&self) -> Option<&'i str> {
        match self {
            Detail::Text(text) => Some(text),
            Detail::Typed(_) => None,
        }
    }

    /// The typed value converted by `f`, the text kept.
    pub fn map<E>(self, f: impl FnOnce(D) -> E) -> Detail<'i, E> {
        match self {
            Detail::Text(text) => Detail::Text(text),
            Detail::Typed(d) => Detail::Typed(f(d)),
        }
    }

    /// [map](Self::map) with a conversion that can fail.
    pub fn try_map<E, Err>(
        self,
        f: impl FnOnce(D) -> Result<E, Err>,
    ) -> Result<Detail<'i, E>, Err> {
        Ok(match self {
            Detail::Text(text) => Detail::Text(text),
            Detail::Typed(d) => Detail::Typed(f(d)?),
        })
    }

    /// The same detail borrowing its typed value.
    pub fn as_ref(&self) -> Detail<'i, &D> {
        match self {
            Detail::Text(text) => Detail::Text(*text),
            Detail::Typed(d) => Detail::Typed(d),
        }
    }
}

impl<D> From<D> for Detail<'_, D> {
    fn from(d: D) -> Self {
        Detail::Typed(d)
    }
}

impl<D: fmt::Display> fmt::Display for Detail<'_, D> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Detail::Text(text) => f.write_str(text),
            Detail::Typed(d) => d.fmt(f),
        }
    }
}

/// Errors every item of every API can answer with, carried by the protocol beside the API's own error type.
///
/// `Unsupported` means the device knows the call and can't do what was asked; a call that has no implementation
/// at all is the framework's `Unimplemented` instead. `D` is the device's detail type, see [Detail].
#[derive_shrink_wrap(
    owned(feature = "std"),
    derive(Debug, PartialEq, Eq, Clone),
    cfg_attr_borrowed(feature = "defmt", derive(defmt::Format)),
    ww_repr = unib32
)]
pub enum CommonError<'i, D = Infallible> {
    /// Not supported by this device (a mode, a range, a feature of the call).
    Unsupported,
    /// Argument number {arg} is invalid: {reason}.
    InvalidArgument {
        /// Position of the argument, starting at 0.
        arg: Index<Argument, u8>,
        reason: Detail<'i, D>,
    },
    /// In use by {by}.
    InUse { by: Detail<'i, D> },
    /// Busy with another operation, try again later.
    Busy,
    /// Not possible in the current state: {reason}.
    WrongState { reason: Detail<'i, D> },
    /// No power on {rail}.
    NoPower { rail: Detail<'i, D> },
    /// Refused: {reason}.
    Refused { reason: Detail<'i, D> },
    /// Timed out.
    Timeout,
    /// Hardware fault {code:#x}.
    Fault { code: u32 },
}

/// Every variant's name and its first doc line, in discriminant order.
const DOCS: &[(&str, &str)] = &[
    (
        "Unsupported",
        "Not supported by this device (a mode, a range, a feature of the call)",
    ),
    (
        "InvalidArgument",
        "Argument number {arg} is invalid: {reason}",
    ),
    ("InUse", "In use by {by}"),
    ("Busy", "Busy with another operation, try again later"),
    ("WrongState", "Not possible in the current state: {reason}"),
    ("NoPower", "No power on {rail}"),
    ("Refused", "Refused: {reason}"),
    ("Timeout", "Timed out"),
    ("Fault", "Hardware fault {code:#x}"),
];

impl CommonError<'_, Infallible> {
    /// Every variant's name and its first doc line, for tools: `#[errors(CommonError(Busy, InUse))]` lists and
    /// their docs, `ww api tree`. On `CommonError<'_>` only, so `CommonError::DOCS` names it without a detail type.
    pub const DOCS: &[(&str, &str)] = DOCS;
}

impl<D> CommonError<'_, D> {
    /// The variant's name, as in [CommonError::DOCS]; `Unknown` for a variant of a newer version.
    pub fn name(&self) -> &'static str {
        name_of(self.discriminant())
    }
}

/// [CommonError::name] by discriminant: the variants are numbered in the order of [CommonError::DOCS].
fn name_of(discriminant: u32) -> &'static str {
    DOCS.get(discriminant as usize)
        .map_or("Unknown", |(name, _)| name)
}

/// The arms of a detail conversion of `CommonError` or `CommonErrorOwned`: every field but the detail is kept.
macro_rules! map_details {
    ($self:expr, $ty:ident, |$d:ident| $map:expr) => {
        match $self {
            $ty::Unsupported => $ty::Unsupported,
            $ty::InvalidArgument { arg, reason: $d } => $ty::InvalidArgument { arg, reason: $map },
            $ty::InUse { by: $d } => $ty::InUse { by: $map },
            $ty::Busy => $ty::Busy,
            $ty::WrongState { reason: $d } => $ty::WrongState { reason: $map },
            $ty::NoPower { rail: $d } => $ty::NoPower { rail: $map },
            $ty::Refused { reason: $d } => $ty::Refused { reason: $map },
            $ty::Timeout => $ty::Timeout,
            $ty::Fault { code } => $ty::Fault { code },
            $ty::Unknown(n) => $ty::Unknown(n),
        }
    };
}
#[cfg(feature = "std")]
use map_details;

impl<'i, D> CommonError<'i, D> {
    /// The same error with each typed detail converted by `f`: one detail type into another.
    pub fn map_detail<E>(self, mut f: impl FnMut(D) -> E) -> CommonError<'i, E> {
        map_details!(self, CommonError, |d| d.map(&mut f))
    }

    /// [map_detail](Self::map_detail) with a conversion that can fail.
    pub fn try_map_detail<E, Err>(
        self,
        mut f: impl FnMut(D) -> Result<E, Err>,
    ) -> Result<CommonError<'i, E>, Err> {
        Ok(map_details!(self, CommonError, |d| d.try_map(&mut f)?))
    }

    /// The variant's detail, `None` for a variant without one.
    pub fn detail(&self) -> Option<&Detail<'i, D>> {
        match self {
            CommonError::InvalidArgument { reason: d, .. }
            | CommonError::InUse { by: d }
            | CommonError::WrongState { reason: d }
            | CommonError::NoPower { rail: d }
            | CommonError::Refused { reason: d } => Some(d),
            _ => None,
        }
    }
}

impl<'i> CommonError<'i, Infallible> {
    /// This text-only error with the detail type `D`: what a library helper that names no detail type returns,
    /// for a handler of a device that declares one.
    pub fn with_detail_type<D>(self) -> CommonError<'i, D> {
        self.map_detail(|never| match never {})
    }
}

// Written by hand, not with the derive's `display` (DER-12): an empty detail is left out ("Refused", not
// "Refused: "), which a doc-line template can't say. Same convention otherwise: no trailing period.
/// `text`, followed by `sep` and `detail` when the detail isn't the empty text.
fn with_detail(
    f: &mut fmt::Formatter<'_>,
    text: &str,
    sep: &str,
    empty: bool,
    detail: &dyn fmt::Display,
) -> fmt::Result {
    f.write_str(text)?;
    if !empty {
        write!(f, "{sep}{detail}")?;
    }
    Ok(())
}

macro_rules! impl_display {
    ($ty:ty) => {
        impl<D: fmt::Display> fmt::Display for $ty {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                match self {
                    Self::Unsupported => f.write_str("Not supported by this device"),
                    Self::InvalidArgument { arg, reason } => {
                        write!(f, "Argument number {arg} is invalid")?;
                        with_detail(f, "", ": ", reason.is_empty(), reason)
                    }
                    Self::InUse { by } => with_detail(f, "In use", " by ", by.is_empty(), by),
                    Self::Busy => f.write_str("Busy with another operation, try again later"),
                    Self::WrongState { reason } => with_detail(
                        f,
                        "Not possible in the current state",
                        ": ",
                        reason.is_empty(),
                        reason,
                    ),
                    Self::NoPower { rail } => {
                        with_detail(f, "No power", " on ", rail.is_empty(), rail)
                    }
                    Self::Refused { reason } => {
                        with_detail(f, "Refused", ": ", reason.is_empty(), reason)
                    }
                    Self::Timeout => f.write_str("Timed out"),
                    Self::Fault { code } => write!(f, "Hardware fault {code:#x}"),
                    Self::Unknown(n) => write!(f, "Common error {n} from a newer version"),
                }
            }
        }

        impl<D: fmt::Display + fmt::Debug> core::error::Error for $ty {}
    };
}
#[cfg(feature = "std")]
use impl_display;

impl_display!(CommonError<'_, D>);
