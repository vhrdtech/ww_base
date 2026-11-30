---
level: advanced
---

# ww_date_time

`ww_date_time` gives device APIs a compact ISO 8601 date and time. It is nibble-packed, so a date close to now takes few bytes.

`DateTime` is built from a `NaiveDate`, a `NaiveTime` and a `Timezone`. The crate is `no_std` by default and depends only on `shrink_wrap`. An optional `chrono` feature converts to and from `chrono`'s own types, for host code.

Add it to a device [[API crate]]:

```toml
[dependencies]
ww_date_time = "0.1"
```

## Types

| Type            | Is                                                                                          |
|-----------------|---------------------------------------------------------------------------------------------|
| `DateTime`      | `date: NaiveDate`, `time: NaiveTime`, `timezone: Timezone`                                  |
| `NaiveDate`     | `year: Year`, `month: IndexFrom1<Month, U4, Range<1, 12>>`, `day: IndexFrom1<Day, U5, Range<1, 31>>` |
| `Year`          | a signed year, `-262_142..=262_141`                                                         |
| `NaiveTime`     | `secs` since midnight, `0..=86_399`, and `frac`, the nanoseconds, an `Option`               |
| `Timezone`      | `UTC`, which costs 1 bit, or `Other(OtherTimezone)`                                         |
| `OtherTimezone` | `Naive`, no timezone at all, or `FixedOffset { secs }`, from UTC in seconds                 |

All are `self_describing`, and `Timezone` has `ww_repr = u1`. `OtherTimezone` has `ww_repr = u3`, which leaves room for 6 more kinds without breaking compatibility.

The day is not checked against the month. A `frac` is left out when zero, and goes up to 1 999 999 999 only in a leap second, which `NaiveTime::from_hms_opt` checks.

Every type derives `Copy`, `Clone`, `PartialEq`, `Eq`, `PartialOrd`, `Ord` and `Hash`. With `std` each gets an [[owned]] `*Owned` form.

## Construction

```rust
--8<-- "ww_date_time/tests/book_date_time.rs:construct"
```

`from_ymd_hms_utc_opt` is a `const fn`. `from_ymd_hms_naive_opt` is not, since it always picks `Timezone::Other(OtherTimezone::Naive)`. Both return `None` on a field out of range, as `NaiveDate::from_ymd_opt` and `NaiveTime::from_hms_opt` do.

## Printing

`Debug` is written by hand, for output a person reads:

```ww
--8<-- "docs/generated/ww_date_time/debug.txt"
```

The lines are a date, a time, a `DateTime`, and a time with a fraction.

## With chrono

With the `chrono` feature, on by default, `ww_date_time` re-exports `chrono` and converts both ways:

```rust
--8<-- "ww_date_time/tests/book_date_time.rs:chrono"
```

`chrono::NaiveDateTime` becomes a `DateTime` with `Timezone::Other(OtherTimezone::Naive)`. `chrono::DateTime<Utc>` and `chrono::DateTime<FixedOffset>` convert into a `DateTime` only.

## Features

| Feature  | What                                                        |
|----------|-------------------------------------------------------------|
| `std`    | (default) owned `*Owned` variants, via `shrink_wrap/std`    |
| `chrono` | (default) the interop above                                 |
| `defmt`  | `defmt::Format` on the borrowed types, via `shrink_wrap/defmt` |

How big a `DateTime` is: [sizes on the wire](date_time_sizes.md).
