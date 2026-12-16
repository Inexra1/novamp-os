# Novamp Monitor (`apps/novamp-monitor/`)

> **Status:** Phase 2 architecture specification (implementation begins in Phase 3/4).

## Architecture split

- **UI / Framework layer (Kotlin/Java):** Minimal on-demand diagnostics viewer (memory availability, load average, storage headroom, verified `tulip` camera encoder budget summary).
- **Data source (Rust):** Calls `INovampDiagnostics` (backed by `novamp-core`) or mirrors `novamp-diag --format json` output schema.

## Strict safety rules (ADR-0007)

- **On-demand refresh only** (zero continuous background service or wake-lock polling).
- **Read-only:** NO "Boost RAM", NO "Clear Cache", NO "Kill Background Apps", NO kernel tuning sliders.
- Honest advisory labels matching `novamp_core::policy::MemoryPressure` (`Normal`, `Elevated`, `Critical`).
