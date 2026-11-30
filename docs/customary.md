---
level: advanced
---

# Imperial and US customary units

[`exact_units`](https://exact.vhrd.tech/) has a [[unit marker]] for every imperial, US customary and other non-SI unit still in use: inches, pounds, gallons, psi, Btu, horsepower, slugs, knots, mils. Each is an exact rational of SI from its legal definition, with the source cited. The cargo feature is `customary`, off by default, and `ww_si` turns it on with its own `customary` feature. The `exact_units` book has the full [catalogue](https://exact.vhrd.tech/customary/) and the ambiguous names no unit marker uses bare (gallon, ton, ounce). It also covers mass against force, temperatures as [[points|point]] and the measured units.

## The Mars Climate Orbiter case

In 1999 a ground program wrote thruster impulse in pound-force seconds where the navigation software expected newton seconds, and the orbiter was lost. With WireWeaver the unit is part of the API. A [[client]] converts exactly or refuses; it never reads the number as another unit's. The [[API trait]] declares the impulse three ways:

```rust
--8<-- "@book/tests/customary_api/src/lib.rs:api"
```

## Converting

In typed Rust, `Fixed::convert` gives the exact value or nothing:

```rust
--8<-- "@book/tests/customary/src/lib.rs:typed"
```

A [[client]] with only [[introspection]] data converts the same way, from the unit in the model:

```rust
--8<-- "@book/tests/customary/src/lib.rs:mars"
```

```text
--8<-- "@book/docs/generated/customary/mars.txt"
```

An integer gets the largest SI [[prefix]] that keeps it whole, and a float stays a float. A unit of another [[dimension]] is an error. Python does the same:

```python
--8<-- "@book/examples/thermometer_py/quantities.py:mars"
```

```text
--8<-- "@book/docs/generated/thermometer/quantities_mars_py.txt"
```

The device in [`tests/customary`] serves a `Fixed`, a `Quantity` and an `AnyQuantity` in lbf·s. The [[dynamic client]] shows the `Fixed` as `2000 m(lbf·s)` and converts it exactly. It refuses 4 N·s written into it, since that isn't a whole number of m(lbf·s).

## When the unit changes

An API that changes `Fixed<Times<PoundForce, Second>, ..>` to `Fixed<Times<Newton, Second>, ..>` keeps its bytes. The [[evolution checker]] calls it breaking and names the factor, also when a host connects. See [units compared by meaning](../evolution/units_by_meaning.md).
