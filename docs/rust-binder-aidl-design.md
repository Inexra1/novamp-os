# Rust Binder & AIDL Integration Design (Android 13)

> **Scope:** Phase 4 update — `novamp-core::system_info`, extended `INovampDiagnostics.aidl`, Soong-only `novamp-diagd` (`#![forbid(unsafe_code)]`), `system/init/novamp_diagd.rc` (`user system`), and enforcing `system/sepolicy/private/` draft files are now checked in. **Status:** `novamp-core` is Cargo-unit-tested; `novamp-diagd`, AIDL, and SELinux policy are **NOT yet compiled under AOSP 13 Soong / `aidl` / `checkpolicy`**. Strict safety rule: read-only diagnostics only — never kernel memory modification, process killing, background polling, or aggressive RAM cleaning.

## 1. Current Rust foundation (preserved)

- `rust/novamp-core/` (`libnovamp_core`): `#![forbid(unsafe_code)]`, zero external crates, MSRV `1.64.0` (matches AOSP 13 `prebuilts/rust`). Provides `device`, `diagnostics`, `policy`, and Phase 2 `camera` modules.
- `rust/novamp-diag/` (`novamp-diag`): read-only CLI (`text` / `json`) for local inspection via `adb shell` or host tests.
- Android 13 Treble placement: `system_ext_specific: true`, `vendor_available: false` — stays strictly on the system/system_ext side, avoiding premature vendor/VNDK ABI coupling.

## 2. Why pure AOSP AIDL + `libbinder_rs` (no custom IPC)

On Android 13 (`android-13.0.0_r75`), Soong natively builds AIDL interfaces with a Rust backend (`backend.rust.enabled: true`):

- Typed, versioned IPC usable from both **Kotlin/Java apps** (`NovampSettings`, `NovampMonitor`) and **Rust services**.
- Compatible with standard SELinux `service_manager` access controls.
- Avoids sockets, custom daemons, JNI boilerplate, or root shell calls from UI apps.

## 3. Proposed read-only interface: `INovampDiagnostics`

Draft interface lives in [system/aidl/README.md](../system/aidl/README.md) and [system/aidl/org/novamp/diagnostics/INovampDiagnostics.aidl](../system/aidl/org/novamp/diagnostics/INovampDiagnostics.aidl):

- `getTargetCodename()` -> `String` (returns `"tulip"`)
- `getAvailableMemoryPercent()` -> `int` (non-invasive snapshot parsed from `/proc/meminfo` via `novamp-core`)
- `getMemoryPressureLevel()` -> `int` (maps to `novamp_core::policy::MemoryPressure` advisory level — **does NOT kill apps**)
- `getLoadAverageSummary()` -> `String` (on-demand read from `/proc/loadavg`)

### Backend configuration (Android 13 Soong)

- **`stability:`** omit `"vintf"` (platform/`system_ext` interface only; avoids unnecessary vendor ABI freeze!).
- **`java`:** enabled (`platform_apis: true`, or standard SDK if exposed only to signed privileged system apps — confirm in Phase 3).
- **`rust`:** enabled (`libbinder_rs` + generated `org.novamp.diagnostics-rust` crate because `system/aidl/Android.bp` sets `unstable: true`; switch to `-V1-rust` only after freezing a versioned interface in Phase 4).
- **`cpp` / `ndk`:** disabled until a concrete native C++ consumer exists.

## 4. Lifecycle & SELinux security model (Phase 3)

- **On-demand / minimal footprint:** Register as a lazy or lightweight single-threaded/bounded-pool service under `user system` / `group system readproc` (NOT `root`!), keeping RSS minimal on 4 GB RAM.
- **No background polling loops:** Compute `/proc/meminfo` and `/proc/loadavg` **only** when a caller invokes the AIDL method.
- **SELinux policy (enforcing):**
  - Dedicated `novamp_diag_service` domain (`type`, `domain`, `init_daemon_domain`).
  - Grant `read` only to `proc_meminfo` and `proc_loadavg` plus `binder_use`/`add_service`.
  - Allow only `novamp_settings_app` and `novamp_monitor_app` (or `system_app` gated by signature permission `org.novamp.permission.READ_DIAGNOSTICS`) to `find` the service.
  - Zero `kill`, `sys_admin`, `sys_ptrace`, or write permissions to `/proc/sys/vm/*` or `/sys/module/lowmemorykiller/*`.

## 5. Why we avoid rewriting Android core services in Rust

Rewriting `system_server`, `ActivityManager`, or `lmkd` in Rust would break AOSP 13 compatibility, multiply maintenance burden, and violate project constraints. Novamp OS uses Rust surgically for deterministic, memory-safe parsing, diagnostics, policy evaluation, and optional native helpers for the 6 Novamp apps.
