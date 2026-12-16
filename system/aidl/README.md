# `system/aidl/` — Draft Binder/AIDL Contracts

Defines the initial read-only IPC contract between Novamp Rust services and Android framework apps (`NovampSettings`, `NovampMonitor`).

- `org/novamp/diagnostics/INovampDiagnostics.aidl` — Read-only diagnostics interface (`getTargetCodename`, `getAvailableMemoryPercent`, `getMemoryPressureLevel`, `getLoadAverageSummary`).
- `Android.bp` — Soong `aidl_interface` enabling Java (`platform_apis: true`) and Rust (`libbinder_rs`, generating `org.novamp.diagnostics-rust` while `unstable: true`), while keeping `cpp`/`ndk` disabled until needed.

See [docs/rust-binder-aidl-design.md](../../docs/rust-binder-aidl-design.md) for SELinux, lifecycle, and safety rules.
