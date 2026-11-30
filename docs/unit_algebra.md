---
level: advanced
---

# Unit algebra

`*` and `/` between [quantities](quantity.md) are checked by the compiler. Only the products in the table below build, and the result has the right type. `+` and `-` take two values of the same unit. A `Ratio` keeps the unit, and `* f32` and `/ f32` scale a value.

```rust
--8<-- "ww_si/tests/book_depth_quantity.rs:algebra"
```

`Volt::base(1u8) + Ampere::base(1u8)` doesn't build, and neither does a volt times an angular velocity: the error names the missing `UnitMul` impl.

## The products that build

Each line also reads as `C / A` and `C / B`, and the factors may swap.

| `A * B = C`                           |                                     |
|---------------------------------------|-------------------------------------|
| `Volt * Ampere = Watt`                | `Torque * AngularVelocity = Watt`   |
| `Ampere * Ohm = Volt`                 | `Watt * Second = Joule`             |
| `Ampere * Second = Coulomb`           | `Farad * Volt = Coulomb`            |
| `Volt * Second = Weber`               | `Henry * Ampere = Weber`            |
| `AngularVelocity * Second = Radian`   | `Speed * Second = Meter`            |
| `Acceleration * Second = Speed`       | `Gram * Acceleration = Newton`      |
| `Newton * Meter = Joule`              | `Hertz * Second = Ratio`            |
| `HertzPerSecond * Second = Hertz`     |                                     |

`ww_si` checks every line against the SI exponents when it compiles, so the table can't be wrong. A unit with an offset scale, such as °C, can't be in it. `Newton * Meter` is a `Joule` (work); a torque comes from `Torque` values.

The numbers are computed in `f32` through each unit's scale, in `f64` where an operand is stored as `F64`. The result is stored as `F32` or `F64` without a [[prefix]]. So operators suit hosts and chips with a floating-point unit, and the wire form stays the device's choice through `quantize`. The operators need the `f32` feature.

## Exact integer arithmetic

Timestamps and durations need integers that never round. These methods keep integer storage:

| Method                    | Result                                                                          |
|---------------------------|---------------------------------------------------------------------------------|
| `a.checked_add(&b)`       | `a + b` in the finer [[prefix]] of the two, in `a`'s number type                |
| `a.checked_sub(&b)`       | `a - b`, the same way                                                           |
| `a.checked_mul_int(n)`    | `a * n`, in `a`'s prefix and number type                                        |
| `a.wrapping_add(&b)`      | `a + b` in `a`'s prefix and number type, wrapping at its width                  |
| `a.wrapping_sub(&b)`      | `a - b`, the same way                                                           |
| `t0.steps(&dt)`           | `t0`, `t0 + dt`, `t0 + 2·dt`, .. without end, as `wrapping_add` computes them   |

The `checked_` methods give `None` when the result doesn't fit. All of them give `None` for floats, which use the operators. The `wrapping_` methods and `steps` also give `None` when `b` is not a whole number of `a`'s [[prefix]]: 40 µs added to a time in ms.

```rust
--8<-- "ww_si/tests/book_depth_quantity.rs:exact"
```

A batched [[stream]]'s generated `<name>_push_many` stamps a block of samples the same way, on the [time point](time_points.md#which-time-point) of its [[Timed]] items.

## Gains, resistances and other quantities

The unit's [[physical quantity]] keeps a voltage gain from converting into a duty cycle, and a width from converting into a height. The compiler and the [[evolution checker]] both enforce it. The `exact_units` book explains [Quantities](https://exact.vhrd.tech/maths/quantities/), and [Quantities in the model](quantities_in_the_model.md) the model side. A ratio's quantity picks the dB formula of a gain, 20·lg or 10·lg: [Decibels](https://exact.vhrd.tech/levels/decibels/). Multiplying or dividing two `Fixed` values gives the exact result as a type, with checked, saturating and wrapping forms: [Products and requantization](https://exact.vhrd.tech/fixed_point/products/).
