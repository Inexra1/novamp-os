# `apps/` — Novamp OS Application Suite (6 Apps Only)

Practical Android 13 implementation boundaries and integration contracts for the **6 scoped Novamp OS applications**. Per project rules, **no empty app code stubs** (`MainActivity.kt`, placeholder manifests, etc.) are created before Phase 4/5 implementation begins.

> **Scope constraint:** **Novamp Music is explicitly excluded** and rejected by `build/scripts/validate_repo.py`.

| # | App | Package ID | Soong module | Layer split | Target SDK | MVP scope |
| --- | --- | --- | --- | --- | :---: | --- |
| 1 | **Novamp Browser** | `org.novamp.browser` | `NovampBrowser` | Kotlin/Java + System `WebView`; optional Rust URL/filter lib | 33 | Single-window tabs, bookmarks, host blocklist, tab discard |
| 2 | **Novamp Files** | `org.novamp.files` | `NovampFiles` | Kotlin/Java + SAF; optional Rust hashing/copy helper | 33 | Browse/copy/move/delete/SHA-256 on demand (no background crawler) |
| 3 | **Novamp Camera** | `org.novamp.camera` | `NovampCamera` | Kotlin/Java + Camera2/`MediaCodec`; selective C/C++ NDK path | 33 | **`1080p30` baseline, `720p30` fallback, gated `1080p60`/`1440p30` (NO 4K)** |
| 4 | **Novamp Settings** | `org.novamp.settings` | `NovampSettings` | Kotlin/Java `system_ext` companion + RRO (no AOSP fork) | 33 | OS version honesty, read-only `INovampDiagnostics` info, safe toggles |
| 5 | **Novamp Monitor** | `org.novamp.monitor` | `NovampMonitor` | Kotlin/Java on-demand UI + `INovampDiagnostics` (`rust`) | 33 | Read-only memory/load/camera-budget viewer (NO RAM cleaner/killer) |
| 6 | **Novamp Notes** | `org.novamp.notes` | `NovampNotes` | Kotlin/Java offline-first UI + optional Rust Markdown/IO lib | 33 | Plain-text/Markdown notes, atomic writes, SAF export |

## Common Android 13 integration rules

- `system_ext_specific: true` (or `product_specific: true` for unprivileged user apps like Browser, Files, Notes).
- `minSdkVersion` / `targetSdkVersion` = **33** (Android 13).
- Zero analytics, zero ad SDKs, zero persistent background services unless strictly justified.
- Never include kernel-tuning toggles, SELinux bypasses, process killers, or fake hardware presets.
- Privileged AIDL access (`INovampDiagnostics`) restricted to `NovampSettings` and `NovampMonitor` via signature permission `org.novamp.permission.READ_DIAGNOSTICS`.
