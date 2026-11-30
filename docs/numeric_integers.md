---
level: advanced
---

# Exact integers across number types

Two devices of one API may store a value in different number types: a `u32` here, an `i32` there. `NumericValue::to_integer()` turns an integer variant into an `Integer`, so the two compare and add exactly.

## Integer

An `Integer` is a sign and an absolute value. The absolute value is stored in the narrowest unsigned type that holds every number type you enabled:

| Number types enabled          | `Magnitude` |
|-------------------------------|-------------|
| up to 32 bits                 | `u32`       |
| `u64`, `i64` or `uvlq64`      | `u64`       |
| `u128` or `i128`              | `u128`      |

On a firmware with 32-bit numbers this is all `u32` code, where `to_i128()` would bring 128-bit arithmetic.

## Compare, add, convert

```rust
--8<-- "ww_numeric/tests/book_numeric.rs:integer"
```

An `Integer` compares exactly across number types (`Ord`). `checked_add`, `checked_sub` and `checked_mul` give `None` on overflow.

Back into a number type, `NumericBaseType::from_integer` is exact or `None`. `from_integer_saturating` clamps and `from_integer_wrapping` wraps. A float takes the value rounded to its precision.

## Other conversions

| Call                 | Gives                                                       |
|----------------------|-------------------------------------------------------------|
| `From<u16>`, `From<f32>`, `From<UVlq32>`, .. | a `NumericValue`, each behind its type's feature |
| `to_f64()`, `as_f32()` | the value as a float                                      |
| `to_i128()`          | the exact value of an integer variant                       |
| `unsigned_bits()`    | the width an unsigned counter wraps at: `U32` and `UVlq32` give 32 |

The `From` impls let an API take `impl Into<NumericValue>`. Scaling by a [[prefix]] is not here: `ww_si`'s comparisons and conversions take the sign and absolute value from `to_integer()` and scale them with `exact_units`' kernel.
