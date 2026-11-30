---
level: advanced
---

# Units in ww, Python and dynamic clients

A [[client]] that has only a device's [[introspection]] data still knows each number for what it is. This page shows it in `ww`, in Rust and in Python.

## A quantity

The unit comes from the [[unit marker]] in the model:

- a unit marker of `ww_si::units`, by its name through `units::by_name` (symbol, [[dimension]] and scale);
- `Per<A, B>` and `Times<A, B>`, as a tree of their parts (`0.00012 N·m/(rad/s)`);
- a unit your [[API crate]] declares with `unit!`, by the definition the model carries;
- a hand-written unit marker without a definition, by its name and docs only.

An [`AnyQuantity`](runtime_units.md) names its unit inside the value. A reference is looked up in the model, then in `ww_si::units::TABLE`. A named unit of `ww_si` reads the same as a typed quantity's, `3300 mV` either way. A device's own unit keeps its definition, and a reference that no table lists is shown by its name.

`ww`, Python and `to_value` treat an `AnyQuantity` like any other quantity. `to_value` writes the API's units by reference. A tape file written by `ww tap` stores the device's model, so its values decode without the API crate.

## A Fixed in ww

`ww introspect`, and `ww api tree` from source, show the unit, the scale and the [[bounds]] after each type:

```ww
--8<-- "@book/docs/generated/quantities/introspect.txt"
```

`ww observe`, `ww stream`, `ww tap` and `ww explain` print a value as the typed `Fixed` prints itself, exactly: `1730000000000000 µs` from a `u64`, never through a float. [Indices and sequence numbers](indices.md) show what they count: `#1000 (Sample)`, `seq 41 (Frame)`.

## Writing a value

A script or `ww explain` writes a value as a quantity in `q!(..)`, converted exactly into the stored scale and number type. So `q!(5 ms)` written into a microsecond [[property]] stores 5000, and `q!(1 MiB)` into a kibibyte one stores 1024. A plain number is the stored number. What doesn't fit is refused before anything is sent, with the type named:

```text
--8<-- "@book/docs/generated/quantities/refused.txt"
```

A float `Fixed` is never NaN unless its bound is `MaybeNan`. Every other bound, `Unbounded` included, refuses NaN when a [[client]] writes it and when it comes off the wire. ±∞ is a value, written as `f32::INFINITY` or `-f64::INFINITY`. A `Finite` float refuses ±∞ too.

## In Rust

`DynQuantity::from_value` reads a value of any unit type. `quantity::DynCount` does the same for indices and [[sequence numbers]]:

```rust
--8<-- "@book/tests/quantities/src/lib.rs:dyn_read"
```

```text
--8<-- "@book/docs/generated/quantities/dyn_read.txt"
```

Its `Display` is the same text as the typed type's. `DynQuantity::to_value` writes into a type exactly, or returns the refusal above. `quantity::fixed_of` reads a type as its unit, scale, storage and [[bounds]]. A [[client]] with a unit model of its own implements `ww_si::tree::Tree` and gets the same text.

## In Python

Python gets a `ww.Quantity`. It can also be made from text, and then needs no device:

```python
--8<-- "@book/examples/thermometer_py/quantities.py:text"
```

```text
--8<-- "@book/docs/generated/thermometer/quantities_text_py.txt"
```

`q.value` is the stored number and `q.prefix` the scale, and `to_si()` converts into coherent SI. A number read from a device also has `storage`, `bounds`, `unit` (the unit's name) and `fixed`. A write takes a `ww.Quantity` of a unit of the same [[dimension]], converted exactly, or the stored number, or a plain float in the unit. Writing a quantity read from one [[property]] into another converts it too. Anything else is a `ValueError` with the same text as above.

With the simulated thermometer running, the same `ww` package writes a rate and reads the gain's [[bounds]] ([`examples/thermometer_py/units.py`]):

```python
--8<-- "@book/examples/thermometer_py/units.py:rate"
```

```python
--8<-- "@book/examples/thermometer_py/units.py:gain"
```

A NaN written into a NaN-free float `Fixed` is refused like the rest, and bytes holding NaN raise `ww.WireWeaverError` on decode. A script writes the same quantity to firmware that stores it in another scale, as a [host for several wire lines](../evolution/multi_line_host.md) does. See `wire_weaver_py/README.md` for the rest of the Python side.

The C consumer of the [conformance matrix](../serdes/conformance.md) reads a `Fixed` as its `T`.
