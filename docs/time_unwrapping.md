---
level: advanced
---

# The full time on the host

A [[stream]] item holds only the low bits of the device's clock. The host gets the full time back with a `TimeUnwrapper<Tm>`. Its result is `TimePoint::Full`, which is `DeviceMicros<u64>` for the default.

## Unwrapping

The unwrapper takes each [[point]] as the one closest to the previous point with the same low bits. So the unwrapper needs a start:

| Start                    | Means                                                       |
|--------------------------|-------------------------------------------------------------|
| `new(now)`, `anchor(now)` | a full reading of the same clock                           |
| `default()`              | the first point as is, and counts on from there            |
| `restart()`              | starts over, for a device whose clock restarted            |

Use one unwrapper per [[stream]].

```rust
--8<-- "ww_si/tests/book_depth_runtime.rs:unwrapper"
```

The typed [[client]] does this for a batched stream of [[Timed]] items. They carry `t: Option<DeviceMicros<u64>>`.

## Onto another scale

`t.against(boot)` places a full `DeviceBoot` [[point]] on another scale. Here `boot` is where the device booted on that scale, a `UnixMicros<u64>`.

The result is exact: an offset only. It is right for a device whose clock was set or steered. A device clock that runs at its own rate goes through a clock sync fit first.

## In a series

In a `Series`, `t` is a column like any other. 32 `Timed<Volt>` samples at a 40 µs clock are 21 bytes. See [series](../serdes/series.md).
