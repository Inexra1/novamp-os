# `system/aidl/` — Draft Binder/AIDL Contracts

Defines the initial read-only IPC contract between Novamp Rust services and Android framework apps (`NovampSettings`, `NovampMonitor`).

- `org/novamp/diagnostics/INovampDiagnostics.aidl` — Read-only diagnostics interface (`getTargetCodename`, `getAvailableMemoryPercent`, `getMemoryPressureLevel`, `getLoadAverageSummary`).
- `Android.bp` — Soong `aidl_interface` enabling Java (`platform_apis: true`) and Rust (`libbinder_rs`), while keeping `cpp`/`ndk` disabled. Marked `unstable: true` until API freeze in Phase 3.

See [docs/rust-binder-aidl-design.md](../../docs/rust-binder-aidl-design.md) for SELinux, lifecycle, and safety rules.
