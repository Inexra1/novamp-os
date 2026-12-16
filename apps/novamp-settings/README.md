# Novamp Settings (`apps/novamp-settings/`)

> **Status:** Phase 2 architecture specification (implementation begins in Phase 3/4).

## Architecture split

- **UI / Framework layer (Kotlin/Java):** Lightweight modular companion app / `system_ext` preferences panel paired with pure AOSP Settings (plus minimal RRO overlays) instead of maintaining a heavy fork of `packages/apps/Settings`.
- **IPC / Rust integration:** Consumes read-only `INovampDiagnostics` over Binder/AIDL ([system/aidl/](../../system/aidl/README.md)) gated by signature permission `org.novamp.permission.READ_DIAGNOSTICS`.

## Scope

- Novamp OS version/base transparency (`AOSP 13`, target `tulip`, patch-level honesty).
- Safe battery/display/camera-capability info views (read-only diagnostics).
- **Explicitly excluded:** toggles that alter kernel VM parameters, disable SELinux, or aggressively kill background apps.
