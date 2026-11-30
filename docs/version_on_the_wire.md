---
level: advanced
---

# Versions on the wire

A version is sent often, so it is small. This page shows the bytes, and how generated code builds a version from the crate that uses it.

## The bytes

`Version` packs `major`, `minor` and `patch` as `UNib32`: one nibble each below 8. The two `Option` presence flags for `pre` and `build` move next to them with [`#[flag]`](../serdes/showcase_flags.md#moving-a-flag-next-to-other-small-fields).

--8<-- "docs/generated/ww_version/bytes.md"

So `0.1.2` with no pre-release or build metadata is 2 bytes. A fully populated version only grows by the bytes its `pre` and `build` strings need.

`final_structure` on every type here means no reverse length is written for the type when it is the last field of something else. See [size assumptions](../serdes/size_assumptions.md).

## What a request carries

`ww_client_server`'s `Request` and `Event` use a `CompactVersion` to address a global trait by id. That costs 2 extra bytes when every number is 7 or less.

They fall back to a `FullVersion` only to call into an arbitrary crates.io trait by name. See [`ww_client_server`](../nomicon/wire_request.md).

## Reading the current crate's version

`Version`, `FullVersion` and `CompactVersion` all have a `const fn new(..)`, and `Version::full` takes `pre` and `build`. Code that uses WireWeaver's codegen rarely builds one directly.

Two macros do it from the calling crate's `Cargo.toml` at compile time:

| Macro                           | Expands to                                                  |
|---------------------------------|-------------------------------------------------------------|
| `ww_api::full_version!()`       | a `FullVersion` from `CARGO_PKG_NAME` and `CARGO_PKG_VERSION_*` |
| `ww_api::compact_version!(Trait)` | an `Option<CompactVersion>`                                |

`#[ww_trait]` and `#[ww_api_root]` use exactly these to emit `<TRAIT>_FULL_GID: FullVersion` and `<TRAIT>_COMPACT_GID: Option<CompactVersion>` next to every [[API trait]].

`compact_version!` looks the trait up by crate and trait name in the `ww_global` registry. It returns `None` when the registry has no id, and `compact_version!()` gives the crate's own id. See [addressing](../nomicon/addressing_paths.md).

The next chapter, [Evolution in depth](../evolution/versions.md), shows how versions and [[wire lines]] decide which changes an API may make.
