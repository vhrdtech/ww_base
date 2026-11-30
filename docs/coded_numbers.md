---
level: advanced
---

# Non-linear codes

A `codec::Coded<C, V, T>` is a number given by a non-linear code instead of a linear [[step]]: a G.711 μ-law byte, a gamma-encoded pixel. On the wire it is its code `T`.

## In an API

The [[codec]] `C` is a [[marker type]]. The model carries its definition (`MarkerDef::Codec`, `exact_units`' `CodecDef`: an id and a shape). So a [[client]] decodes and encodes a value without the `Codec` trait or a generated type (STD-109).

Spell out all three arguments in an API. The walker doesn't follow the trait's associated types.

```rust
--8<-- "@book/tests/quantities_api/src/lib.rs:coded_items"
```

The first [[property]] is this page's. The second adds a transfer curve, which [the next page](transfer_curves.md) covers.

## Reading and writing

A code is turned into the `Fixed` it means, and a `Fixed` into its nearest code under a rounding:

```rust
--8<-- "ww_si/tests/book_depth_runtime.rs:mu_law"
```

The [[dynamic client]], `ww` and Python read such a value as the `Fixed` it means. The byte 0x80, for example, is the sample 8031. Python's `ww.Quantity` has the code it was read as in `code` (128 for 0x80), beside the linear `value`.

Writing a quantity encodes it by the [[codec]], exactly as a write into a `Fixed` is exact. A value between two codes is refused, and the message names the nearest one. The [refusals of a write](units_in_tools.md#writing-a-value) show the message for `voice`.

## Reading a definition

In Rust, `wire_weaver_client::quantity::coded_of(&ty, &bundle)` reads the type as a `CodedType`: the [[codec]]'s definition, the linear `FixedType` and the code's storage. `ww_self::units::codec_decode` and `codec_encode` run a definition.

The walker reads every shape from the codec's source:

| Shape              | Is                                           |
|--------------------|----------------------------------------------|
| `MuLaw`, `ALaw`    | the G.711 laws                               |
| `Table`            | a table of values, CAN FD's data length code |
| `Offset`           | video's narrow-range quantizers              |
| `MantissaExponent` | the streams' scales                          |

A `Table` names the `[..]` literal of a `const` in the codec's module. Its numbers are literals or `+`, `-`, `*` and `<<` of them. The walker evaluates no `const` code, so a table computed in one is refused, naming it.

A codec whose shape has no algorithm yet (`ALaw`) is shown as its code.

## Spare codes

A [[codec]] may name codes that mean no value, in `CodecDef::spare` as a list of `CodeSpan { low, high }`. `MuLawSingleZero` is μ-law with 0x7F spare, where `MuLaw` reads it as a second zero.

A spare code read from the wire is refused, by the typed `Coded` and by every [[client]] from the definition in the model. The last lines of the example above show the message, with the code named.

`codec_decode` gives `None` for a spare code, as `CodecDef::decode` does, and `codec_is_spare` asks.

## A niche

A spare code is where an `exact_units::niche::Niched` puts its own codes. `Niched<Coded<MuLawSingleZero, ..>, Null<0x7F>, u8>` is an `Option` of a μ-law sample in one byte, with 0x7F as the `None`.

The model has no niche wrapper yet, so a [[client]] reads a `Niched` as its raw code.
