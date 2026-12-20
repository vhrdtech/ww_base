## Unreleased

### 🚀 Features

- New crate (STD-139): `UsbId`, `UsbSerial`, `UsbPath`, `UsbDevice` and `UsbMatch`, one USB identity for every repository.
- `UsbPath` compares a bus of digits by its number: `3-1.2` equals nusb's `003-1.2` (STD-139).
- `UsbDevice` is written as its key: `usb:VID:PID:SERIAL`, or `usb:VID:PID@BUS-PORTS` without a serial (STD-139).
