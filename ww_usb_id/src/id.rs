use core::fmt;
use core::str::FromStr;

use shrink_wrap::prelude::*;

use crate::Error;

/// The vendor and product id of a USB device descriptor, written and parsed as `c0de:cafe` (lsusb's form).
///
/// The two fields are the raw `idVendor` and `idProduct` of the descriptor, so every value is valid.
#[derive_shrink_wrap(
    borrowed,
    owned(feature = "std"),
    cfg_attr(feature = "defmt", derive(defmt::Format)),
    derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord),
    sized
)]
pub struct UsbId {
    /// `idVendor`, the vendor id the USB-IF assigned.
    pub vid: u16,
    /// `idProduct`, the vendor's product id.
    pub pid: u16,
}

impl UsbId {
    /// The id of a device with vendor id `vid` and product id `pid`.
    pub const fn new(vid: u16, pid: u16) -> Self {
        UsbId { vid, pid }
    }
}

impl fmt::Display for UsbId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04x}:{:04x}", self.vid, self.pid)
    }
}

/// Parses `VID:PID`: each id 1 to 4 hex digits in either case, with an optional `0x`; whitespace around is ignored.
impl FromStr for UsbId {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Error> {
        let (vid, pid) = s.trim().split_once(':').ok_or(Error::Id)?;
        Ok(UsbId::new(hex_id(vid)?, hex_id(pid)?))
    }
}

/// One id of 1 to 4 hex digits, with an optional `0x` or `0X` in front.
pub(crate) fn hex_id(s: &str) -> Result<u16, Error> {
    let digits = s
        .strip_prefix("0x")
        .or_else(|| s.strip_prefix("0X"))
        .unwrap_or(s);
    if digits.is_empty() || digits.len() > 4 || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(Error::Id);
    }
    Ok(u16::from_str_radix(digits, 16).expect("1 to 4 hex digits fit a u16"))
}
