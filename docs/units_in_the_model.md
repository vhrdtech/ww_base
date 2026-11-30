---
level: advanced
---

# Units in the API model

The Basic part used units in an API: [`Fixed`](exact_units.md), [`Quantity`](quantity.md) and [`Point`](points.md). This chapter shows what lies under them, starting with what a device tells a host about its units.

Every [[marker type]] an API uses, such as a [[unit marker]] or a scale's, carries its definition in the API model a device sends. It holds identity, names, [[dimension]] and exact factor. So a [[client]] learns the units of any crate without a table of its own. It compares two units by what they are, not by how they are written.

## Declaring marker types

A crate declares its own [[markers|marker type]] with `unit!`, `scale!`, [`origin!`](origins_in_the_model.md) and `quantity!`. They come from `exact_units`, re-exported by `ww_si`:

```rust
--8<-- "@book/tests/quantities_api/src/lib.rs:own_units"
```

WireWeaver's walker reads the same lines from source, so the compiler and the model agree. A marker type with a hand-written `impl Unit` still compiles. The walker refuses an API that uses it, since a [[client]] wouldn't know the unit. The grammar of the macros is in the book's [Your own units](https://exact.vhrd.tech/units/declare/).

## What the model holds

The definition of a [[marker type]] is a `ww_self::MarkerDef`, one variant per kind of marker type:

| Variant                                    | For                                                            |
|--------------------------------------------|----------------------------------------------------------------|
| `Unit`, `Base`                             | a named unit; a unit that is a distinguished base (`rad`, `bit`) |
| `Scale`                                    | a named scale: `prefix::Milli`, a crate's own                  |
| `Per`, `Times`, `Sqrt`                     | the unit combinators                                           |
| `Pow10`, `Pow2`, `Rational`, `FullScale`, `FullScaleMax` | generic scales, whose const arguments say the value |
| `Product`, `Quotient`                      | the scale of `Fixed * Fixed` and `Fixed / Fixed`               |
| `Unbounded`, `Range`, `RangeU64`, `RangeDec` | the [[bounds]] of a `Fixed`; each refuses NaN                |
| `MaybeNan`, `Finite`                       | a float that may hold NaN; one that is never ±∞ nor NaN       |
| `Origin`, `Angle`                          | the [origin of a point](origins_in_the_model.md)               |
| `Quantity`, `Of`, `System`                 | [physical quantities and systems of units](quantities_in_the_model.md) |
| `Reference`                                | what an origin is measured from                                |

A `unit!` line ending in `base` declares a unit and the base it is, so its marker type is a `Base`. A scaled unit of another unit's base is a plain `Unit` whose [[dimension]] names that base. The walker's test checks this for every marker type of `exact_units`.

## A unit's definition

It is the record `unit!` compiles, `exact_units`' `UnitDef`:

| Field        | Is                                                                      | `Rpm`            |
|--------------|-------------------------------------------------------------------------|------------------|
| `id`         | the declaring crate and the name of the marker type                     | `my_api::Rpm`    |
| `names`      | symbol, ASCII form, long names, aliases, UCUM code, prefixes            | `"rpm"`          |
| `dim`        | its system and exponents in halves, plus the distinguished bases        | rad·s⁻¹          |
| `quantity`   | the [[physical quantity]] it measures, `None` for its dimension's       | `None`           |
| `scale`      | the exact factor to the coherent unit of `dim`                          | π/30             |
| `provenance` | `Defined`, or `Conventional` for a value a standard prints              | `Defined`        |

A unit has no offset. Degrees Celsius is the [[origin]] `origins::Celsius` of kelvins, and a `unit!` line with an `Affine` scale is an error. Scales and origins carry an identity too.

## Identity

A [[marker type]] is known by its crate and its name, not by its module path. It stays the same unit when it moves between modules. Two crates' `Rpm` are two units that print the same. So a crate has one marker type of a name. The walker refuses a crate with two marker types named `Rpm`, and a model with two definitions under one identity.

## The canonical unit

`ww_self::units::unit_of` resolves a unit type through these definitions to a `CanonicalUnit`. It holds the named units the unit is a product of, each with its power, plus its [[dimension]] and factor. Two units are equal when they name the same [[marker types|marker type]] to the same powers. `factor_to` gives the exact factor between two units of one dimension (π/30 from `rpm` to `rad/s`), and `None` across dimensions.

`ww_self::units::scale_of` gives the exact factor of a `Fixed`'s scale. A product of scales has a factor too: a `Fixed<Watt, Product<Milli, Milli>, i32>` has a [[step]] of 10⁻⁶ W. A model from a device is untrusted. Both functions walk at most `MAX_UNIT_NESTING` (16) levels, and an overflow is an error, not a panic.

## On the wire and on the device

`ItemStruct::extra` is an optional field appended with a default of `None`. A plain struct writes the single 0 bit it wrote before, so its bytes and [signature](../nomicon/model_signatures.md) stay as they were. An older [[client]] skips the field. Signatures leave the definition out, so an API using `ww_si::units::Second` keeps its signature. `MarkerDef` keeps a catch-all for unknown kinds, so a reader treats a newer kind of [[marker type]] as one it can't convert.

Definitions of the marker types of `exact_units` and `ww_si` come from the embedded [[snapshot|snapshots]]. A device leaves them out of its [[introspection]] data and the client puts them back. The [conformance corpus](../serdes/conformance.md) holds their bytes in the cases `model.marker_def.*` and `model.item_struct_extra.*` (TEST-23), through the derive, the [[dynamic client]] and Python.

On a device, [[marker types]] cost no code: they are zero-size types. Introspection data grows only by the definitions of the crate's own marker types:

| Definition                       | Size              | Corpus case                    |
|----------------------------------|-------------------|--------------------------------|
| `my_api::Rpm`                    | 74 bytes          | `model.marker_def.unit`        |
| an origin                        | 136 bytes         | `model.marker_def.origin`      |
| a `Dim` of SI, its system named  | 14 bytes more     | `stdlib.si.dim.volt` (6 to 20) |

## Not there yet

- A temperature in °C is a [`Point`](points.md) against `origins::Celsius`; `Quantity` and `AnyQuantity` don't take [[points|point]] yet (STD-74).
- Levels (STD-67) and sentinels (STD-66) get their own variants of `MarkerDef` when their [[marker types|marker type]] exist.
- The `ww` and Python [[clients|client]] show a `Quantity` of any crate's unit, and a `Fixed` with its unit and scale ([in clients](units_in_tools.md#a-fixed-in-ww)).
