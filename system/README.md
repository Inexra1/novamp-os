# `system/` — Novamp OS System Layer Integration (Planned)

This directory is reserved for Novamp OS system-layer integration added in Phase 2 and Phase 3, keeping modifications isolated from core AOSP projects:

- **Init definitions (`.rc`):** Service startup files for `novamp-cored` and scheduled diagnostics (placed in `/system_ext/etc/init/`).
- **SELinux policy:** Dedicated minimal-privilege domains and read-only `/proc` / `/sys` rules for Novamp Rust daemons (enforcing mode preserved).
- **AIDL interfaces:** Versioned `aidl_interface` definitions enabling both `java` and `rust` backends (`backend: { rust: { enabled: true } }` is required on Android 13).
- **RRO overlays:** Runtime Resource Overlays for Novamp branding and UI tuning without invasive forks of `frameworks/base`.

No stub `.rc`, fake SELinux policy, or mock AIDL files are added before Phase 2 AOSP tree integration. See [docs/architecture.md](../docs/architecture.md).
