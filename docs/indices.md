---
level: advanced
---

# Indices and sequence numbers on the wire

A position in a table or a wrapping frame counter has the same algebra as a [point](points.md). The table's start is the [[origin]], and the amounts are counts of the same thing.

| Type                | Counts                                              |
|---------------------|-----------------------------------------------------|
| `Index<Of, T, B>`   | a position in a table, from 0                       |
| `IndexFrom1<Of, T, B>` | a position as printed on a board, from 1         |
| `Seq<Of, T>`        | a [[sequence number]] that wraps                    |

The book's [Indices and sequence numbers](https://exact.vhrd.tech/points/indices/) page covers the algebra.

## On the wire

All three are transparent: their bytes are the number's, and the table is only in the type.

```rust
--8<-- "ww_si/tests/book_depth_wire.rs:indices"
```

An `IndexFrom1` refuses 0 on decode, and every bounded one a number outside its [[bounds]]. The [conformance corpus](../serdes/conformance.md) holds the `stdlib.si.index.*`, `stdlib.si.index_from_1.*` and `stdlib.si.seq.*` cases.

## In the model and in tools

In the API model they are instances of `Index` and `IndexFrom1` with `[Of, T, B]`, and of `Seq` with `[Of, T]`. So a [[client]] knows what a number counts. `ww` and the [[dynamic client]] show them with it:

| Value              | Shown                 |
|--------------------|-----------------------|
| an index           | `#3 (Sample)`         |
| a position from 1  | `#2 (Item, from 1)`   |
| a sequence number  | `seq 41 (Frame)`      |

A number written into one is checked against its type, its [[bounds]] and the 0 of an `IndexFrom1` before it is sent. See [writing a value](units_in_tools.md#writing-a-value).
