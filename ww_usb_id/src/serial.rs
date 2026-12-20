use core::fmt;
use core::hash::{Hash, Hasher};
use core::str::FromStr;

use shrink_wrap::prelude::*;

use crate::Error;

/// The serial number of a USB device, its `iSerialNumber` string descriptor, 1 to [LEN_MAX](Self::LEN_MAX) bytes.
///
/// On the wire it is exactly a string. Two serials are equal when their bytes are; [UsbMatch](crate::UsbMatch)
/// compares them ignoring ASCII case.
#[derive_shrink_wrap(
    borrowed,
    owned(feature = "std"),
    cfg_attr(feature = "defmt", derive(defmt::Format)),
    derive(Clone, Copy, Debug, PartialEq, Eq),
    transparent,
    validate = UsbSerial::check
)]
pub struct UsbSerial(
    /// The descriptor's text, 1 to 378 bytes.
    ArrayString<378>,
);

impl UsbSerial {
    /// The longest serial in bytes: a string descriptor holds at most 126 UTF-16 units, each at most 3 bytes in
    /// UTF-8.
    // spirit-level: allow(exact-units-quantity) the bound of ArrayString, compared with str::len
    pub const LEN_MAX: usize = 378;

    /// The serial `s`.
    ///
    /// # Errors
    ///
    /// [Error::Serial] when `s` is empty or longer than [LEN_MAX](Self::LEN_MAX) bytes.
    pub fn new(s: &str) -> Result<Self, Error> {
        if s.is_empty() || s.len() > Self::LEN_MAX {
            return Err(Error::Serial);
        }
        Ok(UsbSerial(
            ArrayString::try_from(s).expect("the length was checked against LEN_MAX"),
        ))
    }

    /// The serial as text.
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }

    fn check(&self) -> Result<(), ShrinkWrapError> {
        if self.0.is_empty() {
            return Err(ShrinkWrapError::SubtypeOutOfRange);
        }
        Ok(())
    }
}

const _: () = assert!(UsbSerial::LEN_MAX == 126 * 3, "LEN_MAX is the type's bound");

impl Hash for UsbSerial {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.as_str().hash(state);
    }
}

impl PartialOrd for UsbSerial {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for UsbSerial {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        self.as_str().cmp(other.as_str())
    }
}

impl fmt::Display for UsbSerial {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Takes the text as it is, whitespace included.
impl FromStr for UsbSerial {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Error> {
        UsbSerial::new(s)
    }
}

impl TryFrom<&str> for UsbSerial {
    type Error = Error;

    fn try_from(s: &str) -> Result<Self, Error> {
        UsbSerial::new(s)
    }
}
