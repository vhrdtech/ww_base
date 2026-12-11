//! One walk over a unit tree ([exact_units::tree]), and a quantity's `Display` on top of it: written once for a typed
//! [Quantity](crate::Quantity), an [AnyQuantity](crate::AnyQuantity) and a client's own unit model
//! (`wire_weaver_client`'s `DynUnit`), so a unit known at run time or only from introspection data is shown exactly
//! like the same unit known from a type.
//!
//! ```
//! use ww_si::tree::{self, Node, Tree};
//! use ww_si::Prefix;
//! use ww_si::ww_numeric::NumericValue;
//!
//! /// A unit as some client keeps it: names it only knows, and quotients of them.
//! enum MyUnit {
//!     Name(&'static str),
//!     Per(Box<MyUnit>, Box<MyUnit>),
//! }
//!
//! impl<'a> Tree<'a> for &'a MyUnit {
//!     fn node(&self) -> Option<Node<'a, Self>> {
//!         Some(match *self {
//!             MyUnit::Name(n) => Node::Named { crate_name: None, name: n, symbol: n, names: None, dim: None, scale: None },
//!             MyUnit::Per(a, b) => Node::Div(&**a, &**b),
//!         })
//!     }
//! }
//!
//! let u = MyUnit::Per(Box::new(MyUnit::Name("rpm")), Box::new(MyUnit::Name("s")));
//! assert_eq!(tree::symbol(&&u).to_string(), "rpm/s");
//! let v = NumericValue::U8(12);
//! assert_eq!(tree::quantity(Prefix::Kilo, &v, &&u).to_string(), "12 k(rpm/s)");
//! ```

pub use exact_units::tree::*;

use crate::Prefix;
use core::fmt;
use ww_numeric::NumericValue;

/// A quantity as `Display` writes it: `3300 mV`, the number as stored with its prefix; `{:#}` writes it in the unit
/// itself, `3.3 V`. The text of a typed [Quantity](crate::Quantity) of the same unit. A unit that takes no such
/// prefix ([prefix_allowed]: `°`, `min`) has its value written in the unit itself by both, exactly for an integer
/// in a power of ten, as `Fixed` writes it: 9000 centidegrees is `90 °`, not `9000 c°`.
pub fn quantity<'a, 't, E: Tree<'t>>(
    prefix: Prefix,
    value: &'a NumericValue,
    unit: &'a E,
) -> impl fmt::Display + 'a {
    struct Q<'a, E>(Prefix, &'a NumericValue, &'a E);
    impl<'t, E: Tree<'t>> fmt::Display for Q<'_, E> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            let Q(prefix, value, unit) = *self;
            let in_unit = refuses(prefix, unit);
            if in_unit && let (Some(x), Some(e)) = (value.to_i128(), prefix.pow10()) {
                write_decimal(x, e, f)?;
                return write_unit(Prefix::Unit, unit, f);
            }
            if f.alternate() || in_unit {
                match *value {
                    #[cfg(feature = "f32")]
                    NumericValue::F32(x) => write!(f, "{}", prefix.scale_f32(x))?,
                    _ => write!(f, "{}", prefix.scale_f64(value.to_f64()))?,
                }
                write_unit(Prefix::Unit, unit, f)
            } else {
                write_number(value, f)?;
                write_unit(prefix, unit, f)
            }
        }
    }
    Q(prefix, value, unit)
}

/// Whether `unit` takes no `prefix`, so its value is written in the unit itself, as `Fixed` decides it: a prefix with
/// a name ([Prefix::is_named]; a factor such as `·10⁻⁴` or `·2⁻¹⁵` is written as it is) that the unit's names don't
/// allow ([prefix_allowed]). A unit known by its symbol only says nothing about its prefixes and keeps the prefix.
fn refuses<'t, E: Tree<'t>>(prefix: Prefix, unit: &E) -> bool {
    let symbol_only = matches!(unit.node(), Some(Node::Named { names: None, .. }));
    prefix.is_named() && !symbol_only && !prefix_allowed(prefix, unit)
}

/// `x`·10^`e` exactly: `90` for 9000·10⁻², `-12.34`, `0.005`, `3000`; an `e` past `i128` is written as the power.
fn write_decimal(x: i128, e: i8, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    if e >= 0 {
        return match 10i128
            .checked_pow(e.unsigned_abs().into())
            .and_then(|p| x.checked_mul(p))
        {
            Some(x) => write!(f, "{x}"),
            None => write!(f, "{x}e{e}"),
        };
    }
    let Some(p) = 10i128.checked_pow(e.unsigned_abs().into()) else {
        return write!(f, "{x}e{e}");
    };
    let (int, mut frac) = ((x / p).unsigned_abs(), (x % p).unsigned_abs());
    if x < 0 {
        f.write_str("-")?;
    }
    write!(f, "{int}")?;
    if frac == 0 {
        return Ok(());
    }
    let mut digits = usize::from(e.unsigned_abs());
    while frac % 10 == 0 {
        frac /= 10;
        digits = digits.saturating_sub(1);
    }
    write!(f, ".{frac:0digits$}")
}

/// The number as stored: integers exactly, `f32` as `f32` (3.3, not 3.299999952316284).
pub(crate) fn write_number(value: &NumericValue, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match *value {
        #[cfg(feature = "f32")]
        NumericValue::F32(x) => write!(f, "{x}"),
        #[cfg(feature = "f64")]
        NumericValue::F64(x) => write!(f, "{x}"),
        value => match value.to_integer() {
            Some(x) => write!(f, "{x}"),
            // UN / IN
            None => write!(f, "{}", value.to_f64()),
        },
    }
}
