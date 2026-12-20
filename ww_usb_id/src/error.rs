use core::fmt;

/// Why a text or a value is not a USB identity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Error {
    /// Not `VID:PID` with each id 1 to 4 hex digits.
    Id,
    /// Not `BUS-PORTS` with ports separated by `.`.
    PathSyntax,
    /// A bus name that is empty, longer than [UsbPath::BUS_LEN_MAX](crate::UsbPath::BUS_LEN_MAX) bytes, or holds
    /// whitespace, `-`, `@` or `:`.
    Bus,
    /// A port chain that is empty, longer than [UsbPath::PORTS_MAX](crate::UsbPath::PORTS_MAX), or holds a port
    /// that is not a number from 0 to 255.
    Ports,
    /// A serial number that is empty or longer than [UsbSerial::LEN_MAX](crate::UsbSerial::LEN_MAX) bytes.
    Serial,
    /// More than [UsbMatch::PIDS_MAX](crate::UsbMatch::PIDS_MAX) product ids, or product ids without a vendor id.
    Pids,
    /// Not a device key: `usb:VID:PID:SERIAL` or `usb:VID:PID@BUS-PORTS`.
    Key,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Error::Id => "expected VID:PID in hex, e.g. c0de:cafe",
            Error::PathSyntax => "expected BUS-PORTS, e.g. 3-1.2",
            Error::Bus => "a bus name is 1 to 128 bytes, without whitespace, '-', '@' or ':'",
            Error::Ports => "a port chain is 1 to 7 ports, each 0 to 255",
            Error::Serial => "a serial number is 1 to 378 bytes",
            Error::Pids => "at most 8 product ids, and only with a vendor id",
            Error::Key => "expected usb:VID:PID:SERIAL or usb:VID:PID@BUS-PORTS",
        })
    }
}

impl core::error::Error for Error {}
