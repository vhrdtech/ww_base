# ww_base changelog

The base types and identity crates of WireWeaver were developed in the wire_weaver repository (part of the time
under `ww_stdlib/`) and moved here in November 2026 with their history, API snapshots, docs pages and feature items.
Each crate keeps its own detailed changelog (`<crate>/CHANGELOG.md`); this file has one summary line per change.

## Unreleased

### ⚠️ Breaking

- Repository: ww_crc, ww_date_time, ww_error, ww_global, ww_keyed, ww_numeric, ww_si and ww_version live in vhrdtech/ww_base; take them by git from there.
- shrink_wrap and exact_units come by git from romixlab/shrink_wrap and romixlab/exact_units.
- Takes exact_units 0.3.4: one number format and exact rounding; snapshots saved again, replaced types kept.
- ww_error: `CommonError` details are `Detail`, text or a device's typed value; wire `w2.0` (STD-138, EVO-102).

### 🚀 Features

- ww_si, ww_numeric, ww_error: the types with hand-written encoders have a wire hash (STD-150).
- ww_version: `GlobalTypeId` implements `Debug` (CBUS-1).
- ww_global: `ww_panel::Panels` takes id 160 (STD-153).
- ww_global: 56-59 reserved for Chorus's own bus roles; Chorus test fixtures take 517-518 (CBUS-1).
- ww_global: project API traits take hand-assigned ids, up to 63 for hot bus frames; 1024-4095 reserved (SRV-61).
- ww_usb_id: new crate, one USB device identity (`UsbId`, `UsbSerial`, `UsbPath`, `UsbDevice`, `UsbMatch`) for every repository (STD-139).
- ww_global: `ww_log::LogText` takes id 2^30 instead of a short one (API-20).
- ww_global: `LastReset`, `UserInfo`, `Counters` and `Inventory` move from 1-byte ids to 144-147 (API-20).
- ww_global: `ww_pixels::PixelStrip` takes id 152 (API-20).
- docs: the ww_si, exact_units, points and ww_error pages split by level into 9 Basic and 16 Advanced pages, with compiled examples and golden outputs (DOC-19).
- docs: the units chapter of the Advanced level rewritten on compiled examples, with new pages on origins, references, transfer curves, time unwrapping, integers, date-time sizes and version bytes (DOC-20).
- docs: stale byte counts fixed: `Dim` of `Volt` is 20 bytes, a `Magnitude` of a degree 15, a pound 18 (DOC-20).

### 🐛 Fixes

- ww_numeric: the wire hash of `NumericValue`, and of every `Quantity`, no longer depends on the enabled number types (STD-150).
- ww_error: `Detail::text` links no `core::fmt`: 4.5 KB less flash in a firmware that cuts texts (STD-138).
- ww_global: the README's id table lists the test fixture ids 514-516, checked by a test.
- ww_error: `WriteDetail` has no `Debug` supertrait, so a typed detail links no `Debug` code in firmware (STD-138).
- ww_si: `tree::quantity` writes 9000 centidegrees as `90 °`, as `Fixed` does, not `9000 c°` (STD-37).
- Takes exact_units 0.1.1 (cf60c92) and shrink_wrap ebc7a7b; ww_si, ww_error and ww_date_time snapshots re-saved (STD-37).
- docs: the version and timed pages link the new places of two WireWeaver book pages (DOC-20).
- docs: the error and number pages mark glossary terms, keep sentences short and name the next page (DOC-17).
- ww_error: the crate doc example builds again (STD-16).
- ww_global: a ledger id above `u32::MAX` fails the build instead of wrapping (API-20).

### ⚙️ Miscellaneous Tasks

- ww_global: `convert_case` build-dependency raised 0.11 to 0.12, matching wire_weaver (P2401#17dec-2332).

