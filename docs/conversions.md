---
level: advanced
---

# Converting and comparing quantities

A device and a host rarely keep a value in the same form. This page covers reading a [quantity](quantity.md) in another [[prefix]] or number type, comparing two, and printing one.

## Reading a value

| Method                    | Gives                                                        |
|---------------------------|--------------------------------------------------------------|
| `to_f64()`, `to_f32()`    | the value in the unit itself (V, A, Hz, s, °, g)             |
| `to_f64_in(prefix)`       | the value in another prefix                                  |
| `to_si_f64()`             | coherent SI through the unit's scale: 90° is 1.5708 rad      |
| `to_in(prefix, ..)`       | the value as any primitive integer or float, rounded by name |
| `rescaled(prefix, ..)`    | the same value in another prefix, in the same number type    |
| `rescaled_exact(prefix)`  | the same, only if it is exact                                |
| `same_repr(&other)`       | same prefix and the same number in the same type             |

```rust
--8<-- "ww_si/tests/book_depth_quantity.rs:floats"
```

## Integers: the call names the rounding

With integer storage the conversion is exact for any two scales: SI, binary, `Pow10`, `Pow2` or `FullScale`. `to_in` takes the [[prefix]] you want, a `Rounding` and an `Overflow` rule.

| `Rounding`                                   | `Overflow` | Meaning                                   |
|----------------------------------------------|------------|-------------------------------------------|
| `Truncate`, `Floor`, `Ceil`                  | `Checked`  | `None` when the value doesn't fit `T`     |
| `NearestEven`, `NearestAway`, `NearestCeil`  | `Saturate` | the nearest end of `T`                    |
|                                              | `Wrap`     | modulo 2^bits, like a wrapping counter    |

`Wrap` shows what a 32-bit counter of that unit holds, for comparing a timestamp with a device clock.

```rust
--8<-- "ww_si/tests/book_depth_quantity.rs:to_in"
```

## Changing the prefix

`rescaled` rounds and settles overflow as `to_in` does, and also gives `None` for a result outside the [[bounds]]. `rescaled_exact` suits autoranging a value before sending it.

```rust
--8<-- "ww_si/tests/book_depth_quantity.rs:rescale"
```

## Comparing

`PartialEq` and `PartialOrd` compare values across [[prefixes|prefix]] and number types. Two integers compare exactly, even when one is 10⁶⁰ times the other. So do an `f32` and an integer. Two `f32`s at different prefixes compare by the scaled float, and an `F64` (hosts) through `f64`.

## Printing

`Display` writes the number with its [[prefix]], and `{:#}` writes it in the unit itself. `Debug` adds the unit's name and the number type. `defmt::Format` prints like `Display`.

--8<-- "docs/generated/ww_si/quantity_display.md"

`Baud` is a symbol rate, kept apart from `Hertz` so that a tool shows `115200 Bd` and not `115.2 kHz`. `Torque` (N·m) is kept apart from `Joule` the same way. `Ratio` is a plain fraction, for a duty cycle or a probability, and `DeciBel` is the logarithmic one.

## Cost on a microcontroller

The conversions, comparisons and [[bounds]] checks run on the integer kernel of `exact_units`, at the width of the enabled number types. With types up to 32 bits no `f64` or 128-bit code is linked. No float code is linked unless the API turns on `f32`. `f64` is for hosts.

A no-float guard in the WireWeaver repository (`just no-float-guard`) builds a firmware calling each of these operations for Cortex-M0 and M4F, and fails on any such symbol. Compared with conversions through `i128` and `f64`, a Cortex-M0+ image (`opt-level = "z"`) is 14.6 KB smaller and a Cortex-M33 one 9.7 KB. A `FullScale` or binary-[[prefix]] conversion takes about a tenth of their instructions. One between two SI prefixes takes about as many.
