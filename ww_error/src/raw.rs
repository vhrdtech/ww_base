//! The detail of a common error as the protocol carries it: the bytes of a value of a type the protocol doesn't
//! know ([RawDetail]), and the bridge that writes a device's typed detail in their place ([WriteDetail]).

use crate::{CommonError, Detail};
use core::fmt;
use shrink_wrap::wire_hash::{WireHash, named};
use shrink_wrap::{
    BufReader, BufWriter, DeserializeShrinkWrap, ElementSize, Error, RawUnsized,
    SerializeShrinkWrap,
};

/// [CommonError] as the protocol carries it (`ww_client_server::ErrorKind::Common`): the detail kept as bytes,
/// so the protocol, hubs and forwarding stay free of each device's detail type.
pub type RawCommonError<'i> = CommonError<'i, RawDetail<'i>>;

/// [RawCommonError] that owns its strings and bytes.
#[cfg(feature = "std")]
pub type RawCommonErrorOwned = crate::CommonErrorOwned<RawDetailOwned>;

/// A typed detail written through a pointer, so the code that writes a common error is one copy for every
/// detail type (`&dyn WriteDetail` in [RawDetail::Value]). Implemented for every `Unsized` type; `Sync`, so an
/// error holding one can be sent between threads. No `Debug` supertrait: it would link the detail type's `Debug`
/// code into a firmware that only writes the value.
pub trait WriteDetail: Sync {
    /// Writes the value as `SerializeShrinkWrap::ser_shrink_wrap` does.
    fn write_detail(&self, wr: &mut BufWriter<'_>) -> Result<(), Error>;
}

impl<D: SerializeShrinkWrap + Sync> WriteDetail for D {
    fn write_detail(&self, wr: &mut BufWriter<'_>) -> Result<(), Error> {
        const { assert_unsized(<D as SerializeShrinkWrap>::ELEMENT_SIZE) };
        self.ser_shrink_wrap(wr)
    }
}

/// A typed detail is `Unsized`: then `Typed(D)` and `Typed(RawDetail)` are the same bytes, as the bytes of the
/// value are cut out of their parent by the size the parent keeps.
/// Called in a `const` block with the type's `ELEMENT_SIZE`, so a sized `D` fails the build.
const fn assert_unsized(size: ElementSize) {
    assert!(
        matches!(size, ElementSize::Unsized),
        "a typed detail of a common error must be Unsized (an evolvable enum or struct)"
    );
}

/// The typed detail of a [RawCommonError]: the bytes of a value read from the wire, or a device's value being
/// written. Same bytes on the wire as the value itself.
#[derive(Clone, Copy)]
pub enum RawDetail<'i> {
    /// The bytes of the value, as read.
    Bytes(RawUnsized<'i>),
    /// The value, to be written.
    Value(&'i dyn WriteDetail),
}

impl<'i> RawDetail<'i> {
    /// The bytes of a value that was read, `None` for one to be written.
    pub fn bytes(&self) -> Option<RawUnsized<'i>> {
        match self {
            RawDetail::Bytes(bytes) => Some(*bytes),
            RawDetail::Value(_) => None,
        }
    }

    /// The bytes, owned; a [Value](RawDetail::Value) is written first.
    ///
    /// # Errors
    ///
    /// The value's own write failed.
    #[cfg(feature = "std")]
    pub fn make_owned(&self) -> Result<RawDetailOwned, Error> {
        let bytes = match self {
            RawDetail::Bytes(bytes) => bytes.0.to_vec(),
            RawDetail::Value(value) => {
                // what an `Unsized` value can be at most: its size is a u16 in its parent
                let mut buf = vec![0u8; usize::from(u16::MAX)];
                let mut wr = BufWriter::new(&mut buf);
                value.write_detail(&mut wr)?;
                wr.finish_and_take()?.to_vec()
            }
        };
        Ok(RawDetailOwned(shrink_wrap::RawUnsizedOwned(bytes)))
    }
}

impl fmt::Debug for RawDetail<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RawDetail::Bytes(bytes) => bytes.fmt(f),
            RawDetail::Value(_) => f.write_str("typed detail"),
        }
    }
}

/// A host without the device's detail type prints the bytes: `typed detail [20, 03]`.
impl fmt::Display for RawDetail<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RawDetail::Bytes(bytes) => write!(f, "typed detail {:02x?}", bytes.0),
            RawDetail::Value(_) => f.write_str("typed detail"),
        }
    }
}

#[cfg(feature = "defmt")]
impl defmt::Format for RawDetail<'_> {
    fn format(&self, f: defmt::Formatter) {
        match self {
            RawDetail::Bytes(bytes) => defmt::write!(f, "typed detail {=[u8]:02x}", bytes.0),
            RawDetail::Value(_) => defmt::write!(f, "typed detail"),
        }
    }
}

/// Bytes of a type known elsewhere, like `RawUnsized`.
impl<L> WireHash<L> for RawDetail<'_> {
    const WIRE_HASH: Option<u64> = named("RawDetail");
}

impl SerializeShrinkWrap for RawDetail<'_> {
    const ELEMENT_SIZE: ElementSize = ElementSize::Unsized;

    fn ser_shrink_wrap(&self, wr: &mut BufWriter) -> Result<(), Error> {
        match self {
            RawDetail::Bytes(bytes) => bytes.ser_shrink_wrap(wr),
            RawDetail::Value(value) => value.write_detail(wr),
        }
    }
}

impl<'i> DeserializeShrinkWrap<'i> for RawDetail<'i> {
    const ELEMENT_SIZE: ElementSize = ElementSize::Unsized;

    fn des_shrink_wrap<'di>(rd: &'di mut BufReader<'i>) -> Result<Self, Error> {
        RawUnsized::des_shrink_wrap(rd).map(RawDetail::Bytes)
    }
}

impl<'i, D: WriteDetail + SerializeShrinkWrap> CommonError<'i, D> {
    /// The error as the protocol carries it, its typed detail written through [WriteDetail]: what a server's
    /// dispatcher sends.
    pub fn as_raw(&self) -> RawCommonError<'_> {
        const { assert_unsized(<D as SerializeShrinkWrap>::ELEMENT_SIZE) };
        fn raw<'a, D: WriteDetail>(d: &'a Detail<'_, D>) -> Detail<'a, RawDetail<'a>> {
            match d {
                Detail::Text(text) => Detail::Text(*text),
                Detail::Typed(value) => Detail::Typed(RawDetail::Value(value)),
            }
        }
        match self {
            CommonError::Unsupported => CommonError::Unsupported,
            CommonError::InvalidArgument { arg, reason } => CommonError::InvalidArgument {
                arg: *arg,
                reason: raw(reason),
            },
            CommonError::InUse { by } => CommonError::InUse { by: raw(by) },
            CommonError::Busy => CommonError::Busy,
            CommonError::WrongState { reason } => CommonError::WrongState {
                reason: raw(reason),
            },
            CommonError::NoPower { rail } => CommonError::NoPower { rail: raw(rail) },
            CommonError::Refused { reason } => CommonError::Refused {
                reason: raw(reason),
            },
            CommonError::Timeout => CommonError::Timeout,
            CommonError::Fault { code } => CommonError::Fault { code: *code },
            CommonError::Unknown(n) => CommonError::Unknown(*n),
        }
    }
}

/// [RawDetail] that owns its bytes, the typed detail a host keeps until it knows the type.
#[cfg(feature = "std")]
#[derive(Clone, PartialEq, Eq, Hash, Default)]
pub struct RawDetailOwned(pub shrink_wrap::RawUnsizedOwned);

#[cfg(feature = "std")]
impl RawDetailOwned {
    /// Decodes the value as a `D`, the device's detail type.
    ///
    /// # Errors
    ///
    /// The bytes are not a `D` of any version this one reads.
    pub fn decode<D: shrink_wrap::DeserializeShrinkWrapOwned>(&self) -> Result<D, Error> {
        self.0.decode_owned()
    }

    /// The bytes of `value`, a typed detail of the device's detail type.
    ///
    /// # Errors
    ///
    /// `value` failed to serialize.
    pub fn encode<D: shrink_wrap::SerializeShrinkWrapOwned>(value: &D) -> Result<Self, Error> {
        const { assert_unsized(<D as shrink_wrap::SerializeShrinkWrapOwned>::ELEMENT_SIZE) };
        Ok(RawDetailOwned(shrink_wrap::RawUnsizedOwned::encode(value)?))
    }

    /// The borrowed form, for writing it on.
    pub fn as_raw(&self) -> RawDetail<'_> {
        RawDetail::Bytes(self.0.as_raw())
    }
}

#[cfg(feature = "std")]
impl fmt::Debug for RawDetailOwned {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

/// See [RawDetail]'s `Display`.
#[cfg(feature = "std")]
impl fmt::Display for RawDetailOwned {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        RawDetail::Bytes(self.0.as_raw()).fmt(f)
    }
}

#[cfg(feature = "std")]
impl shrink_wrap::SerializeShrinkWrapOwned for RawDetailOwned {
    const ELEMENT_SIZE: ElementSize = ElementSize::Unsized;

    fn ser_shrink_wrap_owned(&self, wr: &mut shrink_wrap::BufWriterOwned) -> Result<(), Error> {
        self.0.ser_shrink_wrap_owned(wr)
    }
}

#[cfg(feature = "std")]
impl shrink_wrap::DeserializeShrinkWrapOwned for RawDetailOwned {
    const ELEMENT_SIZE: ElementSize = ElementSize::Unsized;

    fn des_shrink_wrap_owned(rd: &mut BufReader<'_>) -> Result<Self, Error> {
        shrink_wrap::RawUnsizedOwned::des_shrink_wrap_owned(rd).map(RawDetailOwned)
    }
}
