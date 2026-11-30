---
level: advanced
---

# ww_version

`ww_version` is SemVer for `no_std` targets. A nibble-packed `Version` and `FullVersion` compile into every `#[ww_trait]` and `#[ww_api_root]` to identify an API's crate and version on the wire. `CompactVersion` identifies it more cheaply once it has a [global type id](../nomicon/addressing_paths.md).

The crate is `no_std` by default and depends only on `shrink_wrap`. The `ww_global` ledger assigns the ids and depends on `ww_version` for their type.

```toml
[dependencies]
ww_version = "0.2"
```

## Types

| Type                | Holds                                                                                   |
|---------------------|-----------------------------------------------------------------------------------------|
| `Version<'i>`       | `major`, `minor`, `patch` as `UNib32`; optional `pre` and `build` strings               |
| `FullVersion<'i>`   | `crate_id` and a `Version`: an API crate's identity, as on crates.io                    |
| `CompactVersion`    | a `GlobalTypeId` and `major`, `minor`, `patch`: stands in for a `FullVersion`           |
| `GlobalTypeId`      | `id: UNib32`, a crate's or trait's id in the `ww_global` ledger                         |
| `VersionTriplet`    | `major`, `minor`, `patch`, no crate name, for comparing                                 |
| `WireVersion`       | `line` and `revision`, an API's [wire version](../evolution/versions.md#the-wire-version) |
| `ApiHashPair<'i>`   | `no_docs` and `with_docs`, two hashes of an `ApiBundle`                                  |
| `ApiHash<'i>`       | one hash value, shown as hex                                                            |

All are `final_structure`. `pre` takes part in compatibility checks and `build` is metadata only. Enabling `std` adds [[owned]] `*Owned` forms, with `String` instead of `&str`.

## Hashes of an API

`ApiHashPair` lets a [[client]] detect any change to the API, not only the ones that bumped the version. It can still drop doc strings to save flash, and fall back to a cached full `ApiBundle` for compatibility checks. See [`ww_self`](../nomicon/model_bundle.md).

## Compatibility checks

`is_protocol_compatible` is SemVer's own rule:

- from 1.0 on, two versions are compatible when `major` matches;
- below 1.0, `minor` must match too, the project's own convention;
- `pre` is not compared, since the rule asks whether two can talk, not whether they are one build;
- `FullVersion` also needs the same `crate_id`, and `CompactVersion` the same `gid`.

```rust
--8<-- "ww_version/tests/book_version.rs:compatible"
```

These are crate-version rules. Global trait paths use them to find a reusable trait of a compatible crate version.

## The wire version

Link setup doesn't use them. It decides on the user API's `WireVersion` with `same_line` (EVO-25), so a crate's breaking bump that keeps the wire still connects.

```rust
--8<-- "ww_version/tests/book_version.rs:wire"
```

`Display` and `FromStr` have that one form. Anything else is refused with a `WireVersionError` that says why:

```ww
--8<-- "docs/generated/ww_version/wire_version_errors.txt"
```

Line 0 is the [[design line]] (EVO-41): an API still being designed. Breaks need no new line there, no [[snapshots]] are saved, and `#[since]` is refused.

`#[ww_api_root]` emits a `<TRAIT>_WIRE_VERSION` const from the crate's `[package.metadata.wire_weaver] wire = "w2.3"`, and `#[since]` names one.

## Features

| Feature  | What                                                                                      |
|----------|-------------------------------------------------------------------------------------------|
| `std`    | (default) owned `*Owned` variants, and a `hex`-based `Display` for `ApiHashOwned`          |
| `defmt`  | `defmt::Format` on the borrowed types                                                     |
| `serde`  | `Serialize` and `Deserialize`: owned types for `Version` and `FullVersion`, `CompactVersion` and `VersionTriplet` directly |
| `semver` | conversions to and from `semver::Version` for `VersionOwned`                              |

The bytes are on the next page: [versions on the wire](version_on_the_wire.md).
