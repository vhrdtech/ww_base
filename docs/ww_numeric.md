---
level: advanced
---

# ww_numeric

`ww_numeric` holds a number of any type in one value, `NumericValue`. It is the storage of every [`ww_si`](ww_si.md) quantity. So the API fixes the unit, and each device picks the number type, such as a `u16` of mV or an `f32` of V.

`NumericBaseType` and `NumericAnyType` describe a number type without a value, for capabilities and [[introspection]].

## Number types as features

`NumericValue` is as big as its biggest variant: 32 bytes on a 64-bit PC with `u128` in it, and 24 on a Cortex-M. Each variant except `U8` is behind a cargo feature of its name, so firmware enables only what it uses:

```toml
# host: std enables every number type
ww_numeric = "0.3"
# firmware: 8 bytes per value, no 64 or 128-bit code
ww_numeric = { version = "0.3", default-features = false, features = ["u16", "f32"] }
```

The features are `nibble`, `u16`, `u32`, `unib32`, `u64`, `i32`, `f32`, `un`, `in`, `u128`, `i8`, `i16`, `i64`, `i128`, `f64`, `uvlq32`, `uvlq64`, `inib32` and `all`. `ww_si` has the same ones and passes them on.

The [[wire format]] is the same for every set. A value of a type that is not enabled is read as `Error::EnumVariantDisabled`. See [`#[cfg(..)]` on enum variants](../serdes/derive_reference.md#cfg-on-enum-variants).

## Variable-length numbers

For values that are usually small but have no useful bound, such as counters, lengths and timestamps in `ww_si::Second`, some variants grow with the value:

| Variant          | Encoding                                           |
|------------------|----------------------------------------------------|
| `UNib32(UNib32)` | nibbles, 3 bits each, right after the discriminant |
| `INib32(INib32)` | the same, zigzag over `UNib32`                     |
| `UVlq32(UVlq32)` | bytes, 7 bits each, big endian                     |
| `UVlq64(UVlq64)` | the same, up to 10 bytes                           |

The bytes below include the [[discriminant]]. `UVlq32` and `UVlq64` have discriminants 16 and 17, which take two nibbles.

--8<-- "docs/generated/ww_numeric/variable_length.md"

A `U16` takes 3 bytes for any value. The variable-length forms win while numbers stay small, and lose a byte or two on a large one.

For exact arithmetic across these types, see [exact integers](numeric_integers.md).
