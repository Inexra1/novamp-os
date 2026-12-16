# Novamp Settings (`apps/novamp-settings/`)

- **Package / Soong target:** `org.novamp.settings` / `NovampSettings` (`system_ext_specific: true`, `privileged: true`, signature cert, API 33)
- **Status:** Phase 3 integration contract (no empty stubs created)

## Implementation boundary

- **Kotlin/Java UI layer:** Modular `system_ext` companion linked into AOSP Settings via dynamic preference hooks / minimal RRO overlays — **no** full fork of `packages/apps/Settings`.
- **IPC boundary:** Calls read-only `INovampDiagnostics` (`org.novamp.diagnostics` AIDL, Rust backend) gated by signature permission `org.novamp.permission.READ_DIAGNOSTICS`.
- **MVP scope:** Honest build metadata (`AOSP 13`, `tulip`, `VENDOR_SECURITY_PATCH` transparency), link to `NovampMonitor`, read-only camera capability report viewer.
- **Explicitly excluded:** Kernel VM sliders, SELinux-permissive toggle, CPU overclocking, background process killer toggles.
