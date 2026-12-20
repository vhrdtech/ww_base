# ww_usb_id

USB device identity for firmware, host libraries and tools (STD-139): `UsbId` (`c0de:cafe`), `UsbSerial`, `UsbPath` (`003-1.2`, the bus and port chain as nusb names them on Linux, macOS and Windows), `UsbDevice` with its key (`usb:c0de:cafe:SERIAL`, or `usb:c0de:cafe@003-1.2` without a serial), and the filter `UsbMatch`. `no_std`, no allocator, shrink_wrap types. See `docs/ww_usb_id.md`.
