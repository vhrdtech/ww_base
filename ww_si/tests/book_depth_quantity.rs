//! The examples of the Advanced pages on `Quantity` (`docs/quantity_type.md`, `quantity_reference.md`,
//! `conversions.md`, `unit_algebra.md`, `dimensions.md` and `prefixes.md`): the code the pages include and the output a
//! reader sees, in golden files (`docs/generated/ww_si/`).
#![cfg(feature = "std")]

use shrink_wrap::prelude::*;
use std::fmt::Write as _;
use ww_si::exact_units::{FullScaleBits, Pow2Exp, Pow10Exp};
use ww_si::prefix::{FullScaleMax, Milli, Pow2 as Pow2Ty, Rational};
use ww_si::units::{
    self, AngularVelocity, Byte, Per, Sample, Second as SecondUnit, Sqrt, Times, Torque,
};
use ww_si::{
    Ampere, AnyQuantity, AnyQuantityOwned, Fixed, Gram, Hertz, Magnitude, MarkerId, Overflow,
    Prefix, Quantity, Ratio, Rounding, Second, Unbounded, Unit, Volt,
};

/// A prefix of a scale without an SI name, as the tables show it.
fn pow10(exp: i8) -> Prefix {
    Prefix::Pow10(Pow10Exp::new(exp).unwrap())
}

fn pow2(exp: i8) -> Prefix {
    Prefix::Pow2(Pow2Exp::new(exp).unwrap())
}

fn full_scale(bits: u8) -> Prefix {
    Prefix::FullScale(FullScaleBits::new(bits).unwrap())
}

/// A markdown table row of `cells`.
fn row(out: &mut String, cells: &[&str]) {
    writeln!(out, "| {} |", cells.join(" | ")).unwrap();
}

fn hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<Vec<_>>()
        .join(" ")
}

fn bytes_of<T: SerializeShrinkWrap>(value: T) -> String {
    let mut buf = [0u8; 64];
    format!("`{}`", hex(value.to_ww_bytes(&mut buf).unwrap()))
}

#[test]
fn unit_markers() {
    // --8<-- [start:marker]
    // the marker of an alias, and a unit found by the marker's name, as a client without the type does
    let volt = Volt::unit();
    assert_eq!(
        ww_si::units::by_name("Volt").map(|u| u.symbol().to_string()),
        Some("V".to_string())
    );
    assert_eq!(volt.symbol().to_string(), "V");
    assert_eq!(volt.name().to_string(), "Volt");
    // --8<-- [end:marker]
}

#[test]
fn fixed_and_quantity() {
    // --8<-- [start:from_fixed]
    // a Fixed becomes a Quantity with its scale as the prefix and its number as it is
    let rail: Fixed<units::Volt, Milli, u16> = Fixed::new(3300);
    let q = Quantity::try_from_fixed(rail).unwrap();
    assert_eq!(q, Volt::milli(3300u16));
    // and back, if the value is exact in the scale, fits the number type and is within the bounds
    assert_eq!(q.to_fixed::<Milli, u16, Unbounded>(), Some(rail));
    assert_eq!(q.to_fixed::<ww_si::prefix::One, u16, Unbounded>(), None);
    // --8<-- [end:from_fixed]
    // --8<-- [start:odd_scales]
    // 1/65535 and 2⁻¹⁵ have no SI name, a Prefix still holds them
    let duty: Fixed<units::Ratio, FullScaleMax<ww_si::prefix::One, 16>, u16> = Fixed::new(32768);
    assert_eq!(
        Quantity::try_from_fixed(duty).unwrap().to_string(),
        "32768·1/65535"
    );
    let q15: Fixed<units::Second, Pow2Ty<-15>, u16> = Fixed::new(32768);
    assert_eq!(
        Quantity::try_from_fixed(q15).unwrap().to_string(),
        "32768·2⁻¹⁵ s"
    );
    // 33/10 over 4096 steps is no Prefix: AnyQuantity moves the scale into the unit
    let adc: Fixed<units::Volt, ww_si::prefix::FullScale<Rational<33, 10>, 12>, u16> =
        Fixed::new(3);
    assert!(Quantity::try_from_fixed(adc).is_err());
    let any = AnyQuantityOwned::from_fixed(adc);
    assert_eq!(any.to_f64(), 3.0);
    // --8<-- [end:odd_scales]
    // --8<-- [start:any]
    // into an AnyQuantity the unit goes into the value, and out again where the unit matches
    let any = AnyQuantity::from(Volt::milli(3300u16));
    assert_eq!(any.to_quantity::<units::Volt>(), Some(Volt::milli(3300u16)));
    assert_eq!(any.to_quantity::<units::Ampere>(), None);
    // --8<-- [end:any]
}

#[test]
fn constructors() {
    // --8<-- [start:constructors]
    assert_eq!(Volt::base(3u8).to_string(), "3 V");
    assert_eq!(Second::micro(100u32).to_string(), "100 µs");
    assert_eq!(Hertz::kilo(400u32).to_string(), "400 kHz");
    // mass is in grams, so a prefix works on it as on any unit
    assert_eq!(Gram::kilo(5u8).to_string(), "5 kg");
    assert_eq!(Volt::new(Prefix::Milli, 3300u16), Volt::milli(3300u16));
    assert_eq!(Ratio::percent(50u8), Ratio::base(0.5f32));
    // --8<-- [end:constructors]
    // --8<-- [start:quantize]
    use ww_si::ww_numeric::NumericBaseType;
    // a float computed by a device, put into the representation the API documents: mA in an i32
    let measured = Ampere::quantize(0.1523, Prefix::Milli, NumericBaseType::I32);
    assert_eq!(measured, Ampere::milli(152i32));
    // a value beyond the storage saturates
    let clipped = Ampere::quantize(1e9, Prefix::Milli, NumericBaseType::I16);
    assert_eq!(clipped, Ampere::milli(i16::MAX));
    // --8<-- [end:quantize]
}

#[test]
fn book_output_quantity_bytes() {
    let mut out = String::new();
    row(&mut out, &["Value", "Bytes"]);
    row(&mut out, &["---", "---"]);
    row(
        &mut out,
        &["`Volt::milli(3300u16)`", &bytes_of(Volt::milli(3300u16))],
    );
    row(
        &mut out,
        &[
            "`Ampere::micro(-152000i32)`",
            &bytes_of(Ampere::micro(-152000i32)),
        ],
    );
    row(
        &mut out,
        &["`Volt::from_f32(3.3)`", &bytes_of(Volt::from_f32(3.3))],
    );
    book_outputs::check("ww_si/quantity_bytes.md", &out);
}

#[test]
fn converting() {
    // --8<-- [start:floats]
    let v = Volt::from_f32(3.3);
    assert!((v.to_f64_in(Prefix::Milli) - 3300.0).abs() < 0.001);
    // coherent SI through the unit's scale: 5 g is 0.005 kg
    assert!((Gram::base(5u8).to_si_f64() - 0.005).abs() < 1e-12);
    // --8<-- [end:floats]
    // --8<-- [start:to_in]
    // integers are exact; the call says how to round and what to do on overflow
    let t = Second::milli(5u16);
    let us = t.to_in::<u32>(Prefix::Micro, Rounding::Truncate, Overflow::Checked);
    assert_eq!(us, Some(5000));
    let volts =
        Volt::milli(3999u16).to_in::<u32>(Prefix::Unit, Rounding::NearestEven, Overflow::Checked);
    assert_eq!(volts, Some(4));
    // 70 000 µs doesn't fit a u16: Checked refuses it, Saturate keeps the largest value
    let big = Second::milli(70u32);
    assert_eq!(
        big.to_in::<u16>(Prefix::Micro, Rounding::Truncate, Overflow::Checked),
        None
    );
    assert_eq!(
        big.to_in::<u16>(Prefix::Micro, Rounding::Truncate, Overflow::Saturate),
        Some(u16::MAX)
    );
    // --8<-- [end:to_in]
    // --8<-- [start:rescale]
    assert_eq!(
        Volt::milli(3000u16).rescaled_exact(Prefix::Unit),
        Some(Volt::base(3u16))
    );
    assert_eq!(Volt::milli(3300u16).rescaled_exact(Prefix::Unit), None);
    // 3300 mV in µV doesn't fit the u16 the value is stored in
    assert_eq!(Volt::milli(3300u16).rescaled_exact(Prefix::Micro), None);
    // `same_repr` is the cheap "did it change since I sent it"
    assert!(!Volt::milli(1000u16).same_repr(&Volt::base(1u16)));
    assert!(Volt::milli(1000u16) == Volt::base(1u8));
    // --8<-- [end:rescale]
}

#[test]
fn book_output_quantity_display() {
    let mut out = String::new();
    row(&mut out, &["Value", "`{}`", "`{:#}`", "`{:?}`"]);
    row(&mut out, &["---", "---", "---", "---"]);
    macro_rules! shown {
        ($value:expr) => {{
            let v = $value;
            row(
                &mut out,
                &[
                    &format!("`{}`", stringify!($value)),
                    &format!("`{v}`"),
                    &format!("`{v:#}`"),
                    &format!("`{v:?}`"),
                ],
            );
        }};
    }
    shown!(Volt::milli(3300u16));
    shown!(ww_si::Torque::milli(250i32));
    shown!(Gram::kilo(5u8));
    shown!(Ratio::percent(50u8));
    book_outputs::check("ww_si/quantity_display.md", &out);
}

#[test]
fn algebra() {
    // --8<-- [start:algebra]
    use ww_si::{Torque, Watt};
    // `*` and `/` between units give the unit of the result
    let power: Watt = Volt::milli(3300u16) * Ampere::milli(500u16);
    let mechanical: Watt = Torque::base(2u8) * ww_si::AngularVelocity::base(100u8);
    let current: Ampere = power / Volt::base(3.3f32);
    // a ratio keeps the unit
    let applied: Volt = Volt::base(48u8) * Ratio::percent(50u8);
    assert_eq!(applied, Volt::base(24u8));
    assert!((power.to_f64() - 1.65).abs() < 1e-6);
    assert_eq!(mechanical, Watt::base(200u8));
    assert!((current.to_f64() - 0.5).abs() < 1e-6);
    // --8<-- [end:algebra]
}

#[test]
fn exact_arithmetic() {
    // --8<-- [start:exact]
    // the result has the finer prefix of the two and the first value's number type
    assert_eq!(
        Second::milli(5u32).checked_add(&Second::micro(40u16)),
        Some(Second::micro(5040u32))
    );
    assert_eq!(
        Second::micro(u32::MAX).checked_add(&Second::micro(1u8)),
        None
    );
    // `wrapping_add` wraps at the width of the storage, like a device's clock
    assert_eq!(
        Second::micro(u32::MAX).wrapping_add(&Second::micro(2u8)),
        Some(Second::micro(1u32))
    );
    // the times of 32 samples at 40 µs, the first taken at `t0`
    let t0 = Second::micro(4_294_967_000u32);
    let times: Vec<Second> = t0.steps(&Second::micro(40u8)).unwrap().take(32).collect();
    assert_eq!(times.len(), 32);
    // --8<-- [end:exact]
}

#[test]
fn dimensions() {
    // --8<-- [start:dims]
    // a counted thing is a base of its own: bytes per sample is not a frequency
    let per_sample = <Per<Byte, Sample> as Unit>::DIM;
    assert_eq!(per_sample.to_string(), "bit·Sample⁻¹");
    let bytes = per_sample.checked_mul(&<Sample as Unit>::DIM).unwrap();
    assert!(bytes.same(<Byte as Unit>::DIM));
    // half exponents write a noise density in V/√Hz
    let density = <Per<units::Volt, Sqrt<units::Hertz>> as Unit>::DIM;
    assert_eq!(density.to_string(), "kg·m²·s⁻⁵ᐟ²·A⁻¹");
    // dropping the radian turns a torque's dimension into a joule's
    let torque = <Torque as Unit>::DIM;
    assert_eq!(torque.strip(MarkerId::RADIAN).to_string(), "kg·m²·s⁻²");
    assert_eq!(<SecondUnit as Unit>::DIM.to_string(), "s");
    // --8<-- [end:dims]
}

#[test]
fn compound_units() {
    // --8<-- [start:compound]
    // Torque = b·ω
    let b = Quantity::<Per<Torque, AngularVelocity>>::from_f32(1.2e-4);
    assert_eq!(b.to_string(), "0.00012 N·m/(rad/s)");
    // Propeller: torque = k·ω·|ω|
    let k = Quantity::<Per<Torque, Times<AngularVelocity, AngularVelocity>>>::base(2u8);
    assert_eq!(k.to_string(), "2 N·m/((rad/s)·(rad/s))");
    // --8<-- [end:compound]
}

// --8<-- [start:own_unit]
ww_si::unit! {
    /// Revolutions per minute: π/30 rad/s
    pub struct Rpm = "rpm", [rad 1, s -1], Exact(1 / 30, pi 1);
}
// --8<-- [end:own_unit]

#[test]
fn own_unit() {
    // --8<-- [start:own_unit_use]
    let speed = Quantity::<Rpm>::base(1500u16);
    assert_eq!(speed.to_string(), "1500 rpm");
    // 1500 rpm in rad/s, through the exact scale π/30
    assert!((speed.to_si_f64() - 157.079_632_679).abs() < 1e-6);
    // --8<-- [end:own_unit_use]
}

#[test]
fn book_output_prefixes() {
    let mut out = String::new();
    row(&mut out, &["Value", "`{}`", "`{:#}`", "Bytes"]);
    row(&mut out, &["---", "---", "---", "---"]);
    macro_rules! shown {
        ($name:expr, $value:expr) => {{
            let v = $value;
            let alternate = if $name.contains("Unknown") {
                String::new()
            } else {
                format!("`{v:#}`")
            };
            row(
                &mut out,
                &[
                    &format!("`{}`", $name),
                    &format!("`{v}`"),
                    &alternate,
                    &bytes_of(v),
                ],
            );
        }};
    }
    shown!("Volt::milli(3300u16)", Volt::milli(3300u16));
    shown!(
        "Quantity::<units::Byte>::new(Prefix::Kibi, 64u32)",
        Quantity::<units::Byte>::new(Prefix::Kibi, 64u32)
    );
    shown!(
        "Second of 12345u32 at Pow10(-4)",
        Second::new(pow10(-4), 12345u32)
    );
    shown!(
        "Second of 32768u32 at Pow2(-15)",
        Second::new(pow2(-15), 32768u32)
    );
    shown!(
        "Ratio of 32768u32 at FullScale(16)",
        Ratio::new(full_scale(16), 32768u32)
    );
    shown!(
        "Ratio of 5u32 at Unknown(1000)",
        Ratio::new(Prefix::Unknown(1000), 5u32)
    );
    book_outputs::check("ww_si/prefixes.md", &out);
}

#[test]
fn prefix_methods() {
    // --8<-- [start:prefix_methods]
    assert_eq!(Prefix::Milli.pow10(), Some(-3));
    assert_eq!(pow10(-4).pow10(), Some(-4));
    assert_eq!(Prefix::Kibi.pow10(), None);
    assert_eq!(Prefix::Milli.symbol(), "m");
    // the exact scale of a prefix, and the prefix of an exact scale
    let milli: Magnitude = Prefix::Milli.magnitude().unwrap();
    assert_eq!(Prefix::from_magnitude(&milli), Some(Prefix::Milli));
    // a scale from a newer version has none
    assert_eq!(Prefix::Unknown(1000).magnitude(), None);
    // --8<-- [end:prefix_methods]
}
