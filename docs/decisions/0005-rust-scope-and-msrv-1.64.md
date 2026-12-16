# ADR-0005: Use std-only Rust (edition 2021, MSRV `1.64.0`) with Cargo + Soong dual build

- **Status:** Accepted (Phase 1)
- **Date:** 2026-12-16

## Context

Novamp OS specifies Rust as the primary language for custom system components while preserving AOSP Android 13 compatibility. AOSP Android 13 ships `prebuilts/rust` at `rustc 1.64.0` (tag `refs/tags/rustc-1.64.0`), builds platform modules with **Soong (`Android.bp`)**, and does not automatically fetch arbitrary crates from `crates.io`.

## Decision

1. Write Phase 1 custom Rust crates (`novamp-core`, `novamp-diag`) in **Rust 2021 edition**, pinning **MSRV `1.64.0`**, with `#![forbid(unsafe_code)]` and **zero external crate dependencies**.
2. Maintain both `Cargo.toml` (for fast, free host CI with `rustfmt`, `clippy`, `cargo test`, and MSRV `1.64.0` verification) and Soong `Android.bp` manifests side by side.
3. Explicitly do **not** claim `Android.bp` files have been evaluated by Soong until Phase 2 syncs an AOSP tree.
4. For future Binder/AIDL services, depend only on crates built into AOSP 13 (`libbinder_rs`, generated `aidl_interface` `-rust` crates, `liblogger`, etc.) behind well-isolated targets so pure core logic remains host-testable.

## Consequences

- Free GitHub Actions CI can continuously validate formatting, static analysis, unit tests, and Android 13 `rustc 1.64.0` compatibility without downloading AOSP.
- Post-1.64 Rust features (`let ... else`, `OnceLock`, `is_some_and`, etc.) are prohibited in `novamp-core` / `novamp-diag` unless AOSP's Rust prebuilt is upgraded.
- No `Cargo.lock` is hand-fabricated in Phase 1 (because `cargo` is unavailable in the sandbox and there are zero external dependencies); commit a generated `Cargo.lock` once external crates or local `cargo` generation is introduced.
