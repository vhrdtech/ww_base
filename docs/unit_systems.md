---
level: advanced
---

# Systems of units, serde and features

`ww_si` turns on what a crate needs through cargo features. This page covers the larger ones: other systems of units, serde, the unit groups and building without the [[wire format]]. The next page, [Features of ww_si](ww_si_features.md), lists every feature.

## Other systems of units

Beside SI there are two systems of units behind `ww_si`'s feature `systems`, which is on with `std`:

| System   | Based on              | Units                                                      |
|----------|-----------------------|------------------------------------------------------------|
| Gaussian | cm, g, s              | the gauss, oersted, statcoulomb, erg, dyne                 |
| Natural  | ħ = c = 1             | the electronvolt, for energy, mass and inverse length      |

Their units go into an API like any other. `Fixed<Gauss, Milli, i16>` is a magnetometer in mG.

## Crossing into SI

Values of two systems never add or convert by accident. A value crosses into SI only by `Fixed::to_system::<Si>()`, then a conversion into a unit of SI with a factor `exact_units` knows.

```rust
--8<-- "ww_si/tests/book_depth_runtime.rs:systems"
```

The Gaussian factor holds π and μ₀, a measured value. So the conversion names the set of measured values, here `Codata2022`, and a rounding.

See the book's [Systems](https://exact.vhrd.tech/maths/systems/) and, for how the model tells [[physical quantities]] apart, [Physical quantities and systems of units](quantities_in_the_model.md).

## serde

With the feature `serde` the numbers are `Serialize` and `Deserialize`, `no_std` and without alloc (STD-94). The rule is the wire's: each value is the number it stores. A field marked `with_unit` is text in its unit, such as `"1.5 ms"`.

See the book's [serde: configs and other formats](https://exact.vhrd.tech/wire/shrink_wrap/#serde-configs-and-other-formats).

## The unit groups

The [[unit markers]] are grouped by cargo feature. Each has its own [[dimension]], symbol and exact scale, and `Per`, `Times` and `Sqrt` build the rest. See the book's [Units and dimensions](https://exact.vhrd.tech/start/units/), and [the feature table](ww_si_features.md).

## Without the wire format

The [[wire format]] is the feature `shrink_wrap`, on by default through `ww_si`. Without it `exact_units` has no dependencies and its types are plain Rust: a `Dim`'s exponents are halves in an `i8`.

Code that only checks units at compile time builds without the wire format. The bytes are the same whichever crate turns it on.
