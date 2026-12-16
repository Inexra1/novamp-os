# `kernel/xiaomi/tulip/` — Kernel Provenance & Selection

No kernel source code or fabricated stub files are vendored in this repository during Phase 1.

## Selected upstream kernel (Phase 2 target)

- **Repository:** `LineageOS/android_kernel_xiaomi_sdm660`
- **Branch:** `lineage-20` (observed head `365e6cbdef`, `2026-11-15`)
- **Kernel version:** Linux **4.19.325**
- **Config fragments (verified in tree):**
  - `arch/arm64/configs/vendor/sdm660-perf_defconfig`
  - `arch/arm64/configs/vendor/xiaomi/sdm660.config`
  - `arch/arm64/configs/vendor/xiaomi/tulip.config`
- **Target checkout path in AOSP workspace:** `kernel/xiaomi/sdm660` (shared across Xiaomi SDM660 devices; referenced via `build/manifests/novamp-aosp13-tulip.xml`).

## Other inspected references (not selected)

- `LineageOS/android_kernel_xiaomi_sdm660` branch `lineage-18.1` (`2e69f2ae55`, `2022-02-09`): Linux **4.4.302** (`tulip_defconfig`). Legacy fallback only.
- `MiCode/Xiaomi_Kernel_OpenSource` branch `tulip-p-oss` (`547bbe80b0`, `2019-05-13`): Linux **4.4.153**. Original Xiaomi Android 9 OEM kernel drop; EOL reference only.

See [ADR-0003](../../../docs/decisions/0003-kernel-4.19-vs-4.4-strategy.md) and [Device Compatibility Report](../../../docs/device-compatibility-tulip.md).

## Important warning

Never mix a Linux 4.4 kernel or recovery image with a Linux 4.19 ROM/vendor stack (DTB, `fstab`, and driver interfaces differ). No kernel compilation or boot test has been performed yet.
