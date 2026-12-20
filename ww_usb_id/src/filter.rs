use shrink_wrap::prelude::*;

use crate::{Error, UsbDevice, UsbId, UsbPath, UsbSerial};

/// A filter over [UsbDevice]s: a vendor id with any of a list of product ids, a serial and a path, each optional.
///
/// A device matches when it passes every part that is set: no vendor id matches any id, an empty product list
/// matches any product of the vendor, a serial compares ignoring ASCII case and needs the device to report one, and
/// a path needs the device to have the same path.
#[derive_shrink_wrap(
    borrowed,
    owned(feature = "std"),
    cfg_attr(feature = "defmt", derive(defmt::Format)),
    derive(Clone, Debug, PartialEq, Eq),
    validate = UsbMatch::check
)]
pub struct UsbMatch {
    /// The vendor id, `None` for any.
    vid: Option<u16>,
    /// The product ids, empty for any; only with a vendor id.
    pids: ArrayVec<u16, 8>,
    /// The serial, compared ignoring ASCII case; `None` for any.
    serial: Option<UsbSerial>,
    /// The path; `None` for any.
    path: Option<UsbPath>,
}

const _: () = assert!(UsbMatch::PIDS_MAX == 8, "PIDS_MAX is the list's bound");

impl UsbMatch {
    /// The most product ids in one filter.
    pub const PIDS_MAX: usize = 8;

    /// The filter every device passes.
    pub const fn any() -> Self {
        UsbMatch {
            vid: None,
            pids: ArrayVec::new(),
            serial: None,
            path: None,
        }
    }

    /// Every product of vendor `vid`.
    pub const fn vendor(vid: u16) -> Self {
        UsbMatch {
            vid: Some(vid),
            pids: ArrayVec::new(),
            serial: None,
            path: None,
        }
    }

    /// The devices with id `id`.
    pub fn id(id: UsbId) -> Self {
        let mut filter = UsbMatch::vendor(id.vid);
        filter
            .pids
            .push(id.pid)
            .expect("an empty list has room for one id");
        filter
    }

    /// The products `pids` of vendor `vid`; an empty `pids` is every product of the vendor.
    ///
    /// # Errors
    ///
    /// [Error::Pids] with more than [PIDS_MAX](Self::PIDS_MAX) product ids.
    pub fn ids(vid: u16, pids: &[u16]) -> Result<Self, Error> {
        if pids.len() > Self::PIDS_MAX {
            return Err(Error::Pids);
        }
        let mut filter = UsbMatch::vendor(vid);
        for &pid in pids {
            filter
                .pids
                .push(pid)
                .expect("the length was checked against PIDS_MAX");
        }
        Ok(filter)
    }

    /// This filter, passing only the device with serial `serial`.
    #[must_use]
    pub fn with_serial(mut self, serial: UsbSerial) -> Self {
        self.serial = Some(serial);
        self
    }

    /// This filter, passing only the device at `path`.
    #[must_use]
    pub fn with_path(mut self, path: UsbPath) -> Self {
        self.path = Some(path);
        self
    }

    /// The vendor id, `None` for any.
    pub fn vid(&self) -> Option<u16> {
        self.vid
    }

    /// The product ids, empty for any product of the vendor.
    pub fn pids(&self) -> &[u16] {
        self.pids.as_slice()
    }

    /// The serial, `None` for any.
    pub fn serial(&self) -> Option<&UsbSerial> {
        self.serial.as_ref()
    }

    /// The path, `None` for any.
    pub fn path(&self) -> Option<&UsbPath> {
        self.path.as_ref()
    }

    /// Whether `id` passes the vendor and product part.
    pub fn matches_id(&self, id: UsbId) -> bool {
        self.vid.is_none_or(|vid| vid == id.vid)
            && (self.pids.is_empty() || self.pids.contains(&id.pid))
    }

    /// Whether `device` passes every part of this filter.
    pub fn matches(&self, device: &UsbDevice) -> bool {
        self.matches_id(device.id)
            && self.serial.as_ref().is_none_or(|want| {
                device
                    .serial
                    .as_ref()
                    .is_some_and(|serial| serial.as_str().eq_ignore_ascii_case(want.as_str()))
            })
            && self
                .path
                .as_ref()
                .is_none_or(|want| device.path.as_ref() == Some(want))
    }

    fn check(&self) -> Result<(), ShrinkWrapError> {
        if self.vid.is_none() && !self.pids.is_empty() {
            return Err(ShrinkWrapError::SubtypeOutOfRange);
        }
        Ok(())
    }
}

impl Default for UsbMatch {
    fn default() -> Self {
        UsbMatch::any()
    }
}
