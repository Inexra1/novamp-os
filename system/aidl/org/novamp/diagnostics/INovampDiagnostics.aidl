// Copyright (C) 2026 Novamp OS Project
// SPDX-License-Identifier: Apache-2.0
//
// Phase 2 DRAFT — Read-only diagnostics IPC contract (NOT YET BUILT).
// Strictly non-invasive: never kills processes, clears caches, or writes /proc/sys.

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
}
