---
level: advanced
---

# Physical quantities and systems of units

Some units share a [[dimension]] and still are not the same. A height and a width are both lengths, and Hz and Bq are both s⁻¹. This page shows how the [model](units_in_the_model.md) keeps them apart.

## Quantities of the tree

`exact_units` tells them apart with ISO 80000's tree of quantities. A quantity's [[marker type]] is declared with `quantity!`, and a unit line names the [[physical quantity]] it measures. `units::Of<Q, U>` is the unit `U` measuring `Q`, as in `Fixed<Of<Height, Meter>, Milli, u16>`. The book's [Quantities](https://exact.vhrd.tech/maths/quantities/) page has the tree.

The definition of a quantity's marker type holds:

| Field       | Is                                                                    | `Height`                |
|-------------|-----------------------------------------------------------------------|-------------------------|
| `id`        | its identity, in one namespace with the crate's units                 | `exact_units::Height`   |
| `parent`    | the quantity it is a kind of; `None` for a root                       | `exact_units::Length`   |
| `dim`       | its dimension, its parent's for a child                               | m                       |
| `is_kind`   | a kind of its own, converting with no other quantity of its dimension | `false`                 |
| `character` | `Scalar`, `Complex` or `Vector`                                       | `Scalar`                |

`Phase<A>` is an alias of `Of<PhaseAngle, A>`, so it is no marker type of its own. A definition names other marker types only by identity, so a model lists every quantity it names. The walker refuses a second open root of one [[dimension]]: each would be the quantity a plain unit of that dimension measures.

`unit_of` reports the quantity in `CanonicalUnit::quantity`, a `QuantityExprOwned`: `Spec` of a quantity by identity, `RatioOf` a dimension (V/V), or `Derived`, its dimension's quantity (which `Of<Length, Meter>` is). Two canonical units are the same only with the same quantity. `factor_to` follows `exact_units`' conversion rule: a height converts to a length or a plain metre, not to a width, and `Ohm` doesn't convert to `Per<Volt, Ampere>`. `ww`, Python and the [[dynamic client]] show a value of `Of<Q, U>` as one of `U`.

## Systems of units

A [[dimension]] counts in a system of units:

| System    | Bases                                     |
|-----------|-------------------------------------------|
| SI        | s, m, kg, A, K, mol, cd                   |
| Gaussian  | g, cm, s, K, mol, cd (no current)         |
| Natural   | eV, A, K, mol, cd, with ħ = c = 1         |

A `unit!` or `quantity!` line names a system other than SI before a colon, and its bases by their symbols. The `Gamma` unit on [Units in the API model](units_in_the_model.md#declaring-marker-types) is one. The walker knows these three systems by name. It refuses a crate's own system until a line can declare one.

A system's definition, `MarkerDef::System`, holds:

| Field         | Is                                                                       | `Gaussian`               |
|---------------|--------------------------------------------------------------------------|--------------------------|
| `id`          | its identity                                                             | `exact_units::Gaussian`  |
| `bases`       | the symbols of its true bases, in the order of a dimension's exponents   | g, cm, s, K, mol, cd     |
| `set_to_one`  | the constants it sets to 1, with their exact SI value, for display       | none (Natural: ħ, c)     |
| `by_dim`      | per SI base, its exact image in this system, or none                     | 1 m = 100 cm, A: none    |
| `by_quantity` | rows by quantity, which win over that rule                               | B, H, E, D, .. (13 rows) |
| `no_rule`     | SI quantities the rule doesn't bridge                                    | none (Natural: Hz, Bq)   |

A unit's dimension names its system, so a model lists each system other than SI that it uses, and SI is never listed. `MarkerDefOwned::system_ref` names the system of a [[marker type]], and `units::system_of` finds its definition.

## Crossing systems

Two units of different systems never have the same [[dimension]]. So `factor_to` gives none between the gauss and the tesla, and the [[evolution checker]] calls a unit that moved to another system breaking. A value crosses systems only in Rust, through `Fixed::to_system`. A dimension without true exponents, such as a ratio, belongs to every system. Python's `Quantity.system` names the system, and `Quantity.dim` counts in its bases.

See the book's [Systems](https://exact.vhrd.tech/maths/systems/) page, and [Serde, units and systems](unit_systems.md) for the cargo feature.
