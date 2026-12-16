# ADR-0007: 4 GB RAM Tuning and Prohibition of Aggressive RAM Killers

- **Status:** Accepted
- **Date:** 2026-12-16

## Context

Novamp OS targets the **4 GB RAM / 64 GB storage** Xiaomi Redmi Note 6 Pro (`tulip`). Community optimization guides often push aggressive background process killing, custom `lmkd` hacks, or kernel VM edits ("RAM cleaners"). On Android 13, killing cached apps aggressively increases CPU wakeups, cold-start latency, and battery drain — harming both smoothness and standby power.

## Decision

1. Use AOSP's standard **`phone-xxhdpi-4096-dalvik-heap.mk`** profile (matching `init_sdm660.cpp`'s `>3072 MiB` runtime override: `8m/256m/512m/0.6/8m/16m`; note upstream `twolip/device.mk` lists `phone-xhdpi-4096-dalvik-heap.mk` before `libinit_sdm660` overrides it).
2. Keep the stock AOSP 13 `lmkd` and kernel memory allocator unmodified.
3. Achieve low RAM and battery usage **by omission and discipline**: no Lineage/Google bloat, lightweight WebView-first/on-demand Novamp apps, and zero background polling in `novamp-diag` / `INovampDiagnostics`.
4. Never ship a "RAM booster", periodic cache wiper, or process killer inside `Novamp Monitor` or any system service.
5. Although `sdm660-perf_defconfig` enables `CONFIG_ZRAM=y` and `CONFIG_ZRAM_DEDUP=y`, `twolip/rootdir/etc/fstab.qcom` contains **no** `zram` swap entry. Do not introduce unmeasured `zramsize` settings; evaluate conservative `zram` only after Phase 4 hardware telemetry.

## Consequences

- Fewer crashes and lower wakeup overhead compared to aggressive killers.
- Honest memory diagnostics report pressure advisories without interfering with Android's scheduler.
