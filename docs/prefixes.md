---
level: advanced
---

# Prefixes

A [[prefix]] is the scale a quantity's number is in. A [[Fixed]] has the same choice, as a type: its [[step]].

## The kinds of prefix

| Kind        | Range                    | Written    |
|-------------|--------------------------|------------|
| SI prefixes | `Quecto` to `Quetta`     | 10⁻³⁰..10³⁰ |
| binary      | `Kibi` to `Tebi`         | 2¹⁰..2⁴⁰    |
| `Pow10`     | a power of ten without a name | 10⁻⁴ |
| `Pow2`      | a Q format               | 2⁻¹⁵        |
| `FullScale` | a full-scale fraction    | 1/65535     |

The last three have one small parameter each. So a quantity holds the values of the `Fixed` scales firmware uses most, exactly. A family never holds a named prefix's scale: `Pow10(-3)` is refused, since it is `Milli`. Equal scales are therefore equal [[prefixes|prefix]]. Other exact scales, such as π/2¹⁵ or 1/5, are no `Prefix`: such a value is an [`AnyQuantity`](runtime_units.md).

## On the wire

--8<-- "docs/generated/ww_si/prefixes.md"

The most used [[prefixes|prefix]] (`Unit`, `Milli`, `Micro`, `Nano`, `Pico`, `Kilo`, `Mega`, `Giga`) take one nibble. The other named ones take a byte. The three families take one more byte for their parameter, so a scale takes two bytes at most. In memory a `Prefix` is four bytes, on a host and on Cortex-M0, M4F and M33 alike, and a `Volt` twelve.

## Reading a prefix

```rust
--8<-- "ww_si/tests/book_depth_quantity.rs:prefix_methods"
```

`pow10()` is the power of ten. `magnitude()` is the exact scale, and `from_magnitude` finds the prefix of an exact scale. `symbol()` is the symbol of a named [[prefix]] (`m`, `µ`, `k`, `Ki`). Arithmetic across two decimal prefixes stays on powers of ten. Only a binary prefix or a family goes through a `Magnitude`.

## Kinds from a newer version

A newer version may add kinds of scale. Each one is a tag only, with its numbers packed into the tag. An older reader gets it as `Prefix::Unknown(tag)`, a catch-all variant for future [[discriminants|discriminant]]. It skips the value and reads the rest of the message.

Nothing converts, adds or compares such a value except with one of the same scale, and `{}` shows `·<scale N>`. See [the derive reference](../serdes/derive_reference.md#no_future_version-future_version-name-enums-only).
