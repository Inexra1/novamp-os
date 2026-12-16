# ADR-0004: Start bringup with static non-A/B partition layout; defer retrofitted dynamic partitions

- **Status:** Proposed (pending Phase 2 physical partition & image-size verification)
- **Date:** 2026-12-16

## Context

`LineageOS/android_device_xiaomi_twolip` (`lineage-20`) uses a **static non-A/B** partition layout (`system`: 3.0 GiB, `vendor`: 2.0 GiB, `cache`: 256 MiB, `boot`/`recovery`: 64 MiB each) with two-stage init (`first_stage_mount`).

Meanwhile, community Android 13–17 ROMs frequently adopt **retrofitted dynamic partitions** pooling `system` + `vendor` + `cust`. A community report flags that physical `tulip` `cust` (`mmcblk0p63`) is `871,366,656` bytes (~830.8 MiB), **1 MiB smaller** than `whyred`'s `872,415,232` bytes.

## Decision

Target the **static non-A/B** layout for initial Phase 2 pure AOSP bringup, and defer retrofitted dynamic partitions until:
1. Actual `novamp_tulip` `system.img` and `vendor.img` sizes are measured after compilation (to check whether they fit comfortably within 3.0 GiB / 2.0 GiB), **and**
2. Physical partition sizes are verified directly on a real `tulip` device using `blockdev --getsize64`.

## Rationale

- Static non-A/B matches upstream `LineageOS/android_device_xiaomi_twolip` `lineage-20` directly and avoids `super_empty.img` / `fastbootd` / `liblp` flashing complexity and `cust`-size mismatch bricking risks during early bringup.
- Pure AOSP without GApps is typically smaller than GApps-bundled ROMs, so 3.0 GiB `system` may be sufficient.

## Consequences

- If future Novamp OS features or optional packages exceed 3.0 GiB, revisit this ADR with verified `blockdev --getsize64` measurements and adopt retrofitted dynamic partitions intentionally.
