# `rust/` — Selective Safe Rust Components (Android 13 Compatible)

Zero-dependency, `#![forbid(unsafe_code)]`, `std`-only Rust workspace targeting **MSRV `1.64.0`** (matching AOSP Android 13 `prebuilts/rust`).

## Workspace members

| Crate | Soong module | Purpose |
| --- | --- | --- |
| `novamp-core/` | `libnovamp_core`, `libnovamp_core_test` | Host-testable library: `device` (`tulip` profile), `diagnostics` (`/proc/meminfo` & `/proc/loadavg` parsers), `policy` (non-invasive advisory memory pressure), and **Phase 2 `camera`** (verified `tulip` sensor inventory & static SDM636 encoder budget model). |
| `novamp-diag/` | `novamp-diag` | Read-only diagnostics CLI (`text` / `json`): `--device`, `--camera-profiles`, `--meminfo <PATH>`, `--loadavg <PATH>`. |

## Android 13 Soong & Binder/AIDL status

- Both crates share the single `soong_namespace {}` declared in `rust/Android.bp` (`vendor/novamp/rust`), keeping `novamp-diag` -> `libnovamp_core` linking valid under Soong without cross-namespace imports.
- Outputs target `system_ext` (`system_ext_specific: true`), preserving Treble isolation.
- `Android.bp` files have **not yet been compiled with `soong_ui`** (requires a synced AOSP 13 build host in Phase 4).
- Future IPC uses standard AOSP AIDL + `libbinder_rs` — see [docs/rust-binder-aidl-design.md](../docs/rust-binder-aidl-design.md) and [system/aidl/](../system/aidl/README.md).

## Safety invariants (ADR-0005 / ADR-0007)

- `#![forbid(unsafe_code)]` in both crates.
- Zero external crate dependencies (no supply-chain bloat or vendoring burden).
- Read-only diagnostics only — never kills processes, wipes caches, or modifies kernel memory.
