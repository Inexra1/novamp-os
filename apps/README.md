# `apps/` — Novamp OS Application Suite

The Novamp-maintained application suite contains **five apps**. Google applications are tracked separately as proprietary third-party integrations; they are not Novamp source projects and are not included in this repository.

| # | App | Path | UI / Framework layer | Native layer (selective) | Primary RAM/battery rule |
| --- | --- | --- | --- | --- | --- |
| 1 | **Novamp Browser** | [novamp-browser/](novamp-browser/README.md) | Kotlin/Java + system WebView | Optional Rust URL/filter policy helper | No Chromium fork; suspend inactive tabs aggressively |
| 2 | **Novamp Camera** | [novamp-camera/](novamp-camera/README.md) | Kotlin/Java + Camera2 / MediaCodec | Selective C/C++ NDK/JNI buffer/EIS path | Dynamic capability probing; never fake recording modes |
| 3 | **Novamp Settings** | [novamp-settings/](novamp-settings/README.md) | Kotlin/Java companion / RRO over AOSP Settings | Calls `INovampDiagnostics` (Rust AIDL) | Avoid heavy `packages/apps/Settings` fork |
| 4 | **Novamp Monitor** | [novamp-monitor/](novamp-monitor/README.md) | Kotlin/Java on-demand UI | Backed by `novamp-core` / `INovampDiagnostics` | Read-only; **NO** RAM booster or process killer |
| 5 | **Novamp Notes** | [novamp-notes/](novamp-notes/README.md) | Kotlin/Java offline-first UI | Optional Rust Markdown/storage/crypto core | Zero background sync/telemetry |

## Google application integration

The intended Google app experience is documented separately in [Google app integration](../docs/google-app-integration.md). The requested apps are:

- Google Play Store
- Google Drive
- YouTube
- Files by Google

These are proprietary third-party applications, not AOSP components. Their APKs, proprietary libraries and service packages must not be committed to this public source repository or silently added to the base product. Any distribution or preinstallation requires the appropriate Google authorization and compatibility/certification path. Until that is available, keep the base ROM build independent of GMS and document Google apps as a separately provisioned integration.

## Scope constraints

- **Novamp Files has been removed** from the Novamp-maintained app suite. Files by Google is the intended file-manager app, subject to lawful availability and device compatibility.
- **Novamp Music remains excluded** and must not be added.
