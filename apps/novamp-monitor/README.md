# Novamp Monitor (`apps/novamp-monitor/`)

- **Package / Soong target:** `org.novamp.monitor` / `NovampMonitor` (`system_ext_specific: true`, signature cert, API 33)
- **Status:** Phase 3 integration contract (no empty stubs created)

## Implementation boundary

- **Kotlin/Java UI layer:** On-demand single-screen diagnostics viewer (manual refresh button; pauses cleanly on `onStop()` — zero background timer/service).
- **IPC boundary:** Calls read-only `INovampDiagnostics` (`org.novamp.diagnostics`, backed by `novamp-core`) using signature permission `org.novamp.permission.READ_DIAGNOSTICS`; matches `novamp-diag --format json` semantics.
- **MVP scope:** Available RAM %, advisory `MemoryPressure` (`normal`/`elevated`/`critical`), 1/5/15m load average, storage free space, static `tulip` camera budget view (4K excluded).
- **Explicitly excluded (ADR-0007):** "Boost RAM", "Clear Cache", "Kill Apps", persistent foreground monitoring notification, wake locks.
