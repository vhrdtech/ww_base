## Unreleased

### ⚠️ Breaking

- Repository: ww_error lives in [vhrdtech/ww_base](https://github.com/vhrdtech/ww_base) with its history; take it by git from there, not from wire_weaver.
- `HasCommon` is gone (STD-16): a common error is no variant of an API's error enum; it travels beside the API's error, see `ww_api::Error` and `docs/api/errors.md#common-errors`.
* `CommonError::InvalidArgument::arg` is `ww_si::Index<ww_si::units::Argument, u8>` instead of a bare `u8` (AGENTS.md
  "Numbers are typed"): same byte on the wire, so every API embedding `CommonError` through `#[common]` shows the
  new type in its model with no source change of its own; a caller that builds `InvalidArgument` by hand writes
  `Index::new(n)` instead of the bare number. Depends on `ww_si` (`counting`) now.
- `CommonError` text fields are `Detail::text(..)`, capped at 64 bytes, not `MaxLen`; wire line `w2.0` (STD-138, EVO-102).

### 🚀 Features

- `RawDetail` has a wire hash (STD-150).
- `CommonError<'i, D>` carries a device's typed detail; `RawDetail`, `as_raw()`, `typed::<D>()` (STD-138).
- `to_raw()`, `as_borrowed_with()`, `Detail::as_text()` and `DetailOwned::as_text()` move between detail forms (STD-138).
- `CommonError::DOCS` (variant names and doc lines in discriminant order) and `name()` on `CommonError` and `CommonErrorOwned` (STD-16): tools name a common error without the crate's definition.
- `CommonError::make_owned()` (`std`): the same error owning its strings (STD-16).
* New crate (STD-16): `CommonError` (`Unsupported`, `InvalidArgument { arg, reason }`, `InUse { by }`, `Busy`,
  `WrongState { reason }`, `NoPower { rail }`, `Refused { reason }`, `Timeout`, `Fault { code }`) with bounded
  strings, `Display` and `core::error::Error` from each variant's doc line, and the `HasCommon` trait the
  `#[common]` variant attribute of `#[derive_shrink_wrap]` implements. Re-exported as
  `wire_weaver::prelude::CommonError`.
* Wire version `w1.0` of its own (EVO-26), in `Cargo.toml` as `[package.metadata.wire_weaver] wire = "w1.0"`: `#[since]` in this crate names its revisions, and a Rust-only break of the crate no longer touches the wire line of the APIs using it. The snapshot carries it (`wire`, `ext_wire`), so its hash changed.
- Docs: `ww_error.md` splits into the shared list, the use in an API and the `#[errors]` lists; examples come from `tests/book_errors.rs` (DOC-19).

### 🐛 Fixes

- `Detail::text` cuts a text without `core::fmt` and its Unicode tables: 4.5 KB less flash (STD-138).
- `WriteDetail` has no `Debug` supertrait, so a typed detail links no `Debug` code in firmware (STD-138).
- The crate doc example builds: its error enum takes the `borrowed` directive.
