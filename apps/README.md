# `apps/` — Novamp OS Application Suite (6 Apps Only)

Architecture definitions for the **6 scoped Novamp OS applications**. No placeholder app binaries or stub Activities are fabricated in Phase 2; each directory defines its real Android 13 layer split, native Rust/C/C++ boundary, RAM/battery budget, and Phase 3/4 build milestones.

> **Scope constraint:** **Novamp Music is explicitly excluded** from this project and must NOT be added under `apps/`.

| # | App | Path | UI / Framework layer | Native layer (selective) | Primary RAM/battery rule |
| --- | --- | --- | --- | --- | --- |
| 1 | **Novamp Browser** | [novamp-browser/](novamp-browser/README.md) | Kotlin/Java + system WebView | Optional Rust URL/filter policy helper | No Chromium fork; suspend inactive tabs aggressively |
| 2 | **Novamp Files** | [novamp-files/](novamp-files/README.md) | Kotlin/Java + Storage Access Framework | Optional Rust hashing/indexing helper | Zero background media/file crawler |
| 3 | **Novamp Camera** | [novamp-camera/](novamp-camera/README.md) | Kotlin/Java + Camera2 / MediaCodec | Selective C/C++ NDK/JNI buffer/EIS path | Dynamic capability probing; never fake 1080p60/2K |
| 4 | **Novamp Settings** | [novamp-settings/](novamp-settings/README.md) | Kotlin/Java companion / RRO over AOSP Settings | Calls `INovampDiagnostics` (Rust AIDL) | Avoid heavy `packages/apps/Settings` fork |
| 5 | **Novamp Monitor** | [novamp-monitor/](novamp-monitor/README.md) | Kotlin/Java on-demand UI | Backed by `novamp-core` / `INovampDiagnostics` | Read-only; **NO** RAM booster or process killer |
| 6 | **Novamp Notes** | [novamp-notes/](novamp-notes/README.md) | Kotlin/Java offline-first UI | Optional Rust Markdown/storage/crypto core | Zero background sync/telemetry |
