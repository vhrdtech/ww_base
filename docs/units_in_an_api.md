---
level: advanced
---

# Units in properties, methods and series

A [[Fixed]] goes into a [[property]], a [[method]] argument, a `Timed` value or a `Series` like any other type. This page shows the declarations in an [[API trait]], and what the model keeps of them.

## In a property

The [[bounds]] may be left out in Rust source. The walker that reads your source fills in `Unbounded`:

```rust
--8<-- "@book/tests/quantities_api/src/lib.rs:fixed_items"
```

The API model, [[snapshot|snapshots]], `ww`, Python and the scaffold always show all four arguments. `timeout` and `timeout_full` are the same type.

## In a stream or a series

A `Fixed` is also the value of a [[Timed]] reading, and the item of a `Series`:

```rust
--8<-- "@book/tests/quantities_api/src/lib.rs:series_items"
```

A `Series` of `Fixed` values has the same columns and bytes as a `Series` of the plain numbers.

## Quantities and your own units

A [quantity](quantity.md) whose [[prefix]] the device picks goes in the same places. So does a unit that your crate declares:

```rust
--8<-- "@book/tests/quantities_api/src/lib.rs:unit_items"
```

`fan` uses the `Rpm` of another crate. The model lists both units, told apart by their crate. [Units in the API model](units_in_the_model.md) explains how.

## Where to go next

[Units in ww, Python and dynamic clients](units_in_tools.md) shows what a host's [[clients|client]] make of these declarations.
