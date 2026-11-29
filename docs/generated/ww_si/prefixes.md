| Value | `{}` | `{:#}` | Bytes |
| --- | --- | --- | --- |
| `Volt::milli(3300u16)` | `3300 mV` | `3.3 V` | `12 e4 0c` |
| `Quantity::<units::Byte>::new(Prefix::Kibi, 64u32)` | `64 KiB` | `65536 B` | `93 30 40 00 00 00` |
| `Second of 12345u32 at Pow10(-4)` | `12345·10⁻⁴ s` | `1.2345 s` | `d3 fc 30 39 30 00 00` |
| `Second of 32768u32 at Pow2(-15)` | `32768·2⁻¹⁵ s` | `1 s` | `e3 f1 30 00 80 00 00` |
| `Ratio of 32768u32 at FullScale(16)` | `32768·1/65535` | `0.5000076295109483` | `f3 10 30 00 80 00 00` |
| `Ratio of 5u32 at Unknown(1000)` | `5·<scale 1000>` |  | `8d f1 30 05 00 00 00` |
