---
level: advanced
---

# Time points on the device

A [[stream]] item's time is a [[point]] on the device's clock, and the clock wraps. This page picks the type and shows the device side. The host side is [the full time](time_unwrapping.md).

## Which time point

`Tm` is any `TimePoint`: a `Point<O, Fixed<Second, P, T>>` of a linear [[origin]] in seconds, in integer [[steps]] `P` stored in an integer `T`, without [[bounds]]. The type fixes the step and the storage, per [[stream]].

Pick the one that holds the longest silence between two items of a stream, at the device's resolution:

| `Tm`                                               | Wraps after | Longest gap the host bridges |
|----------------------------------------------------|-------------|------------------------------|
| `DeviceMillis<u16>`                                | 65.5 s      | 32.7 s                       |
| `DeviceMicros<u32>` (default)                      | 71.6 min    | 35.8 min                     |
| `Point<DeviceBoot, Fixed<Second, Pow2<-15>, u32>>` | 36.4 h      | 18.2 h                       |
| `DeviceMillis<u32>`                                | 49.7 days   | 24.8 days                    |
| `DeviceMicros<u64>`                                | never       | no unwrapping needed         |

A device that keeps a known time scale sends it the same way: `UnixMicros<u64>` for one that keeps UTC. A device whose resolution changes at run time picks one `Tm` fine and wide enough for all of it. A `u32` column in a `Series` costs less than a [[prefix]] and a number tag on every item.

A batched stream picks its `Tm` with [`batched(time = ..)`](../advanced/batched_streams.md).

## Steps on the device

On the device only the wrapping operations of `TimePoint` are used:

| Call                | Gives                                                              |
|---------------------|--------------------------------------------------------------------|
| `t.wrapping_add(dt)` | `t` plus a step, wrapping like the clock                          |
| `t0.steps(dt)`      | `t0`, `t0 + dt`, `t0 + 2·dt`, .., wrapping                          |
| `TimePoint::low(full)` | the low bits of a full reading of the clock                     |

`dt` is a `TimeStep<Tm>`: `Fixed<Second, Micro, u32>` for the default. A plain `+` of a `u32` [[point]] panics in a debug build once the clock wraps.

```rust
--8<-- "ww_si/tests/book_depth_runtime.rs:steps"
```

The test takes 32 samples 40 µs apart, the first at 4 294 967 000 µs. The ninth lands at 24 µs, past 2³² µs.
