---
level: advanced
---

# Rounding and overflow at run time

`Fixed::to` converts only when the result is exact. Where losing part of a [[step]] is the intent, the conversion names it.

## Naming the loss

| What it names | Choices |
|---------------|---------|
| `Rounding`    | `Truncate`, `Floor`, `Ceil`, `NearestEven`, `NearestAway`, `NearestCeil` |
| `Overflow`    | `Checked`, `Saturate`, `Wrap` |
| bounds type   | `Unbounded`, `Saturating`, `Wrapping` carry the overflow rule in the type |

The book's [Rounding](https://exact.vhrd.tech/maths/rounding/) and [Overflow](https://exact.vhrd.tech/maths/overflow/) pages explain each. [Cost on Cortex-M](https://exact.vhrd.tech/fixed_point/cost/) has the instruction counts.

## At run time

A [[dynamic client]], `ww` or a test bench knows the scales and storages from the API model, not as types. `requantize`, or a `Requantizer` for a series of values, does the same conversion. The factor is a [[magnitude]] value and the target a storage kind. It gives the same number as the typed conversion, bit for bit:

```rust
--8<-- "ww_si/tests/book_depth_wire.rs:requantize"
```

## Outside Rust

Python has `ww.requantize` and a `ww.Requantizer`. The factor is a [[magnitude]] as the model gives it, its bytes or the `dict` that `decode` gives. In that `dict` every exponent is doubled, so `{"pow10": -4, "rest": None}` is 1/100:

```python
--8<-- "@book/examples/thermometer_py/quantities.py:requantize"
```

```text
--8<-- "@book/docs/generated/thermometer/quantities_requantize_py.txt"
```

C has `sw_requantize` in `shrink_wrap/c/sw_requantize.h` and `.c` (C99, no `malloc`). The host works out its factor. It is an exact ratio of up to 128 bits, or `m * 2^shift` for π and other factors that aren't ratios of integers. See [ShrinkWrap in C](../c.md#requantize).

The [conformance corpus](../serdes/conformance.md#a-requantize-case) runs decimal, binary, rational and π scales through all four: the typed conversion, the run-time one, Python and C.
