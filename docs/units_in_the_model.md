---
level: advanced
---

# Units in the API model

A [[unit marker]] or scale marker that an API uses carries its definition in the API model a device sends. It holds identity, names, [[dimension]] and exact factor. So a client learns the units of any crate without a table of its own. It compares two units by what they are, not by how they are written.

## Declaring markers

A crate declares its own markers with `unit!`, `scale!`, [`origin!`](origins_in_the_model.md) and `quantity!`. They come from `exact_units`, re-exported by `ww_si`:

```rust
--8<-- "@book/tests/quantities_api/src/lib.rs:own_units"
```

WireWeaver's walker reads the same lines from source, so the compiler and the model agree. A marker with a hand-written `impl Unit` still compiles. The walker refuses an API that uses it, since a client wouldn't know the unit. The grammar of the macros is in the book's [Your own units](https://exact.vhrd.tech/units/declare/).

## What the model holds

A marker struct's definition is a `ww_self::MarkerDef`, one variant per kind of marker:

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

A `unit!` line ending in `base` declares a unit and the base it is, so its marker is a `Base`. A scaled unit of another marker's base is a plain `Unit` whose dimension names that base. The walker's test checks this for every marker of `exact_units`.

## A unit's definition

It is the record `unit!` compiles, `exact_units`' `UnitDef`:

| Field        | Is                                                                      | `Rpm`            |
|--------------|-------------------------------------------------------------------------|------------------|
| `id`         | the declaring crate and the marker's name                               | `my_api::Rpm`    |
| `names`      | symbol, ASCII form, long names, aliases, UCUM code, prefixes            | `"rpm"`          |
| `dim`        | its system and exponents in halves, plus the distinguished bases        | rad·s⁻¹          |
| `quantity`   | the [[physical quantity]] it measures, `None` for its dimension's       | `None`           |
| `scale`      | the exact factor to the coherent unit of `dim`                          | π/30             |
| `provenance` | `Defined`, or `Conventional` for a value a standard prints              | `Defined`        |

A unit has no offset. Degrees Celsius is the origin `origins::Celsius` of kelvins, and a `unit!` line with an `Affine` scale is an error. Scales and origins carry an identity too.

## Identity

A marker is known by its crate and its name, not by its module path. It stays the same unit when it moves between modules. Two crates' `Rpm` are two units that print the same. So a crate has one marker of a name. The walker refuses a crate with two markers named `Rpm`, and a model with two definitions under one identity.

## The canonical unit

`ww_self::units::unit_of` resolves a unit type through these definitions to a `CanonicalUnit`: the named units it is a product of, each with its power, plus its dimension and factor. Two units are equal when they name the same markers to the same powers. `factor_to` gives the exact factor between two units of one dimension (π/30 from `rpm` to `rad/s`), and `None` across dimensions.

`ww_self::units::scale_of` gives the exact factor of a `Fixed`'s scale. A product of scales has a factor too: `Fixed<Watt, Product<Milli, Milli>, i32>` steps 10⁻⁶ W. A model from a device is untrusted: both functions walk at most `MAX_UNIT_NESTING` (16) levels, and an overflow is an error, not a panic.

## On the wire and on the device

`ItemStruct::extra` is an optional field appended with a default of `None`. A plain struct writes the single 0 bit it wrote before, so its bytes and [signature](../std_library/ww_self.md#signatures-and-putting-skipped-definitions-back) stay as they were. An older client skips the field. Signatures leave the definition out, so an API using `ww_si::units::Second` keeps its signature. `MarkerDef` keeps a catch-all for unknown kinds, so a reader treats a newer marker as one it can't convert.

Definitions of `exact_units`' and `ww_si`'s markers come from the embedded [[snapshot|snapshots]]. A device leaves them out of its introspection data and the client puts them back. The [conformance corpus](../serdes/conformance.md) holds their bytes in the cases `model.marker_def.*` and `model.item_struct_extra.*` (TEST-23), through the derive, the dynamic client and Python.

On a device, markers cost no code: they are zero-size types. Introspection data grows only by the definitions of the crate's own markers:

| Definition                       | Size              | Corpus case                    |
|----------------------------------|-------------------|--------------------------------|
| `my_api::Rpm`                    | 74 bytes          | `model.marker_def.unit`        |
| an origin                        | 136 bytes         | `model.marker_def.origin`      |
| a `Dim` of SI, its system named  | 14 bytes more     | `stdlib.si.dim.volt` (6 to 20) |

## Not there yet

- A temperature in °C is a [`Point`](points.md) against `origins::Celsius`; `Quantity` and `AnyQuantity` don't take points yet (STD-74).
- Levels (STD-67) and sentinels (STD-66) get their own variants of `MarkerDef` when their markers exist.
- `ww` and Python show a `Quantity` of any crate's unit, and a `Fixed` with its unit and scale ([in clients](units_in_tools.md#a-fixed-in-ww)).
