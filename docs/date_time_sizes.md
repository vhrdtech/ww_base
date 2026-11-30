---
level: advanced
---

# Sizes of a DateTime

A `DateTime` has no fixed width. `Year`, the optional fraction and the `Timezone` are self-describing, so the size depends on how far the year is from 2025 and on which fields are present.

## What changes the size

| Field            | Costs                                                                              |
|------------------|------------------------------------------------------------------------------------|
| `Year`           | a `UNib32` shifted by 2025, so the years close to now take the fewest nibbles      |
| a year before 2025 | masked into the low 19 bits: always the same extra nibbles, however far back     |
| `frac`           | nothing when zero, else 4 more bytes                                               |
| `Timezone`       | 1 bit for UTC, more for `Naive` and `FixedOffset`                                  |

## The bytes

The bytes come from a test, with the date 30 May at 14:00 and a year that varies:

--8<-- "docs/generated/ww_date_time/sizes.md"

The minimum is 4 bytes, 32 bits, for 2025 to 2032 in UTC. The first row is one of those. `ww_date_time`'s own tests check a time of 16:20 against a real `ser_shrink_wrap()` call.

## Choosing

UTC is the preferred zone. It is the cheapest and means one thing everywhere.

A device whose clock was never set to a date should not send a `DateTime`. It sends a [time point](time_points.md) on its own clock, and the host places it on a calendar.
