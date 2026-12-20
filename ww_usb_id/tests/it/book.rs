//! The examples of `docs/ww_usb_id.md`.

use std::fmt::Write;

use shrink_wrap::prelude::*;
use ww_usb_id::{UsbDevice, UsbId, UsbMatch, UsbPath, UsbSerial};

#[test]
fn text_forms() {
    // --8<-- [start:text]
    let id: UsbId = "1397:0507".parse().unwrap();
    let path: UsbPath = "3-1.2".parse().unwrap();
    assert_eq!(path, "003-1.2".parse().unwrap()); // a bus of digits compares by its number

    let device = UsbDevice {
        id,
        serial: None,
        path: Some(path),
    };
    assert_eq!(device.to_string(), "usb:1397:0507@3-1.2"); // no serial: the path names it

    let device = UsbDevice {
        serial: Some(UsbSerial::new("4E0A").unwrap()),
        ..device
    };
    assert_eq!(device.to_string(), "usb:1397:0507:4E0A"); // a serial names it
    // --8<-- [end:text]
}

#[test]
fn filters() {
    // --8<-- [start:filter]
    const BOOTSEL: u16 = 0x2e8a;
    let filter = UsbMatch::ids(BOOTSEL, &[0x0003, 0x000f]).unwrap();
    let pico2 = UsbDevice::new(UsbId::new(BOOTSEL, 0x000f));
    assert!(filter.matches(&pico2));
    assert!(
        !filter
            .with_serial(UsbSerial::new("E661").unwrap())
            .matches(&pico2)
    );
    // --8<-- [end:filter]
}

fn hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<Vec<_>>()
        .join(" ")
}

#[test]
fn book_output_bytes() {
    let mut out = String::from("| Value | Bytes | Count |\n| --- | --- | --- |\n");
    let mut row = |name: &str, bytes: &[u8]| {
        writeln!(out, "| {name} | `{}` | {} |", hex(bytes), bytes.len()).unwrap();
    };
    let mut buf = [0u8; 256];
    let id = UsbId::new(0xc0de, 0xcafe);
    row("`UsbId` c0de:cafe", id.to_ww_bytes(&mut buf).unwrap());
    let serial = UsbSerial::new("4E0A").unwrap();
    row("`UsbSerial` 4E0A", serial.to_ww_bytes(&mut buf).unwrap());
    let path: UsbPath = "003-1.2".parse().unwrap();
    row("`UsbPath` 003-1.2", path.to_ww_bytes(&mut buf).unwrap());
    let device = UsbDevice {
        id,
        serial: Some(serial),
        path: Some(path),
    };
    row(
        "`UsbDevice` with both",
        device.to_ww_bytes(&mut buf).unwrap(),
    );
    row(
        "`UsbMatch` c0de:cafe",
        UsbMatch::id(id).to_ww_bytes(&mut buf).unwrap(),
    );
    book_outputs::check("ww_usb_id/bytes.md", &out);
}
