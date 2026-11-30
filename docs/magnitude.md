---
level: advanced
---

# Exact magnitudes on the wire

Every scale in [`exact_units`](https://exact.vhrd.tech/) is a [[magnitude]]: one canonical, exact factor, a product of powers of 10, 2, π, ln 2, ln 10 and other primes. Two scales compare equal however they are written. The compiler works out a conversion between them exactly. The `exact_units` book covers [Exact magnitudes](https://exact.vhrd.tech/nomicon/magnitude/) and [Conversions at compile time](https://exact.vhrd.tech/nomicon/compile_time/).

## In memory

A `Magnitude` is plain `const` data without lifetimes, 104 bytes, so firmware can hold a `&'static Magnitude`. A `Fixed` uses it only when it compiles: a `Fixed` field costs what the plain number costs. A `Quantity`'s run-time [[prefix]] works out its [[magnitude]] when asked, through `Prefix::magnitude`, and never stores one.

## On the wire

The type is self-describing: its bytes end by themselves, so a [[magnitude]] can be a field anywhere, such as the scale of a unit definition. The encoder writes every exponent as twice its value in an `i8`, and primes in `UNib32`. First comes the power of 10, then the rest behind an option bit. Inside the rest, π, ln 2 and ln 10 sit behind one more option bit, and each empty prime slot takes one bit.

--8<-- "docs/generated/ww_si/magnitudes.md"

The pound takes 18 bytes. The decoder refuses a magnitude that isn't canonical: a 2 among the primes, a number that isn't prime, or an empty rest written out. The [conformance corpus](../serdes/conformance.md) holds the `stdlib.si.magnitude.*` cases.
