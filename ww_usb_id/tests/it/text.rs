use ww_usb_id::{Error, UsbDevice, UsbId, UsbIdentity, UsbMatch, UsbPath, UsbSerial};

#[test]
fn id_parses_hex_with_optional_prefix() {
    let cases = [
        ("0bda:9210", "0bda:9210"),
        ("0x1209:0x1", "1209:0001"),
        ("C0DE:CAFE", "c0de:cafe"),
        ("  c0de:cafe\n", "c0de:cafe"),
        ("0X2e8a:000F", "2e8a:000f"),
    ];
    for (text, written) in cases {
        let id: UsbId = text.parse().unwrap_or_else(|e| panic!("{text:?}: {e}"));
        assert_eq!(id.to_string(), written, "{text:?}");
    }
}

#[test]
fn id_refuses_malformed_text() {
    for text in [
        "",
        "0bda",
        "0bda:",
        ":9210",
        "0bda:92100",
        "xyz:1",
        "1:2:3",
        "0x:1",
        "+1:2",
        "0x0x1:2",
    ] {
        assert_eq!(text.parse::<UsbId>(), Err(Error::Id), "{text:?}");
    }
}

#[test]
fn path_parses_bus_and_ports() {
    let path: UsbPath = "003-1.2".parse().unwrap();
    assert_eq!(path.bus(), "003");
    assert_eq!(path.ports(), &[1, 2]);
    assert_eq!(path.to_string(), "003-1.2");

    let windows: UsbPath = "PCIROOT(0)#PCI(0103)#PCI(0000)#USBROOT(0)-7"
        .parse()
        .unwrap();
    assert_eq!(windows.bus(), "PCIROOT(0)#PCI(0103)#PCI(0000)#USBROOT(0)");
    assert_eq!(windows.ports(), &[7]);

    let mac: UsbPath = "14-2.1.4".parse().unwrap();
    assert_eq!(mac.ports(), &[2, 1, 4]);
}

#[test]
fn path_refuses_malformed_text() {
    let cases = [
        ("3", Error::PathSyntax),
        ("-1", Error::Bus),
        ("3 4-1", Error::Bus),
        ("3@4-1", Error::Bus),
        ("3:4-1", Error::Bus),
        ("3-", Error::Ports),
        ("3-1..2", Error::Ports),
        ("3-1.256", Error::Ports),
        ("3-1.x", Error::Ports),
        ("3-1-2", Error::Ports),
        ("3-1.2.3.4.5.6.7.8", Error::Ports),
    ];
    for (text, error) in cases {
        assert_eq!(text.parse::<UsbPath>(), Err(error), "{text:?}");
    }
    let long_bus = "a".repeat(UsbPath::BUS_LEN_MAX + 1);
    assert_eq!(UsbPath::new(&long_bus, &[1]), Err(Error::Bus));
    assert!(UsbPath::new(&long_bus[1..], &[1]).is_ok());
    assert_eq!(UsbPath::new("3", &[]), Err(Error::Ports));
}

#[test]
fn bus_of_digits_compares_without_leading_zeros() {
    let short: UsbPath = "3-1.2".parse().unwrap();
    let padded: UsbPath = "003-1.2".parse().unwrap();
    assert_eq!(short, padded);
    assert_eq!(hash(&short), hash(&padded));
    assert_eq!(short.to_string(), "3-1.2", "written as given");
    assert_eq!("000-1".parse::<UsbPath>(), "0-1".parse());
    assert_ne!("3-1.2".parse::<UsbPath>(), "3-1.3".parse());
    assert_ne!("3-1.2".parse::<UsbPath>(), "4-1.2".parse());
    assert_ne!(
        "03a-1".parse::<UsbPath>(),
        "3a-1".parse(),
        "only a bus of digits only"
    );
}

fn hash(value: &impl std::hash::Hash) -> u64 {
    use std::hash::{BuildHasher, BuildHasherDefault, DefaultHasher};
    BuildHasherDefault::<DefaultHasher>::default().hash_one(value)
}

#[test]
fn serial_is_bounded_and_kept_as_is() {
    assert_eq!(UsbSerial::new(""), Err(Error::Serial));
    let longest = "é".repeat(UsbSerial::LEN_MAX / 2);
    assert!(UsbSerial::new(&longest).is_ok());
    assert_eq!(UsbSerial::new(&format!("{longest}x")), Err(Error::Serial));
    let spaced: UsbSerial = " 4E:0A ".parse().unwrap();
    assert_eq!(spaced.as_str(), " 4E:0A ");
}

#[test]
fn device_key_is_serial_else_path() {
    let id = UsbId::new(0xc0de, 0xcafe);
    let path: UsbPath = "003-1.2".parse().unwrap();
    let serial = UsbSerial::new("4E0A").unwrap();

    let mut device = UsbDevice::new(id);
    assert_eq!(device.identity(), None);
    assert_eq!(device.to_string(), "usb:c0de:cafe");

    device.path = Some(path.clone());
    assert_eq!(device.identity(), Some(UsbIdentity::Path(&path)));
    assert_eq!(device.to_string(), "usb:c0de:cafe@003-1.2");

    device.serial = Some(serial);
    assert_eq!(device.identity(), Some(UsbIdentity::Serial(&serial)));
    assert_eq!(device.to_string(), "usb:c0de:cafe:4E0A");
}

#[test]
fn devices_without_serial_are_told_apart_by_path() {
    let id = UsbId::new(0x1397, 0x0507);
    let at = |path: &str| UsbDevice {
        id,
        serial: None,
        path: Some(path.parse().unwrap()),
    };
    assert!(!at("003-1.2").same_device(&at("003-1.3")));
    assert_ne!(at("003-1.2").to_string(), at("003-1.3").to_string());
    assert!(at("003-1.2").same_device(&at("3-1.2")));
    assert!(
        !UsbDevice::new(id).same_device(&UsbDevice::new(id)),
        "no identity, no match"
    );
}

#[test]
fn device_parses_keys() {
    let device: UsbDevice = "usb:c0de:cafe:SN:with:colons".parse().unwrap();
    assert_eq!(device.serial.unwrap().as_str(), "SN:with:colons");
    let device: UsbDevice = "usb:1397:0507@PCIROOT(0)#PCI(0103)#PCI(0000)#USBROOT(0)-7"
        .parse()
        .unwrap();
    assert_eq!(device.path.unwrap().ports(), &[7]);
    assert_eq!(
        "usb:c0de:cafe".parse::<UsbDevice>(),
        Ok(UsbDevice::new(UsbId::new(0xc0de, 0xcafe)))
    );
    for (text, error) in [
        ("c0de:cafe:1", Error::Key),
        ("usb:c0de", Error::Key),
        ("usb:c0de:cafe:", Error::Serial),
        ("usb:c0de:cafe@3", Error::PathSyntax),
        ("usb:c0dex:cafe:1", Error::Id),
    ] {
        assert_eq!(text.parse::<UsbDevice>(), Err(error), "{text:?}");
    }
}

#[test]
fn filter_checks_every_part_that_is_set() {
    let device = UsbDevice {
        id: UsbId::new(0x2e8a, 0x000f),
        serial: Some(UsbSerial::new("e6614c311b7e8f2a").unwrap()),
        path: Some("3-1.2".parse().unwrap()),
    };
    let passes = [
        UsbMatch::any(),
        UsbMatch::vendor(0x2e8a),
        UsbMatch::id(device.id),
        UsbMatch::ids(0x2e8a, &[0x0003, 0x000f]).unwrap(),
        UsbMatch::any().with_serial(UsbSerial::new("E6614C311B7E8F2A").unwrap()),
        UsbMatch::vendor(0x2e8a).with_path("003-1.2".parse().unwrap()),
    ];
    for filter in &passes {
        assert!(filter.matches(&device), "{filter:?}");
    }
    let fails = [
        UsbMatch::vendor(0x2e8b),
        UsbMatch::ids(0x2e8a, &[0x0003]).unwrap(),
        UsbMatch::any().with_serial(UsbSerial::new("e6614c311b7e8f2").unwrap()),
        UsbMatch::any().with_path("3-1.3".parse().unwrap()),
    ];
    for filter in &fails {
        assert!(!filter.matches(&device), "{filter:?}");
    }
    let no_serial = UsbDevice {
        serial: None,
        ..device
    };
    assert!(
        !UsbMatch::any()
            .with_serial(UsbSerial::new("x").unwrap())
            .matches(&no_serial)
    );
    assert_eq!(
        UsbMatch::ids(1, &[0; UsbMatch::PIDS_MAX + 1]),
        Err(Error::Pids)
    );
}
