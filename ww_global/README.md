# Global id registry

![Crates.io Version](https://img.shields.io/crates/v/ww_global)

A request can call a reusable trait wherever it sits in a device's API, without knowing the device's API: it names the
trait instead of a path (`PathKind::GlobalFull`, the crate name, version and trait name). That takes 8 to 16 bytes or
more on the wire. For common traits this registry assigns a small number instead, and the request carries the id
and version numbers only (`PathKind::GlobalCompact`), 2 bytes and up. See
[resources addressing](https://vhrdtech.github.io/wire_weaver/api/addressing/).

## Rules

- One id per trait, keyed `crate::Trait`, in the same number space as the crate ids (a few crates have one too:
  `ww_log`'s id names its types in recorder tracks, link and protocol crates carry theirs in `CompactVersion`).
- The registry takes the standard library's traits and the API traits of vhrdtech and romixlab projects (the
  framework's test fixtures included), by hand in the same way. A trait sent in hot bus frames gets an id up to 63:
  one byte on the wire (SRV-61). Traits of other projects wait for their own range (SRV-102).
- Ids live only in `wire_weaver_gid.json` and are assigned by hand. Code never carries the number: the codegen
  looks a trait's id up by crate and trait name, so moving it to another module, reordering traits or adding a
  sibling trait changes nothing.
- A rename or a move to another crate keeps the id: the new name becomes the key, the old one goes into `aliases`.
- Ids are never reused: a removed trait stays in the file with `"retired": "<why, when>"`.
- `assigned_ids.lock` is the append-only record of every id ever assigned; after adding an id, run `just gid-lock`.
  A test (`tests/registry.rs`) fails when an id changes or vanishes, on duplicates and on an id in a reserved range;
  WireWeaver's standard library fails its own test when one of its public `#[ww_trait]`s has no id (or isn't in
  `no_id`). A repository with registered traits checks in its own test that each one still exists (WireWeaver's
  `tests/global_ids`).

## Ranges

Ids are `UNib32` on the wire, so small numbers are shorter: `0..=7` take one nibble, `8..=63` one byte, `64..=511`
1.5 bytes, `512..=4095` 2 bytes; `2^30` and up take 11 nibbles, the most a `UNib32` has.

| Ids       | For                                                                                               |
|-----------|---------------------------------------------------------------------------------------------------|
| 0-7       | `ww_log` (crate) and `ww_log::LogDefmt` only; 2-7 stay free until real use shows a trait is requested globally a lot |
| 8-63      | the device contract and common IO: firmware and board info, identity, firmware update, clock, indication, GPIO, UART, I2C, SPI, CAN, ADC, PWM; a project's traits sent in hot bus frames; 56-59 Chorus's own bus roles (56-57 discovery, 58-59 reserved: bus time) |
| 64-511    | all other reusable traits and a project's other API traits; 144-151 the device contract read rarely, where the payload outweighs the id (last reset, user info, counters, firmware inventory, held levels) |
| 512-1023  | link and protocol crates; the framework's test fixtures                                           |
| 1024-4095 | reserved for registered traits of other projects (SRV-102)                                        |
| 2^30      | `ww_log::LogText`: the first id of 11 nibbles. A text log spends far more on each record than on the id |

Each family takes a block with gaps left for related traits to come.

## Ids

| Id  | Kind  | Name |
|-----|-------|------|
|   0 | crate | `ww_log` |
|   1 | trait | `ww_log::LogDefmt` |
|   8 | trait | `ww_firmware_info::FirmwareInfo` |
|  10 | trait | `ww_board_info::BoardInfo` |
|  11 | trait | `ww_uid::Uid` |
|  16 | trait | `ww_dfu::BootControl` |
|  17 | trait | `ww_dfu::UpdateNode` |
|  19 | trait | `ww_dfu::Stage` |
|  20 | trait | `ww_dfu::StageBulk` |
|  24 | trait | `ww_timebase::Clock` |
|  25 | trait | `ww_indication::Indication` |
|  32 | trait | `ww_gpio::Bank` |
|  33 | trait | `ww_gpio::Pin` |
|  36 | trait | `ww_uart::Uart` |
|  38 | trait | `ww_i2c::I2c` |
|  40 | trait | `ww_spi::Spi` |
|  42 | trait | `ww_can_bus::Can` |
|  44 | trait | `ww_adc::Adc` |
|  45 | trait | `ww_adc::AdcStream` |
|  48 | trait | `ww_pwm::Pwm` |
|  49 | trait | `ww_pwm::PwmChannel` |
|  56 | trait | `ww_chorus_api::BusNode` |
|  57 | trait | `ww_chorus_api::Allocator` |
|  64 | trait | `ww_memory::Memory8` |
|  65 | trait | `ww_memory::Memory32` |
|  72 | trait | `ww_onewire::OneWire` |
|  80 | trait | `ww_i2c::I2cWatch` |
|  81 | trait | `ww_i2c::I2cMonitor` |
|  88 | trait | `ww_can_bus::CanGroup` |
|  89 | trait | `ww_can_bus::CanTimeTriggered` |
|  90 | trait | `ww_can_bus::CanXl` |
|  96 | trait | `ww_adc::AdcCapture` |
|  97 | trait | `ww_pwm::PwmCapture` |
|  98 | trait | `ww_pwm::PwmCaptureChannel` |
| 104 | trait | `ww_block::BlockDevice` |
| 105 | trait | `ww_sd::SdCard` |
| 112 | trait | `ww_recorder::Recorder` |
| 113 | trait | `ww_recorder::Track` |
| 120 | trait | `ww_logic_analyzer::LogicAnalyzer` |
| 121 | trait | `ww_logic_analyzer::LogicStream` |
| 128 | trait | `ww_signal_generator::PatternGenerator` |
| 129 | trait | `ww_signal_generator::WaveformGenerator` |
| 130 | trait | `ww_signal_generator::WaveformChannel` |
| 136 | trait | `ww_pin_diag::PinDiag` |
| 144 | trait | `ww_firmware_info::LastReset` |
| 145 | trait | `ww_user_info::UserInfo` |
| 146 | trait | `ww_counters::Counters` |
| 147 | trait | `ww_dfu::Inventory` |
| 148 | trait | `ww_lifecycle::LifecycleInfo` |
| 152 | trait | `ww_pixels::PixelStrip` |
| 160 | trait | `ww_panel::Panels` |
| 512 | crate | `wire_weaver_usb_link` |
| 513 | crate | `ww_client_server` |
| 514 | trait | `global_boot_api::Boot` (test fixture) |
| 515 | trait | `global_boot_api::Missing` (test fixture) |
| 516 | trait | `global_fixture_api::GlobalDemo` (test fixture) |
| 517 | trait | `chorus_bus_api::Joint` (test fixture) |
| 518 | trait | `chorus_bus_api::Imu` (test fixture) |
| 1073741824 | trait | `ww_log::LogText` |

## File format

```json
{
  "reserved": [{ "ids": [2, 7], "reason": "..." }],
  "ids": [
    { "id": 0, "crate": "ww_log" },
    { "id": 1, "trait": "ww_log::LogDefmt" },
    { "id": 99, "trait": "new_crate::NewName", "aliases": ["old_crate::OldName"] },
    { "id": 100, "trait": "ww_x::Gone", "retired": "removed in ww_x 0.3 (20 Oct 2026)" }
  ],
  "no_id": ["ww_x::Internal"]
}
```

Each entry has an `id` and exactly one of `crate` or `trait`. `build.rs` turns the file into a const per crate entry
(`WW_LOG`, `WIRE_WEAVER_USB_LINK`, `WW_CLIENT_SERVER`) and the `ENTRIES` table, with `trait_id`, `crate_id` and
`entry` lookups for codegen and tools.

If you create a generic trait that is useful on many devices, open a PR with an id for it.
