//! The examples of the Advanced pages on values known only at run time (`docs/runtime_units.md`,
//! `run_time_scales.md`, `time_points.md`, `coded_numbers.md` and `unit_systems.md`): the code the pages include and
//! the bytes a reader sees, in golden files (`docs/generated/ww_si/`).
#![cfg(feature = "std")]

use shrink_wrap::prelude::*;
use std::fmt::Write as _;
use ww_si::units::{self, AngularVelocity, Per, Radian, Second as SecondUnit, Sqrt, Torque};
use ww_si::{
    AnyQuantity, Dim, Magnitude, MarkerId, Prefix, PrefixPolicy, Provenance, SIExpr, Unit, UnitDef,
    UnitNames, Volt,
};

fn hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<Vec<_>>()
        .join(" ")
}

fn bytes_of<T: SerializeShrinkWrap>(value: &T) -> Vec<u8> {
    let mut buf = [0u8; 512];
    let mut writer = BufWriter::new(&mut buf);
    value.ser_shrink_wrap(&mut writer).unwrap();
    writer.finish_and_take().unwrap().to_vec()
}

#[test]
fn any_quantity() {
    // --8<-- [start:any]
    // a typed quantity turned into one: the value carries the unit's whole definition
    let v = AnyQuantity::from(Volt::milli(3300u16));
    assert_eq!(v.to_string(), "3300 mV");
    assert_eq!(format!("{v:#}"), "3.3 V");
    assert_eq!(v.to_quantity::<units::Volt>(), Some(Volt::milli(3300u16)));
    // an expression of units, as the wire has it
    let damping = SIExpr::of::<Per<Torque, AngularVelocity>>();
    assert_eq!(damping.to_string(), "N·m/(rad/s)");
    // --8<-- [end:any]
}

#[test]
fn by_reference() {
    let v = AnyQuantity::from(Volt::milli(3300u16));
    // --8<-- [start:reference]
    // the same value naming its unit by reference, for a reader that has a table of the units
    let by_ref = v.compact_in(&units::TABLE, &mut []).unwrap();
    assert_eq!(
        by_ref.unit,
        SIExpr::Ref(MarkerId {
            crate_name: "exact_units",
            name: "Volt",
        })
    );
    assert_eq!(by_ref.to_si_f64(&units::TABLE), Some(3.3));
    // a table that doesn't list the unit gives no factor
    assert_eq!(by_ref.to_si_f64(&()), None);
    // --8<-- [end:reference]
}

#[test]
fn own_unit_at_run_time() {
    // --8<-- [start:own]
    // a unit no table lists, in full: its dimension and scale let it convert to SI anyway
    let rpm = SIExpr::Def(UnitDef {
        id: MarkerId {
            crate_name: "my_api",
            name: "Rpm",
        },
        names: UnitNames::new("rpm", PrefixPolicy::Decimal),
        dim: <Per<Radian, SecondUnit> as Unit>::DIM,
        quantity: None,
        // exactly π/30 rad/s: 2π per 60 s
        scale: Magnitude::new(1, 30, 0, 0, 1),
        provenance: Provenance::Defined,
    });
    let speed = AnyQuantity::new(Prefix::Kilo, 3u8, rpm);
    assert_eq!(speed.to_string(), "3 krpm");
    // --8<-- [end:own]
}

#[test]
fn book_output_unit_bytes() {
    let mut out = String::from("| Value | Bytes | Count |\n| --- | --- | --- |\n");
    let mut row = |name: &str, bytes: &[u8]| {
        // the long ones show how big they are, not every byte
        let shown = if bytes.len() <= 24 {
            format!("`{}`", hex(bytes))
        } else {
            "(long)".to_string()
        };
        writeln!(out, "| {name} | {shown} | {} |", bytes.len()).unwrap();
    };
    let dim = |d: Dim<'static>| bytes_of(&d);
    row("`Dim` of `Volt`", &dim(<units::Volt as Unit>::DIM));
    row(
        "`Dim` of `Per<Volt, Sqrt<Hertz>>`",
        &dim(<Per<units::Volt, Sqrt<units::Hertz>> as Unit>::DIM),
    );
    row(
        "`Dim` of `AngularVelocity`",
        &dim(<AngularVelocity as Unit>::DIM),
    );
    row("`Magnitude` one", &bytes_of(&Magnitude::ONE));
    let volt = SIExpr::of::<units::Volt>();
    row("`SIExpr` of `Volt`, in full", &bytes_of(&volt));
    let v = AnyQuantity::from(Volt::milli(3300u16));
    let compact = v.compact_in(&units::TABLE, &mut []).unwrap();
    row("the same compacted, a reference", &bytes_of(&compact.unit));
    row("`AnyQuantity` of 3300 mV, unit in full", &bytes_of(&v));
    row("the same, unit by reference", &bytes_of(&compact));
    row(
        "`Volt::milli(3300u16)`, unit in the type",
        &bytes_of(&Volt::milli(3300u16)),
    );
    book_outputs::check("ww_si/unit_bytes.md", &out);
}

#[test]
fn run_scale() {
    use ww_si::{RunScale, Ticks};
    // --8<-- [start:ticks]
    // an MP4 track's timescale of 15360, read from the file
    let base = RunScale::ratio(1, 15_360).unwrap();
    let pts = Ticks::<u64>::new(15_360 * 10 + 512, base);
    assert_eq!(pts.to_string(), "154112·1/15360 s");
    // one form per value: 2002/120000 is 1001/60000
    assert_eq!(
        RunScale::ratio(2002, 120_000).unwrap(),
        RunScale::ratio(1001, 60_000).unwrap()
    );
    // --8<-- [end:ticks]
    let mut buf = [0u8; 32];
    assert_eq!(pts.to_ww_bytes(&mut buf).unwrap().len(), 17);
}

#[test]
fn time_points() {
    // --8<-- [start:steps]
    use ww_si::{TimePoint, TimeStep, origins::DeviceMicros};
    let t0 = DeviceMicros::from_raw(4_294_967_000u32);
    let dt = TimeStep::<DeviceMicros<u32>>::new(40);
    // the times of 32 samples at 40 µs, the first taken at t0, wrapping past 2³² µs
    let times: Vec<DeviceMicros<u32>> = t0.steps(dt).take(32).collect();
    assert_eq!(times[8].raw(), 24);
    // --8<-- [end:steps]
}

#[test]
fn unwrapping() {
    // --8<-- [start:unwrapper]
    use ww_si::{TimeUnwrapper, origins::DeviceMicros};
    // the device's clock read in full once, as the host connects
    let now = DeviceMicros::<u64>::from_raw(5_000_000_123);
    let mut unwrapper = TimeUnwrapper::<DeviceMicros<u32>>::new(now);
    // a stream item holds only the low 32 bits
    let full = unwrapper
        .unwrap(DeviceMicros::from_raw(705_032_827))
        .unwrap();
    assert_eq!(full, now);
    // --8<-- [end:unwrapper]
}

#[test]
fn coded() {
    // --8<-- [start:mu_law]
    use ww_si::codec::{Coded, MuLaw, MuLawSingleZero};
    use ww_si::prefix::Pow2;
    use ww_si::units::Ratio;
    use ww_si::{Fixed, Rounding};
    type Voice = Coded<MuLaw, Fixed<Ratio, Pow2<-13>, i16>, u8>;
    // a byte is the code: 0x80 is the sample 8031
    assert_eq!(Voice::from_raw(0x80).get().get(), 8031);
    // a value goes into the nearest code the rounding names
    let sample = Fixed::<Ratio, Pow2<-13>, i16>::new(31);
    let code = Voice::try_new(sample, Rounding::NearestEven).unwrap();
    assert_eq!(code.get().get(), 30);
    // a spare code is refused
    let spare = Coded::<MuLawSingleZero>::try_from_raw(0x7F).unwrap_err();
    assert_eq!(
        spare.to_string(),
        "127 is a spare code of MuLawSingleZero, no value"
    );
    // --8<-- [end:mu_law]
}

#[test]
fn gaussian() {
    // --8<-- [start:systems]
    use ww_si::exact_units::constants::Codata2022;
    use ww_si::prefix::{Micro, Milli};
    use ww_si::systems::Si;
    use ww_si::systems::gaussian::Gauss;
    use ww_si::units::Tesla;
    use ww_si::{Fixed, Rounding};
    // a magnetometer in mG: a unit of Gaussian, not of SI
    let field: Fixed<Gauss, Milli, i16> = Fixed::new(500);
    assert_eq!(field.to_string(), "500 mG");
    // into SI only through `to_system`; the factor holds π and the measured constant μ₀, so a conversion names the
    // set of constants and rounds: 500 mG is 50 µT
    let si = field.to_system::<Si>();
    let microtesla =
        si.convert_rounded_with::<Codata2022, Tesla, Micro, i32>(Rounding::NearestEven);
    assert_eq!(microtesla.map(Fixed::get), Some(50));
    // --8<-- [end:systems]
}
