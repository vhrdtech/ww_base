---
level: advanced
---

# ww_usb_id

The `ww_usb_id` crate holds the types that say which USB device a program means. Firmware uses them for the ids in its device descriptor. Host libraries and tools use them to list, select, and lock devices. Each type is a shrink_wrap type with the same bytes on every target, and none needs an allocator.

```toml
[dependencies]
ww_usb_id = { git = "https://github.com/vhrdtech/ww_base" }
```

## Types

| Type         | Holds                                                                  | Written as                 |
|--------------|------------------------------------------------------------------------|----------------------------|
| `UsbId`      | the vendor id and product id of the device descriptor                  | `c0de:cafe`                |
| `UsbSerial`  | the serial-number string descriptor, 1 to 378 bytes                     | the text itself            |
| `UsbPath`    | the bus and the chain of hub ports, 1 to 7 ports                        | `003-1.2`                  |
| `UsbDevice`  | a `UsbId`, an optional `UsbSerial`, and an optional `UsbPath`            | `usb:c0de:cafe:SERIAL`     |
| `UsbMatch`   | a filter by vendor id, product ids, serial, and path                     | no text form               |

The text forms are the ones the `ww` command line takes: `--vid-pid c0de:cafe`, `--usb-path 3-1.2`, and `--serial`. A `UsbId` parses 1 to 4 hex digits per id, in either case and with an optional `0x`. It writes four lowercase digits per id, as lsusb does.

## Which device is which

A serial number names a device wherever it is plugged in, but many devices report none. The port such a device is plugged into, its path, names it instead. The identity of a `UsbDevice` is therefore its serial when it has one, and its path otherwise. Their paths tell apart two devices with the same `UsbId` and no serial.

A `UsbDevice` writes itself as its key, which holds the identity only. The key is `usb:VID:PID:SERIAL` for a device with a serial and `usb:VID:PID@BUS-PORTS` for one without. The serial comes last and the parser takes it as it is, so it may hold any character, a colon included.

```rust
--8<-- "ww_usb_id/tests/it/book.rs:text"
```

## Paths on each host

A path is the host's own name of the bus, followed by the ports from the root hub to the device. It names a device only on that host, and only while the device stays in the same port. The bus is the name nusb gives it:

| Host    | Bus                                                    | Ports                                         | Example                                         |
|---------|--------------------------------------------------------|-----------------------------------------------|-------------------------------------------------|
| Linux   | the bus number, three digits                           | the device path of sysfs                       | `003-1.2`                                       |
| macOS   | the top byte of the location id, in hex                | the following nibbles of the location id       | `14-2.1`                                        |
| Windows | the location path of the root hub, up to `#USBROOT(n)` | the `#USB(n)` steps of the device's location path | `PCIROOT(0)#PCI(0103)#PCI(0000)#USBROOT(0)-7` |

On Windows, a device's location paths come from the `DEVPKEY_Device_LocationPaths` property, for example `PCIROOT(0)#PCI(0103)#PCI(0000)#USBROOT(0)#USB(7)`. The part up to `#USBROOT(0)` is the bus, and each `#USB(n)` after it is one port. A Windows port number can be above 15, which a macOS location id can't hold. The crate doesn't use the `Port_#0007.Hub_#0001` form of the location information, because its hub number changes with the order in which Windows finds the hubs.

A bus of digits only compares by its number, so `3-1.2` and `003-1.2` are the same path. Linux names the device `3-1.2` in sysfs, while nusb gives the bus as `003`. Each path writes its bus as it came in.

## Filters

A `UsbMatch` passes a device when the device passes every part that is set. No vendor id passes any device, and an empty product list passes any product of the vendor. A serial compares ignoring ASCII case and needs the device to report one. A path needs the device to be at the same path.

```rust
--8<-- "ww_usb_id/tests/it/book.rs:filter"
```

## Bytes

--8<-- "docs/generated/ww_usb_id/bytes.md"

`UsbId` is `sized`, 4 bytes. `UsbSerial` is a string on the wire, and `UsbPath` is `final_structure`. `UsbDevice` and `UsbMatch` can gain fields later. A reader refuses a value that the constructors refuse, such as an empty serial, a path without ports, or product ids without a vendor id.

## Features

| Feature | What                                                          |
|---------|---------------------------------------------------------------|
| `std`   | (default) the owned shrink_wrap traits, via `shrink_wrap/std` |
| `defmt` | `defmt::Format` on every type, via `shrink_wrap/defmt`        |
