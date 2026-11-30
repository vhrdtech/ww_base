---
level: advanced
---

# How a Quantity is built

A [quantity](quantity.md) is a number whose [[prefix]] and number type the device picks while it runs. The unit stays in the type. This page shows the one struct behind every quantity, and how a value moves between [[Fixed]], `Quantity` and `AnyQuantity`.

## One struct, one marker per unit

Every quantity is the same generic struct. The unit `U` is a zero-size [[unit marker]] type in `ww_si::units`:

```rust
--8<-- "ww_si/src/lib.rs:quantity_struct"
```

`U` takes no bits on the wire and no bytes in RAM. `B` is the allowed range, its [[bounds]], described on [Bounds](bounds.md). APIs and code write the aliases, such as `Volt` for `Quantity<units::Volt>`: `property!(ro vbus: Volt)` or `Timed<Ampere>`. So `Hertz::kilo(400u32)` works the same way as `Volt::milli(3300u16)`.

## What a unit marker knows

A [[unit marker]] knows its unit through the `Unit` trait:

- its [[dimension]], explained on [Dimensions](dimensions.md);
- its name and symbol;
- how a value converts into coherent SI: none needed, a power of ten, a factor, or a factor and an offset for °C.

`Volt::unit()` returns the unit. `ww_si::units::by_name` finds it by the name of its [[unit marker]], which is what a [[client]] that only sees [[introspection]] data uses:

```rust
--8<-- "ww_si/tests/book_depth_quantity.rs:marker"
```

## Moving between Fixed, Quantity and AnyQuantity

The units are one system in all three types: the [[unit markers|unit marker]] of `ww_si::units`, from [`exact_units`](exact_units.md), with real [[dimensions|dimension]]. A value only converts into a unit of the same dimension. `Byte`, `Sample` and `Ratio` each have a dimension of their own, so they never convert into each other.

| You have        | You want        | Call                          | Fails when                                |
|-----------------|-----------------|-------------------------------|-------------------------------------------|
| `Fixed`         | `Quantity`      | `Quantity::try_from_fixed`    | the scale is no [[prefix]]                |
| `Fixed`         | `AnyQuantity`   | `AnyQuantityOwned::from_fixed` | never: the scale moves into the unit     |
| `Quantity`      | `Fixed`         | `to_fixed`                    | not exact, too big, or out of bounds      |
| `Quantity`      | `AnyQuantity`   | `AnyQuantity::from`           | never                                     |
| `AnyQuantity`   | `Quantity`      | `to_quantity`                 | the unit is another one                   |

```rust
--8<-- "ww_si/tests/book_depth_quantity.rs:from_fixed"
```

`Quantity::from_fixed` is the infallible form for the decimal [[prefixes]].

## Scales without an SI name

A scale that has no SI name, such as 1/65535 or a Q format's 2⁻¹⁵, is still a [[prefix]] ([Prefixes](prefixes.md) lists the kinds). Any other scale, such as π/2¹⁵ or 1/5, is refused with `UnknownScale`. `AnyQuantity` holds those exactly, by moving the scale into the unit:

```rust
--8<-- "ww_si/tests/book_depth_quantity.rs:odd_scales"
```

```rust
--8<-- "ww_si/tests/book_depth_quantity.rs:any"
```

Adding, comparing and converting give the same result, or the same refusal, for a `Fixed` and the `Quantity` it converts to. A randomized test runs both sides over every scale ([`ww_si/tests/parity.rs`]). [Units known only at run time](runtime_units.md) explains `AnyQuantity`.
