//! The wire hash of a quantity whose prefix is chosen at run time (STD-150): the unit and the bounds count.

use shrink_wrap::wire_hash::WireHash;
use ww_si::origins::DeviceMicros;
use ww_si::units::{Ampere, Volt};
use ww_si::{AnyQuantity, Fixed, Quantity, Range, Timed, prefix::Milli};

fn hash<T: WireHash>() -> u64 {
    T::WIRE_HASH.expect("the type has a hash")
}

#[test]
fn unit_and_bounds_count() {
    let base = hash::<Quantity<Volt>>();
    assert_ne!(base, hash::<Quantity<Ampere>>());
    assert_ne!(base, hash::<Quantity<Volt, Range<0, 5>>>());
    assert_ne!(base, hash::<Fixed<Volt, Milli, u16>>());
}

#[test]
fn types_with_a_unit_or_a_number_known_at_run_time_have_a_hash() {
    assert_ne!(
        hash::<AnyQuantity<'static>>(),
        hash::<ww_si::ww_numeric::NumericAnyType<'static>>()
    );
    let timed = hash::<Timed<Quantity<Volt>>>();
    assert_ne!(timed, hash::<Timed<Quantity<Ampere>>>());
    assert_ne!(timed, hash::<Timed<Quantity<Volt>, DeviceMicros<u64>>>());
}
