---
level: advanced
---

# Constructors and bytes of a Quantity

This page lists how to make a [quantity](quantity.md), and what it looks like on the wire.

## Constructors

| Constructor                                    | Value                                                   |
|------------------------------------------------|---------------------------------------------------------|
| `new(prefix, value)`                           | any enabled number type: `u16`, `f32`, `UVlq32`, ..     |
| `base`, `milli`, `micro`, `nano`, `pico`       | `Volt::base(3u8)` is 3 V, `Second::micro(100u32)` 100 µs |
| `centi`, `kilo`, `mega`, `giga`                | `Hertz::kilo(400u32)` is 400 kHz                        |
| `from_f32(x)`                                  | `f32` in the unit itself, `const`                       |
| `from_parts(prefix, value)`                    | `const`, for statics and tables                         |
| `quantize(x, prefix, storage)`                 | an `f32` put into the representation an API documents   |
| `Ratio::percent`, `per_mille`, `ppm`           | `Ratio` in `Centi`, `Milli`, `Micro`                    |

Mass is in grams, so a [[prefix]] works on it like on any other unit: 5 kg is `Gram::kilo(5u8)`.

```rust
--8<-- "ww_si/tests/book_depth_quantity.rs:constructors"
```

## Putting a computed value into the API's representation

`quantize` is what a device does with a value it computed as a float. It rounds to the nearest integer and saturates at the storage's range. A float storage takes the value as is. The computation is in `f32`, so a device links no `f64` code.

```rust
--8<-- "ww_si/tests/book_depth_quantity.rs:quantize"
```

## On the wire

A quantity is a struct of its [[prefix]] and its value, declared `final_structure`. The unit takes no bits. Recorded data and `Series` blobs keep their bytes from the first `ww_si`, where each quantity was a struct of its own.

--8<-- "docs/generated/ww_si/quantity_bytes.md"

## In introspection data

In the [[introspection]] data a use of `Volt` is an instance of the generic `Quantity`, with the [[unit marker]] `units::Volt` as its argument. An alias is not a definition of its own. Both are in the `ww_si` [[snapshot]], so a device sends a reference to them, not their definitions.
