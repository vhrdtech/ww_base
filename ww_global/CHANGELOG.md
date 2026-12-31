## Unreleased

### ⚠️ Breaking

- Repository: ww_global lives in [vhrdtech/ww_base](https://github.com/vhrdtech/ww_base) with its history; take it by git from there, not from wire_weaver.
* `GlobalTypeId` moved to `ww_version`: use `ww_version::GlobalTypeId`. `ww_global` keeps the ledger, `trait_hash` and the id constants, and depends on `ww_version`. Its `std`, `defmt` and `serde` features are gone. Same wire.
* Global ids are `GlobalTypeId` instead of `UNib32`.
* Id 0 follows its crate's rename (STD-26): `ww_log_bare_metal` is `ww_log` now, the constant `WW_LOG_BARE_METAL`
  is `WW_LOG`. Same id, same wire.

### 🚀 Features

* `ww_panel::Panels` takes id 160: the panels that a device or a program describes (STD-153).
* `ww_lifecycle::LifecycleInfo` takes id 148: what a device shows of held levels (STD-149).
* `ww_chorus_api::BusNode` and `Allocator` take ids 56-57, Chorus's discovery roles; 58-59 stay reserved (CBUS-2).
* Ids 56-59 reserved for Chorus's own bus roles; fixtures `chorus_bus_api::Joint` and `Imu` take 517-518 (CBUS-1).
* Project API traits take hand-assigned ids like the stdlib's, up to 63 for hot bus frames; 1024-4095 reserved (SRV-61).
* `trait_hash(crate_id, trait_name)`: the 32-bit FNV-1a hash of a trait's crate and name (SRV-53), a `const fn`. A server without introspection finds the trait a `GlobalFull` path names by it, codegen refuses an API in which two traits hash the same.
* `WW_CLIENT_SERVER` global id (513).
* `ww_log::LogText` takes id 2^30, the first of 11 nibbles: text logs don't need a short id (API-20).
* `LastReset`, `UserInfo`, `Counters` and `ww_dfu::Inventory` take ids 144-147: rare reads whose payload outweighs the id (API-20).
* `ww_pixels::PixelStrip` takes id 152 (API-20).
* Trait ids (API-20): one id per `crate::Trait` for every public trait in `ww_stdlib`, in the same number space as
  the crate ids (0-7 `ww_log` and `ww_log::LogDefmt`, 8-63 device contract and common IO, 64-511 the rest, 512+ link
  and protocol crates). `wire_weaver_gid.json` has a new format: `ids` entries with `crate` or `trait`, `aliases`,
  `retired`, plus `reserved` ranges and `no_id`.
* `ENTRIES`, `RESERVED`, `NO_ID` tables and `trait_id`, `crate_id`, `entry` lookups (`Entry`, `EntryKind`).
* `assigned_ids.lock`, the append-only record of every id ever assigned, checked by a test (`just gid-lock` appends).
* Wire version `w1.0` of its own (EVO-26), in `Cargo.toml` as `[package.metadata.wire_weaver] wire = "w1.0"`: `#[since]` in this crate names its revisions, and a Rust-only break of the crate no longer touches the wire line of the APIs using it. The snapshot carries it (`wire`, `ext_wire`), so its hash changed.

### 🐛 Fixes

* The README's id table lists the test fixture ids 514-516; a test keeps the table equal to the registry.
* The build refuses a ledger id above `u32::MAX` instead of wrapping it onto a smaller id (API-20).

### ⚙️ Miscellaneous Tasks

* `convert_case` build-dependency raised 0.11 to 0.12, matching wire_weaver_core/derive (P2401#17dec-2332).
* `build.rs` writes into `OUT_DIR` instead of overwriting `src/lib.rs` on every build.
* Moved from `ww_stdlib` into the `wire_weaver` repo root, `repository` now points to `vhrdtech/wire_weaver`.

## [0.1.1] - 2026-01-07

### ⚙️ Miscellaneous Tasks

* Bump shrink_wrap version to 0.1.2

## [0.1.0] - 2026-01-07

### #️⃣ Assigned IDs

* ww_log_bare_metal: 0
* wire_weaver_usb_link: 512