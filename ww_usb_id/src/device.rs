use core::fmt;
use core::str::FromStr;

use shrink_wrap::prelude::*;

use crate::id::hex_id;
use crate::{Error, UsbId, UsbPath, UsbSerial};

/// A USB device as the host sees it: its id, its serial number if it reports one, and where it is plugged in.
///
/// Its [identity](Self::identity) is the serial when present, else the path: two devices with the same id and no
/// serial are told apart by the port each is plugged into. It is written as its key, `usb:c0de:cafe:SERIAL` with a
/// serial and `usb:c0de:cafe@003-1.2` without one, so the text holds the identity only; a device with neither is
/// `usb:c0de:cafe`.
#[derive_shrink_wrap(
    borrowed,
    owned(feature = "std"),
    cfg_attr(feature = "defmt", derive(defmt::Format)),
    derive(Clone, Debug, PartialEq, Eq, Hash)
)]
pub struct UsbDevice {
    /// The vendor and product id.
    pub id: UsbId,
    /// The serial number, `None` when the device reports none.
    pub serial: Option<UsbSerial>,
    /// Where the host enumerated the device, `None` where the host gives no path.
    pub path: Option<UsbPath>,
}

/// What names one device among those with the same [UsbId], see [UsbDevice::identity].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum UsbIdentity<'a> {
    /// The device reports a serial number.
    Serial(&'a UsbSerial),
    /// The device reports no serial number: the port it is plugged into names it.
    Path(&'a UsbPath),
}

impl UsbDevice {
    /// A device with id `id`, no serial and no path.
    pub const fn new(id: UsbId) -> Self {
        UsbDevice {
            id,
            serial: None,
            path: None,
        }
    }

    /// What names this device among those with the same id: the serial when present, else the path; `None` with
    /// neither.
    pub fn identity(&self) -> Option<UsbIdentity<'_>> {
        match (&self.serial, &self.path) {
            (Some(serial), _) => Some(UsbIdentity::Serial(serial)),
            (None, Some(path)) => Some(UsbIdentity::Path(path)),
            (None, None) => None,
        }
    }

    /// The device with only what its key holds: the path is dropped when there is a serial.
    pub fn identity_only(&self) -> Self {
        UsbDevice {
            id: self.id,
            serial: self.serial,
            path: if self.serial.is_some() {
                None
            } else {
                self.path.clone()
            },
        }
    }

    /// The same device as `other`: the same id and the same identity, both present.
    pub fn same_device(&self, other: &UsbDevice) -> bool {
        self.id == other.id && self.identity().is_some() && self.identity() == other.identity()
    }
}

impl fmt::Display for UsbDevice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "usb:{}", self.id)?;
        match self.identity() {
            Some(UsbIdentity::Serial(serial)) => write!(f, ":{serial}"),
            Some(UsbIdentity::Path(path)) => write!(f, "@{path}"),
            None => Ok(()),
        }
    }
}

/// Parses a key: `usb:VID:PID`, then `:SERIAL` (the rest of the text, as it is) or `@BUS-PORTS`.
impl FromStr for UsbDevice {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Error> {
        let rest = s.strip_prefix("usb:").ok_or(Error::Key)?;
        let (vid, rest) = rest.split_once(':').ok_or(Error::Key)?;
        let end = rest.find([':', '@']).unwrap_or(rest.len());
        let (pid, rest) = rest.split_at(end);
        let mut device = UsbDevice::new(UsbId::new(hex_id(vid)?, hex_id(pid)?));
        if let Some(serial) = rest.strip_prefix(':') {
            device.serial = Some(UsbSerial::new(serial)?);
        } else if let Some(path) = rest.strip_prefix('@') {
            device.path = Some(path.parse()?);
        }
        Ok(device)
    }
}
