# `apps/` — Novamp OS Application Suite (6 Apps Only)

Practical Android 13 implementation boundaries and integration contracts for the **6 scoped Novamp OS applications**. Per project rules, **no empty app code stubs** are created — apps without MVP source yet carry contract READMEs only.

> **Updated Phase 4 scope constraint:** Both **`Novamp Files`** and **`Novamp Music`** are **explicitly excluded** and rejected by `build/scripts/validate_repo.py`. The 6th app slot is now **`Novamp Media Player` (`org.novamp.media`)**, implemented as a real Kotlin MVP in `apps/novamp-media/`.

| # | App | Package ID | Soong module | Layer split | Target SDK | Status & MVP scope |
| --- | --- | --- | --- | --- | :---: | --- |
| 1 | **Novamp Browser** | `org.novamp.browser` | `NovampBrowser` | Kotlin/Java + System `WebView`; optional Rust URL/filter lib | 33 | Contract — tabs, bookmarks, host blocklist, tab discard |
| 2 | **Novamp Camera** | `org.novamp.camera` | `NovampCamera` | Kotlin/Java + Camera2/`MediaCodec`; selective C/C++ NDK path | 33 | Contract — **`1080p30` baseline, `720p30` fallback, gated `1080p60`/`1440p30` (NO 4K)** |
| 3 | **Novamp Settings** | `org.novamp.settings` | `NovampSettings` | Kotlin/Java `system_ext` companion + RRO (no AOSP fork) | 33 | Contract — OS version honesty, read-only `INovampDiagnostics` info, safe toggles |
| 4 | **Novamp Monitor** | `org.novamp.monitor` | `NovampMonitor` | Kotlin/Java on-demand UI + `INovampDiagnostics` (`rust`) | 33 | Contract — read-only memory/CPU/thermal/camera-budget viewer (NO RAM cleaner/killer) |
| 5 | **Novamp Notes** | `org.novamp.notes` | `NovampNotes` | Kotlin/Java offline-first UI + optional Rust Markdown/IO lib | 33 | Contract — plain-text/Markdown notes, atomic writes, SAF export |
| 6 | **Novamp Media Player** | `org.novamp.media` | `NovampMedia` | Kotlin + **Media3 `1.1.1`** (Apache-2.0) + `MediaCodec` | 33 | **MVP implemented** — offline audio/video, `MediaSessionService`, playlists, landscape video, SAF, zero GMS |

## Common Android 13 integration rules

- `system_ext_specific: true` (or `product_specific: true` for unprivileged user apps like Browser, Notes, and Media Player).
- `minSdkVersion` / `targetSdkVersion` = **33** (Android 13).
- Zero analytics, zero ad SDKs, zero Google Play Services / GMS, zero persistent background crawlers.
- Never include kernel-tuning toggles, SELinux bypasses, process killers, or fake hardware presets.
- Privileged AIDL access (`INovampDiagnostics`) restricted to `NovampSettings` and `NovampMonitor` via signature permission `org.novamp.permission.READ_DIAGNOSTICS`.
- Proprietary Google apps (**Play Store**, **YouTube**, **Drive**, **Files by Google**) are NOT bundled; see [../docs/gms-and-google-apps.md](../docs/gms-and-google-apps.md).
