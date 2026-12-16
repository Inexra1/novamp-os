// Copyright (C) 2026 Novamp OS Project
// SPDX-License-Identifier: Apache-2.0
//
// Phase 4 DRAFT — Read-only diagnostics IPC contract (NOT YET COMPILED BY `aidl` / SOONG).
// Strictly non-invasive: never kills processes, clears caches, polls in background,
// or writes /proc/sys.

package org.novamp.diagnostics;

interface INovampDiagnostics {
    /** Returns the canonical target codename (for example, "tulip"). */
    String getTargetCodename();

    /** Returns estimated available memory percentage (0..100) from /proc/meminfo. */
    int getAvailableMemoryPercent();

    /**
     * Returns an advisory MemoryPressure ordinal matching novamp_core::policy:
     * 0 = Normal, 1 = Elevated, 2 = Critical. Advisory only; never triggers kills.
     */
    int getMemoryPressureLevel();

    /** Returns a compact one-line snapshot from /proc/loadavg. */
    String getLoadAverageSummary();

    /**
     * Returns the highest valid thermal_zoneN/temp reading in millidegrees Celsius,
     * or -1 if unavailable. Read on demand only.
     */
    int getMaxThermalMillicelsius();

    /**
     * Returns whole-percent CPU utilization (0..100) computed since the previous
     * on-demand call, or -1 if unavailable or insufficient delta.
     */
    int getCpuUtilizationPercent();
}
