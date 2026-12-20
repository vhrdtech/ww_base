use core::cmp::Ordering;
use core::fmt;
use core::hash::{Hash, Hasher};
use core::str::FromStr;

use shrink_wrap::prelude::*;

use crate::Error;

/// Where the host enumerated a USB device: the bus and the chain of hub ports from the root hub, written and parsed
/// as `003-1.2`.
///
/// The bus is the host's own name for it, as nusb's `bus_id` gives it: `003` on Linux, the top byte of the
/// location id in hex on macOS (`14`), and on Windows the location path of the root hub
/// (`PCIROOT(0)#PCI(0103)#PCI(0000)#USBROOT(0)`), whose `#USB(n)` steps after it are the ports. A path names a
/// device only on its host, and only while it stays plugged into the same port.
///
/// A bus of digits only compares by its number, so `3-1.2` and `003-1.2` are the same path; each is written as it
/// was given.
#[derive_shrink_wrap(
    borrowed,
    owned(feature = "std"),
    cfg_attr(feature = "defmt", derive(defmt::Format)),
    derive(Clone, Debug),
    final_structure,
    validate = UsbPath::check
)]
pub struct UsbPath {
    /// The host's name of the bus, 1 to 128 bytes without whitespace, `-`, `@` or `:`.
    bus: ArrayString<128>,
    /// The hub ports from the root hub to the device, 1 to 7.
    ports: ArrayVec<u8, 7>,
}

impl UsbPath {
    /// The longest bus name in bytes.
    // spirit-level: allow(exact-units-quantity) the bound of ArrayString, compared with str::len
    pub const BUS_LEN_MAX: usize = 128;
    /// The most ports in a chain: USB allows at most 5 hubs between the root hub and a device, which makes 7
    /// tiers.
    pub const PORTS_MAX: usize = 7;

    /// The path through `ports` on bus `bus`.
    ///
    /// # Errors
    ///
    /// [Error::Bus] when `bus` is empty, longer than [BUS_LEN_MAX](Self::BUS_LEN_MAX) bytes or holds whitespace,
    /// `-`, `@` or `:`; [Error::Ports] when `ports` is empty or longer than [PORTS_MAX](Self::PORTS_MAX).
    pub fn new(bus: &str, ports: &[u8]) -> Result<Self, Error> {
        if !bus_ok(bus) {
            return Err(Error::Bus);
        }
        if ports.is_empty() || ports.len() > Self::PORTS_MAX {
            return Err(Error::Ports);
        }
        let mut chain = ArrayVec::new();
        for &port in ports {
            chain
                .push(port)
                .expect("the length was checked against PORTS_MAX");
        }
        Ok(UsbPath {
            bus: ArrayString::try_from(bus).expect("the length was checked against BUS_LEN_MAX"),
            ports: chain,
        })
    }

    /// The bus, as it was given.
    pub fn bus(&self) -> &str {
        self.bus.as_str()
    }

    /// The hub ports from the root hub to the device.
    pub fn ports(&self) -> &[u8] {
        self.ports.as_slice()
    }

    /// The bus as it compares: a bus of digits only without its leading zeros.
    fn bus_key(&self) -> &str {
        let bus = self.bus.as_str();
        if bus.bytes().all(|b| b.is_ascii_digit()) {
            let trimmed = bus.trim_start_matches('0');
            if trimmed.is_empty() { "0" } else { trimmed }
        } else {
            bus
        }
    }

    fn check(&self) -> Result<(), ShrinkWrapError> {
        if !bus_ok(self.bus.as_str()) || self.ports.is_empty() {
            return Err(ShrinkWrapError::SubtypeOutOfRange);
        }
        Ok(())
    }
}

const _: () = assert!(
    UsbPath::BUS_LEN_MAX == 128,
    "BUS_LEN_MAX is the bus's bound"
);
const _: () = assert!(UsbPath::PORTS_MAX == 7, "PORTS_MAX is the chain's bound");

fn bus_ok(bus: &str) -> bool {
    !bus.is_empty()
        && bus.len() <= UsbPath::BUS_LEN_MAX
        && !bus
            .chars()
            .any(|c| c.is_whitespace() || matches!(c, '-' | '@' | ':'))
}

/// A port of 1 to 3 decimal digits that fits a `u8`.
fn decimal_port(s: &str) -> Option<u8> {
    if s.is_empty() || s.len() > 3 {
        return None;
    }
    s.bytes().try_fold(0u8, |n, b| {
        let digit = b.checked_sub(b'0').filter(|d| *d <= 9)?;
        n.checked_mul(10)?.checked_add(digit)
    })
}

impl PartialEq for UsbPath {
    fn eq(&self, other: &Self) -> bool {
        self.bus_key() == other.bus_key() && self.ports() == other.ports()
    }
}

impl Eq for UsbPath {}

impl Hash for UsbPath {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.bus_key().hash(state);
        self.ports().hash(state);
    }
}

impl PartialOrd for UsbPath {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for UsbPath {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.bus_key(), self.ports()).cmp(&(other.bus_key(), other.ports()))
    }
}

impl fmt::Display for UsbPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}-", self.bus())?;
        for (i, port) in self.ports().iter().enumerate() {
            if i > 0 {
                f.write_str(".")?;
            }
            write!(f, "{port}")?;
        }
        Ok(())
    }
}

/// Parses `BUS-PORTS`: the bus up to the first `-`, then decimal ports separated by `.`; whitespace around is
/// ignored.
impl FromStr for UsbPath {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Error> {
        let (bus, ports) = s.trim().split_once('-').ok_or(Error::PathSyntax)?;
        let mut chain = [0u8; UsbPath::PORTS_MAX];
        let mut len = 0;
        for port in ports.split('.') {
            let slot = chain.get_mut(len).ok_or(Error::Ports)?;
            *slot = decimal_port(port).ok_or(Error::Ports)?;
            len += 1;
        }
        UsbPath::new(bus, &chain[..len])
    }
}
