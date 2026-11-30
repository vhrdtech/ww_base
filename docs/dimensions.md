---
level: advanced
---

# Dimensions and your own units

A [[dimension]] is what two units must share to convert. SI has seven base dimensions. `ww_si` adds three kinds of its own, so that the compiler and a [[client]] keep apart what SI alone would call the same.

## Angle

The plane angle (rad) is a base [[dimension]] of its own:

- `AngularVelocity` is rad·s⁻¹ and not `Hertz` (s⁻¹).
- `Torque` is J/rad, written N·m, so `Torque * AngularVelocity = Watt` balances and a torque isn't a joule.
- `Steradian` is rad², and `Lumen` cd·rad².

This departs from SI, where the radian is dimensionless. Hz and rad/s don't convert into each other by themselves, so code goes from one to the other with an explicit 2π. A moment of inertia is kg·m²/rad² (`Per<Torque, AngularAcceleration>`). An arc length r·θ carries rad (`Times<Meter, Radian>`), so it isn't a plain length.

## Information and counted things

- `Bit` is the coherent unit of information. `Nibble`, `Byte`, `Halfword`, `Word` and `Doubleword` are scales of it. Bytes are never a ratio or an angle, and `Per<Byte, Second>` is a data rate, not a frequency.
- `Item`, `Sample`, `Frame`, `Packet`, `Line`, `Row`, `Record`, `Entry`, `Cycle`, `Block`, `Sector`, `Chunk`, `Char` and `Code` count things. Each is a base of its own, so `Per<Sample, Second>` isn't `Hertz`.

`units::Nibble` is this unit, not `shrink_wrap::Nibble`, the 4-bit storage a [[Fixed]] may hold its number in.

## Distinguished bases

Radian, bit, neper and every counted thing are bases beside SI's seven. A base is named by the crate and the [[marker type]] that declare it, so two crates' `Sample` are different bases. A marker type moved to another module of its crate stays the same base. On the wire the bases follow the exponents as a list sorted by crate and name. A list out of order, with a base twice or with an exponent of 0 is refused on decode, so every [[dimension]] has one encoding.

## Square roots

Every exponent of a `Dim`, a [[dimension]] in the model, counts halves, up to ±63½, so V/√Hz is kg·m²·s⁻⁵ᐟ²·A⁻¹. A square root of an odd count of halves is refused, since a fourth root isn't a dimension.

```rust
--8<-- "ww_si/tests/book_depth_quantity.rs:dims"
```

## Compound units

A unit outside the list is written with `Per<A, B>` and `Times<A, B>` of [[unit markers|unit marker]]. They are not normalized: `Per<Meter, Second>` is not `Speed`. It is shown as `m/s` and has the same [[dimension]].

```rust
--8<-- "ww_si/tests/book_depth_quantity.rs:compound"
```

## Your own unit

A crate declares its own unit with `unit!`. The line names the symbol, the [[dimension]] and the exact scale. The macro makes the [[marker type]]:

```rust
--8<-- "ww_si/tests/book_depth_quantity.rs:own_unit"
```

```rust
--8<-- "ww_si/tests/book_depth_quantity.rs:own_unit_use"
```

A line ending in `base` declares a unit and the base it is (`pub struct Bucket = "bucket", base;`). A scaled unit of another unit's base is written `base(Other)`: the decibel is `base(Neper)`. The grammar of the macros is in the book's [Your own units](https://exact.vhrd.tech/units/declare/). [Units in the API model](units_in_the_model.md) shows what a [[client]] learns from them.
