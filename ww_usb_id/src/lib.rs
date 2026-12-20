#![cfg_attr(not(feature = "std"), no_std)]
//! USB device identity, one set of types for firmware, host libraries and tools.
//!
//! - [UsbId]: the vendor and product id, written `c0de:cafe`.
//! - [UsbSerial]: the serial-number string descriptor.
//! - [UsbPath]: the bus and the port chain the host enumerated the device on, written `003-1.2`.
//! - [UsbDevice]: all three, and the rule for which of them names one device: the serial when present, else the
//!   path. Written as its key, `usb:c0de:cafe:SERIAL` or `usb:c0de:cafe@003-1.2`.
//! - [UsbMatch]: a filter over a [UsbDevice] by vendor id, product ids, serial and path.
//!
//! Each type is a shrink_wrap type with the same bytes on every target and needs no allocator. See
//! `docs/ww_usb_id.md`.

mod device;
mod error;
mod filter;
mod id;
mod path;
mod serial;

pub use device::{UsbDevice, UsbIdentity};
pub use error::Error;
pub use filter::UsbMatch;
pub use id::UsbId;
pub use path::UsbPath;
pub use serial::UsbSerial;
