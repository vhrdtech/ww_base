---
level: advanced
---

# Origins and references in the model

A [[point]] `Point<O, F>` is measured from an [[origin]] `O`. The origin is a [[marker type]], so the model carries its definition too. A [[client]] can then show a temperature in °C, and tell whether two kinds of points convert.

## Origins

An [[origin]]'s definition holds:

| Field       | Is                                                                  | °C                     |
|-------------|---------------------------------------------------------------------|------------------------|
| `id`        | its identity                                                        | `exact_units::Celsius` |
| `unit`      | the unit of the points' numbers and offsets                         | K                      |
| `symbol`    | written after a point's number                                      | `"°C"`                 |
| `reference` | what `offset` is measured from ([below](#references))               | `UnitZero`             |
| `offset`    | where the origin lies from the reference's zero, exact              | 273.15                 |
| `modulus`   | the period of points that wrap, `None` for those that don't         | `None`                 |
| `step`      | the step the shown number counts, in `unit`                         | 1                      |
| `shown`     | where the shown number's zero lies                                  | 273.15                 |

A definition is flat on purpose: it holds only values and identities, never a type of the model. So an origin's unit is a named unit. The walker refuses an `origin!` over `Per<..>` or `Times<..>`; declare a unit of that [[dimension]] with `unit!` instead. A crate declares its own origin with `origin!`:

```rust
--8<-- "@book/tests/quantities_api/src/lib.rs:own_origin"
```

`BoardTemp` comes out with unit K, symbol `"°C"`, offset 298.15 K and `shown` 273.15 K. The register `raw / 256 + 25 °C` is shown in °C. `origins::Angle<U>` has no fields of its own, since its unit argument says the rest. An `Angle<Degree>` is unit `°` with modulus 360. `ww_self::units::origin_of` gives either one's definition, and `marker_id_of` the identity of any [[marker type]]. As for units, a hand-written `impl Origin` compiles but the walker refuses an API that uses it.

## References

An [[origin]]'s `reference` says what its zero is. A [[client]] then tells whether [[points|point]] of two origins convert, and what a conversion would need.

| Field  | Is                                                          | TAI                       |
|--------|-------------------------------------------------------------|---------------------------|
| `id`   | its identity                                                | `exact_units::TaiScale`   |
| `name` | what the zero is, empty for the unit's own zero             | `"TAI"`                   |
| `how`  | `Exact`, `RunTime` or a time scale                          | a time scale, every second |

| Reference of `exact_units` | Zero                                                  | Origins on it                        |
|----------------------------|-------------------------------------------------------|--------------------------------------|
| `UnitZero`                 | the unit's own (`Exact`)                              | `Celsius`                            |
| `AmbientPressure`          | known only at run time                                | gauge pressure                       |
| `TaiScale`                 | agreed, every SI second counted                       | `TaiEpoch1958`, `GpsEpoch`, `PtpEpoch` |
| `PosixScale`               | agreed, days of 86400 s                               | `UnixEpoch`, `NtpEpoch`              |
| `DeviceMonotonic`          | known only at run time, every second counted          | `DeviceBoot`                         |

Points of origins on one reference convert exactly. Between references, `ww_self::units::reference_conversion` says why not:

- the zero is known only at run time;
- a device clock needs a clock sync;
- POSIX time and TAI differ by a table of leap seconds. The [[evolution checker]] gives the same reason when an origin moves to another reference.

## Your own reference

A crate declares a reference with an `impl Reference` beside a unit struct. The walker reads its `NAME` and `HOW` as written:

```rust
--8<-- "@book/tests/quantities_api/src/lib.rs:reference"
```

An encoder's index pulse lies at an angle only the running device knows. Angles from it convert to no other reference without that value.
