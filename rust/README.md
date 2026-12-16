# `rust/` — Novamp OS Rust Foundation Workspace

Pure Rust (edition 2021, MSRV **`1.64.0`**) workspace containing host-testable core primitives and a read-only diagnostics CLI.

## Why MSRV `1.64.0` and zero external dependencies?

AOSP Android 13 ships `prebuilts/rust` at **`rustc 1.64.0`** (`refs/tags/rustc-1.64.0`) and builds native modules through **Soong (`Android.bp`)**, without automatic `crates.io` fetching. Keeping Phase 1 crates `std`-only and `1.64.0`-compatible guarantees the exact same source compiles in both:

- **Host CI (Cargo):** `cargo fmt`, `cargo clippy`, `cargo test`, and MSRV `1.64.0` verification on free GitHub Actions runners.
- **AOSP 13 (Soong):** `rust_library`, `rust_test_host`, and `rust_binary` definitions included in `Android.bp`.

> **Honest status note:** The `Android.bp` files follow documented AOSP 13 Soong conventions, but have **not** yet been parsed or compiled by `soong_ui` inside an AOSP tree (scheduled for Phase 2).
>
> **Note on `Cargo.lock`:** No `Cargo.lock` is committed yet because `cargo` is not installed in the Phase 1 sandbox and these crates have zero external dependencies. Commit a `cargo`-generated `Cargo.lock` once external crates or local AOSP/Cargo generation is introduced.

## Crates

| Crate | Kind | Purpose |
| --- | --- | --- |
| `novamp-core` (`libnovamp_core`) | Library (`#![forbid(unsafe_code)]`) | Device metadata (`tulip`/`twolip`), Linux `/proc`/`/sys` parsers (`meminfo`, `loadavg`, thermal zones), advisory memory pressure policy |
| `novamp-diag` | Binary (`#![forbid(unsafe_code)]`) | Read-only diagnostics CLI reading `/proc/meminfo` & `/proc/loadavg` (or fixture files) in `text` or `json` format |

## Usage (requires Rust >= 1.64.0)

```sh
cd rust
cargo test --workspace
cargo run -p novamp-diag -- --device
cargo run -p novamp-diag -- --format json
```
