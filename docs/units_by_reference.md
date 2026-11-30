---
level: advanced
---

# Units by reference

An `AnyQuantity` that carries its unit in full is 64 bytes for 3300 mV. When both ends know the unit, the value names it instead: a `Ref(MarkerId)` of 18 bytes.

## Compacting

`compact_in(&table, &mut arena)` turns each `Def` the table lists into a `Ref`. A named unit needs no arena, so the call allocates nothing.

```rust
--8<-- "ww_si/tests/book_depth_runtime.rs:reference"
```

The last line shows the price of a reference: it reads only through a table that lists the unit. `AnyQuantityOwned::compact(&table)` is the host form, and `resolve` does the reverse.

## What a table is

A `UnitTable` maps an identity to its definition. The ones you meet:

| Table                       | Lists                                                       |
|-----------------------------|-------------------------------------------------------------|
| `units::TABLE`              | the units of `exact_units`                                  |
| a `UnitExpr`                | its own named units                                         |
| a slice of tables           | the tables chained, first match wins                        |
| the API model of a client   | every unit the API uses, the device's own and `exact_units`' |

The walks take the table: `AnyQuantity::to_si_f64(&table)`, `display(&table)`, and `SIExpr::dim`, `magnitude` and `same`. `Display` reads through `units::TABLE`.

## When the table lacks a unit

A `Ref` the table doesn't list is shown by its name. It has no [[dimension]] and no factor, so a conversion over it refuses.

`compact_in` refuses a `Def` whose identity the table lists with another definition. Two units with one identity and two meanings would compact into one.

## On the wire

A value sent beside its API carries the compact form. `wire_weaver_client` compacts what it writes into an `AnyQuantity` against the API's model, and a device can compact against the units it uses.

A [[client]] walks a tree that comes from another device at most `MAX_UNIT_DEPTH` (32) levels deep. A deeper part has no [[dimension]] and is shown as `…`, so a hostile tree can't overflow the stack.

The sizes of both forms are in the table on [Units known only at run time](runtime_units.md#what-it-costs).
