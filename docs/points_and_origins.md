---
level: advanced
---

# Points and origins in the model

A [temperature](points.md) of 25 °C is a [[point]]: a number measured from an [[origin]]. This page shows its bytes, its place in the model and what `ww` and Python make of it. [Points](points.md) in the Basic part shows how an API declares one.

## On the wire

A `Point` is transparent: its bytes are the `Fixed`'s, which are the plain number's. The [[origin]] is only in the type.

An `Offset` is how far an origin lies from its reference's zero. It is a sign bit and then an exact [[magnitude]] behind an option bit. A negative zero is not canonical and is refused on decode.

--8<-- "docs/generated/ww_si/offsets.md"

The [conformance corpus](../serdes/conformance.md) holds these in its `stdlib.si.point.*` and `stdlib.si.offset.*` cases.

## In the model

In the API model a [[point]] is an instance of `Point` with its [[origin]] as the first argument. The origin's definition travels with it, as [Origins and references in the model](origins_in_the_model.md) shows.

## In ww and Python

A [[dynamic client]] reads a `Point` as a quantity. The unit, the [[prefix]], the value and the storage stay the inner [[Fixed]]'s raw reading. What changes is how it is shown and converted: through the [[origin]]. A board's register that reads 0 at 25 °C shows `25.5 °C`, not `2500 cK`:

```rust
--8<-- "@book/tests/quantities/src/lib.rs:dyn_point"
```

```text
--8<-- "@book/docs/generated/quantities/dyn_point.txt"
```

`ww observe`, `ww explain` and Python's `str()` and `float()` give the same text and number. Python adds `origin`, the origin's name (`"Celsius"`, `"BoardTemp"`, or `"Angle"` for a heading that wraps every 360°). Its `unit` and `symbol` keep their meaning: a [[point]]'s `symbol` is the origin's, not the unit's. The thermometer's script reads a temperature this way:

```python
--8<-- "@book/examples/thermometer_py/units.py:temperature"
```

The shown number is exact: the offset and [[step]] are applied as ratios, not in plain `f64`. A format such as `{:.1}` rounds ties to even, as the typed `Point` does. An origin or scale from a newer version falls back to the `Fixed`'s own reading, never to a number under the wrong symbol.

## Writing a point

`dev.p.write(dev.p.read())` writes a [[point]] back exactly. A write takes a quantity of the same [[origin]], since the offset cancels and only the scale and storage convert. A different origin needs the affine conversion between the two, which isn't there yet (CLT-69). A script reaches the `coord` field, the `Fixed` it wraps, directly for that.
