---
level: advanced
---

# Transfer curves

A video code has two layers. A quantizer takes the signal E′ to a code, and a transfer curve says what light E′ means. This page builds on [non-linear codes](coded_numbers.md).

## Two layers in one type

`codec::Transfer<Q, C>` puts the layers together (STD-112):

| Argument | Is                                                                      |
|----------|-------------------------------------------------------------------------|
| `Q`      | the quantizer, an `Offset` codec such as `video::Narrow10`             |
| `C`      | the curve, an `impl Curve`: `video::Pq`, `video::Hlg`, `video::Bt709`   |

On the wire it is still `Q`'s code. `Coded<Transfer<Narrow10, Pq>, ..>` is a 10-bit PQ pixel in two bytes, and the `luma` [[property]] of the [previous page's](coded_numbers.md#in-an-api) API is one.

## What the model holds

`Transfer` is generic, so its definition is one per instance. The model holds three [[marker types|marker type]]:

1. `Transfer` itself, `MarkerDef::Transfer`, the variant alone;
2. the quantizer's [[codec]], `MarkerDef::Codec`;
3. the curve, `MarkerDef::Curve`, `exact_units`' `CurveDef`: the light's unit and scale, the signal's domain and the exact segments.

`ww_self::units::codec_of` puts an instance together as `Transfer`'s `DEF` does: `Q`'s definition with `curve` set to `C`'s. So the [[client]] reads the code as `Q`'s signal. Code 940 is E′ = 876/876.

## The light a code means

In Rust, `CodedType::light(raw)` and `ww_self::units::codec_light` give a `Light`:

- the unit by its [[unit marker]] (`Nit` for PQ);
- scene or display light;
- the exact value where it is a rational;
- the curve's float edge.

PQ's code 940 is exactly 10 000 cd/m², and code 64 is exactly 0. Every code between them means an irrational light. Only the float edge holds it, and `exact` is `None`. A code outside the curve's domain, such as footroom below black, has no light.

Python's `ww.Quantity` has `light` (the float), `light_exact` (a `fractions.Fraction`, or `None`) and `light_unit` (`"Nit"`). Writing goes through the signal: a quantity is written as its exact code, as any `Coded` is.

## How the walker reads a curve

The walker reads a curve from its source: `impl Curve for Pq { const DEF: CurveDef<'static> = Pq::DEF; }`. It substitutes the `const` items the definition names:

- `Pq::M1`;
- a module's `const PQ_FORM: CurveForm = ..`;
- `Self::` in an inherent `impl`.

`Fraction`'s checked arithmetic runs with `exact_units`' own `Fraction`, exactly as the compiled `DEF` computes it. That is `Hlg::A.checked_div_int(3)`, through an unwrap helper of the module such as `known(..)`. Any other call is refused, naming it.

A generic `impl<..> Codec` of another crate is refused where an API uses it, because code the walker doesn't run puts its definition together. `Transfer` is the one generic [[codec]] the model knows.

## Fractions

The numbers of a curve above a [[codec]] are `exact_units::Fraction`s: the segments' gains, offsets and exponents in `CodecDef::curve`. A `Fraction` is `±num/den · 10^exp`, with `exp` the value's power of 5. That gives one canonical form per value: 1/800 is `{ neg: false, num: 1, den: 8, exp: -2 }`.

On the wire a `Fraction` is its four fields, in `final_structure`: 37 bytes. The `stdlib.si.fraction.*` cases of the [conformance corpus](../serdes/conformance.md) hold the bytes.

A form that isn't the canonical one (`10 · 10⁰` for `1 · 10¹`) doesn't decode in Rust. The [[dynamic client]] and Python read and write a `Fraction` by its fields without that check, which is Rust code the model can't carry (SW-20). A device refuses a non-canonical one they send.
