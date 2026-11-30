---
level: advanced
---

# Run-time scales

A `Fixed`'s scale is a type. Some scales are known only once the device runs, yet are exact. One is a video [[stream]]'s time base: H.264's `num_units_in_tick ÷ time_scale`, or an MP4 timescale. Others are a JPEG quantization [[step]] and an HRD rate of 2^(6 + bit_rate_scale) bit/s.

`ww_si::Scaled<U, T>` is a number `T` at such a scale, with the unit `U` still in the type. `Ticks<T>` is `Scaled<Second, T>`.

## A track's time base

```rust
--8<-- "ww_si/tests/book_depth_runtime.rs:ticks"
```

The timescale of 15360 is read from the file, so it can't be a type. The value prints as its number, a `·`, the scale and the unit.

## One form per value

A `RunScale` is `num / den · 2^pow2`:

| Part   | Is                                      |
|--------|-----------------------------------------|
| `num`  | an odd `u32`, coprime with `den`       |
| `den`  | an odd `u32`                            |
| `pow2` | an `i8` within ±127                     |

So a value has one form. `RunScale::ratio(2002, 120_000)` is `RunScale::ratio(1001, 60_000)`, which is `(1001, 1875, -5)`.

## On the wire

A `RunScale` is `num` and `den` as `u32` and `pow2` as `i8`, in `final_structure`: 9 bytes. A form that isn't the canonical one doesn't decode, so a value has one encoding.

A `Scaled` is its number, then its `RunScale`. The `Ticks<u64>` above is 17 bytes, as the `stdlib.si.ticks` case of the [conformance corpus](../serdes/conformance.md) holds.

## In the model and in tools

In the API model both are the derived structs, and the unit of a `Scaled` is its first type argument. `ww`, Python and the [[dynamic client]] read and write a `Scaled` as the struct `{ value, scale: { num, den, pow2 } }` for now.

They don't run the canonical-form check, which is Rust code the model can't carry. The device refuses a non-canonical scale they send.

A scale that lives in another field or register is a different case: a SunSpec `*_SF`, a BLE format descriptor's exponent. The [[standard library]]'s tracker has it as STD-77.
