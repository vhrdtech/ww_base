---
level: advanced
---

# Units known only at run time

Some units are not known when the API is written. Examples are an ADC input whose unit comes from configuration, a generic sensor channel, or a calibration that turns volts into bar. For those the unit goes on the wire as a value. A number with such a unit is an `AnyQuantity { prefix, value, unit }`, and the unit is an `SIExpr`.

## A typed quantity as an `AnyQuantity`

A typed quantity turns into an `AnyQuantity`, and back when the unit matches:

```rust
--8<-- "ww_si/tests/book_depth_runtime.rs:any"
```

`{:#}` prints the value without its [[prefix]]: 3.3 V instead of 3300 mV. `to_quantity::<U>()` reads the value through the unit `U`, and gives `None` when it is another unit.

## What an `SIExpr` is

`SIExpr` is the model of the [[unit markers|unit marker]], put on the wire. A leaf is a named unit, in one of two forms:

| Leaf         | Holds                                                                   |
|--------------|-------------------------------------------------------------------------|
| `Def(UnitDef)` | the whole definition: identity, names, [[dimension]], kind, exact scale, provenance |
| `Ref(MarkerId)` | the identity alone: the declaring crate and the marker's name         |

Above the leaves are `Mul`, `Div`, `Pow` and `Sqrt` of other `SIExpr`s, held through `RefBox`, so decoding one reads only its top node.

A [[unit marker]]'s `UnitExpr` maps one to one onto an `SIExpr` with `Def` leaves. `SIExpr::of::<U>()` builds it, and `SIExprOwned::from(&UnitExpr)` does on a host. A `Def` reads alone anywhere, with no table.

## A unit nobody listed

A `Def` is enough for a unit that no table knows. Its [[dimension]] and exact scale let it convert to SI anyway:

```rust
--8<-- "ww_si/tests/book_depth_runtime.rs:own"
```

Two crates' units of one name are two units. `my_api::Rpm` and `fan_api::Rpm` are told apart by their crate.

## What a unit holds

A unit's names (`UnitNames`) travel with its definition: symbol, ASCII form, long names, aliases, UCUM code and [[prefixes]]. Its scale is an exact [[magnitude]], as [Exact magnitudes on the wire](magnitude.md) shows.

`Dim` is on the wire as `DimWire`, in `final_structure`:

1. the seven exponents of s, m, kg, A, K, mol and cd, as a list of `INib32` halves;
2. the distinguished bases, as a sorted list of `BaseExp { base: MarkerId, exp: Exp }`.

`Dim::new` is `const`. At run time `DimOwned::checked_mul`, `checked_div`, `checked_pow` and `checked_sqrt` give `None` when an exponent leaves ±63½ or a root isn't whole halves.

## What it costs

The unit costs bytes on every value. The table below comes from a test, so the counts stay right:

--8<-- "docs/generated/ww_si/unit_bytes.md"

A `Dim` names its system, and a distinguished base such as the radian adds the crate and the name of its [[marker type]]. So `AngularVelocity` takes 39 bytes. The long rows show their size only.

A value whose unit is known when the API is written stays a typed quantity: 3 bytes for 3300 mV. A channel's unit is better sent once, in its description, than with every reading. `ww_adc` has `ChannelInfo::unit: SIExpr<'i>` and plain numbers in its readings. A table can also shorten the unit to a reference: [Units by reference](units_by_reference.md).
