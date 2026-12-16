# ADR-0003: Target Linux 4.19 (`android_kernel_xiaomi_sdm660@lineage-20`) over 4.4

- **Status:** Accepted (Phase 1)
- **Date:** 2026-12-16

## Context

Three verified kernel sources exist for Redmi Note 6 Pro:
1. `LineageOS/android_kernel_xiaomi_sdm660` (`lineage-20`): Linux **4.19.325**, actively updated through `2026-11-15`, with `vendor/xiaomi/tulip.config`, LLVM/Clang support, and legacy Ion v1 compatibility.
2. `LineageOS/android_kernel_xiaomi_sdm660` (`lineage-18.1`): Linux **4.4.302**, last committed `2022-02-09`.
3. `MiCode/Xiaomi_Kernel_OpenSource` (`tulip-p-oss`): Linux **4.4.153**, OEM Pie drop (`2019-05-13`).

## Decision

Select **`LineageOS/android_kernel_xiaomi_sdm660` branch `lineage-20` (Linux 4.19.325)** as the primary Phase 2 kernel target, built with `vendor/sdm660-perf_defconfig`, `vendor/xiaomi/sdm660.config`, and `vendor/xiaomi/tulip.config`.

## Rationale

- Linux 4.19 is better aligned with Android 13 requirements (e.g., eBPF/cgroup/fscrypt/Clang toolchain support and `<kernel target-level="5" />` declared in `sdm660-common/manifest.xml`).
- It receives ongoing community fixes (including `tulip`/SDM636 powerhint & Ion compatibility commits in late 2026), unlike the stale 4.4 branches.

## Consequences

- Kernel 4.19 requires matching recovery, `fstab.qcom` two-stage init, and compatible vendor blobs/DTBs — **never mix 4.4 kernels or recoveries with 4.19 builds**.
- Rust-for-Linux (`CONFIG_RUST`) is unavailable on Linux 4.19; all Novamp Rust code stays in userspace.
- Physical boot testing remains mandatory in Phase 2/3, including verification across panel variants (`boe_ft8719`, `shenchao_nt36672a`, `tianma_nt36672a`) and touch controllers (`NVT`, `FT8719`).
