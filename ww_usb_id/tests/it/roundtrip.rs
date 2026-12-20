//! Every type through its text form and through the wire, and back.

use proptest::prelude::*;
use shrink_wrap::prelude::*;
use ww_usb_id::{UsbDevice, UsbId, UsbMatch, UsbPath, UsbSerial};

fn id() -> impl Strategy<Value = UsbId> {
    (any::<u16>(), any::<u16>()).prop_map(|(vid, pid)| UsbId::new(vid, pid))
}

fn serial() -> impl Strategy<Value = UsbSerial> {
    prop_oneof![
        "\\PC{1,40}",
        "[0-9A-F]{1,32}",
        "[ -~]{1,120}",
        Just("é".repeat(UsbSerial::LEN_MAX / 2)),
    ]
    .prop_map(|s| UsbSerial::new(&s).expect("the strategies stay in bounds"))
}

fn bus() -> impl Strategy<Value = String> {
    prop_oneof![
        "[0-9]{1,3}",
        "[0-9a-f]{2}",
        "PCIROOT\\([0-9]\\)(#PCI\\([0-9A-F]{4}\\)){1,9}#USBROOT\\([0-9]\\)",
    ]
}

fn path() -> impl Strategy<Value = UsbPath> {
    (
        bus(),
        prop::collection::vec(any::<u8>(), 1..=UsbPath::PORTS_MAX),
    )
        .prop_map(|(bus, ports)| UsbPath::new(&bus, &ports).expect("the strategies stay in bounds"))
}

fn device() -> impl Strategy<Value = UsbDevice> {
    (id(), prop::option::of(serial()), prop::option::of(path()))
        .prop_map(|(id, serial, path)| UsbDevice { id, serial, path })
}

fn filter() -> impl Strategy<Value = UsbMatch> {
    (
        prop::option::of((
            any::<u16>(),
            prop::collection::vec(any::<u16>(), 0..=UsbMatch::PIDS_MAX),
        )),
        prop::option::of(serial()),
        prop::option::of(path()),
    )
        .prop_map(|(ids, serial, path)| {
            let mut filter = match ids {
                Some((vid, pids)) => {
                    UsbMatch::ids(vid, &pids).expect("the strategy stays in bounds")
                }
                None => UsbMatch::any(),
            };
            if let Some(serial) = serial {
                filter = filter.with_serial(serial);
            }
            if let Some(path) = path {
                filter = filter.with_path(path);
            }
            filter
        })
}

fn through_wire<T>(value: &T) -> T
where
    T: SerializeShrinkWrap + for<'i> DeserializeShrinkWrap<'i>,
{
    let mut buf = [0u8; 1024];
    let bytes = value
        .to_ww_bytes(&mut buf)
        .expect("1 KiB holds every value");
    T::from_ww_bytes(bytes).expect("written bytes read back")
}

proptest! {
    #[test]
    fn id_round_trips(id in id()) {
        prop_assert_eq!(id.to_string().parse::<UsbId>(), Ok(id));
        prop_assert_eq!(through_wire(&id), id);
    }

    #[test]
    fn serial_round_trips(serial in serial()) {
        prop_assert_eq!(serial.to_string().parse::<UsbSerial>(), Ok(serial));
        prop_assert_eq!(through_wire(&serial), serial);
    }

    #[test]
    fn path_round_trips(path in path()) {
        let parsed: UsbPath = path.to_string().parse().expect("written text parses");
        prop_assert_eq!(parsed.bus(), path.bus());
        prop_assert_eq!(&parsed, &path);
        let read = through_wire(&path);
        prop_assert_eq!(read.bus(), path.bus());
        prop_assert_eq!(read, path);
    }

    #[test]
    fn device_round_trips(device in device()) {
        let key = device.to_string();
        let parsed: UsbDevice = key.parse().expect("written key parses");
        prop_assert_eq!(&parsed, &device.identity_only());
        prop_assert_eq!(parsed.to_string(), key);
        prop_assert_eq!(through_wire(&device), device);
    }

    #[test]
    fn filter_round_trips_through_the_wire(filter in filter()) {
        prop_assert_eq!(through_wire(&filter), filter);
    }
}

/// The wire shape of [UsbPath] without its checks.
#[derive_shrink_wrap(borrowed, final_structure)]
struct RawPath<'i> {
    bus: &'i str,
    ports: RefVec<'i, u8>,
}

/// The wire shape of [UsbMatch] without its checks.
#[derive_shrink_wrap(borrowed)]
struct RawMatch<'i> {
    vid: Option<u16>,
    pids: RefVec<'i, u16>,
    serial: Option<&'i str>,
    path: Option<RawPath<'i>>,
}

#[test]
fn wire_refuses_what_the_constructors_refuse() {
    let mut buf = [0u8; 64];
    let refused = Some(ShrinkWrapError::SubtypeOutOfRange);

    let empty = "".to_ww_bytes(&mut buf).unwrap();
    assert_eq!(UsbSerial::from_ww_bytes(empty).err(), refused);

    let no_ports = RawPath {
        bus: "3",
        ports: RefVec::Slice { slice: &[] },
    };
    let bytes = no_ports.to_ww_bytes(&mut buf).unwrap();
    assert_eq!(UsbPath::from_ww_bytes(bytes).err(), refused);
    let no_bus = RawPath {
        bus: "",
        ports: RefVec::Slice { slice: &[1] },
    };
    let bytes = no_bus.to_ww_bytes(&mut buf).unwrap();
    assert_eq!(UsbPath::from_ww_bytes(bytes).err(), refused);
    let spaced_bus = RawPath {
        bus: "3 4",
        ports: RefVec::Slice { slice: &[1] },
    };
    let bytes = spaced_bus.to_ww_bytes(&mut buf).unwrap();
    assert_eq!(UsbPath::from_ww_bytes(bytes).err(), refused);
    let good = RawPath {
        bus: "3",
        ports: RefVec::Slice { slice: &[1] },
    };
    let bytes = good.to_ww_bytes(&mut buf).unwrap();
    assert_eq!(UsbPath::from_ww_bytes(bytes).ok(), "3-1".parse().ok());

    let pids_without_vid = RawMatch {
        vid: None,
        pids: RefVec::Slice { slice: &[1] },
        serial: None,
        path: None,
    };
    let bytes = pids_without_vid.to_ww_bytes(&mut buf).unwrap();
    assert_eq!(UsbMatch::from_ww_bytes(bytes).err(), refused);
    let any = RawMatch {
        vid: None,
        pids: RefVec::Slice { slice: &[] },
        serial: None,
        path: None,
    };
    let bytes = any.to_ww_bytes(&mut buf).unwrap();
    assert_eq!(UsbMatch::from_ww_bytes(bytes), Ok(UsbMatch::any()));
}
