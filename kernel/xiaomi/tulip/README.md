# `kernel/xiaomi/tulip/` — Kernel Source Policy & Verified Findings

Per [ADR-0003](../../../docs/decisions/0003-kernel-4.19-vs-4.4-strategy.md), Novamp OS does **not** fork or copy full Linux kernel source trees into this repository. The pinned external reference lives in [kernel-spec.env](kernel-spec.env) and [build/manifests/novamp-aosp13-tulip.xml](../../../build/manifests/novamp-aosp13-tulip.xml).

## Pinned kernel target (verified 2026-12-16)

| Property | Value |
| --- | --- |
| Primary repository | `LineageOS/android_kernel_xiaomi_sdm660` (`lineage-20`) |
| Pinned commit SHA | `365e6cbdef02a80f31b5b0f9629b07a3701e98dc` |
| Kernel version | Linux **4.19.325** (community port; OEM stock was 4.4.153) |
| Architecture / image | `arm64` / `Image.gz-dtb` (`CONFIG_BUILD_ARM64_APPENDED_DTB_IMAGE=y`) |
| Base defconfig | `vendor/sdm660-perf_defconfig` |
| Device fragments | `vendor/xiaomi/sdm660.config` + `vendor/xiaomi/tulip.config` |
| OEM reference only | `MiCode/Xiaomi_Kernel_OpenSource` (`tulip-p-oss`, Linux 4.4.153 — outdated, reference only) |

## Source-verified kernel facts (inspected directly at `365e6cb`)

1. **Display panels (`e7t` = `tulip`):** `tulip-base.dtsi` enables three 1080p video-mode DSI panels (`boe-e7t-ft8719`, `shenchao-e7t-nt36672a`, `tianma-e7t-nt36672a`), and **all three** DTSIs declare `qcom,mdss-dsi-panel-width = <1080>` and `qcom,mdss-dsi-panel-height = <2280>`.
2. **Camera sensors in DTS (`tulip-camera-sensor-mtp.dtsi`):** Confirms `tulip_s5k5e8_ofilm_i` (rear depth), `tulip_s5k3T1_sunny_i` (front main), `tulip_ov02a10_ofilm_ii` / `tulip_ov02a10_sunny_i` (front depth), `tulip_s5k2l7_ofilm_i` / `tulip_s5k2l7_qtech_ii` (rear main), and `qcom,actuator@1`.
3. **Device config (`tulip.config`):** `CONFIG_MACH_XIAOMI_TULIP=y`, `CONFIG_MSMB_CAMERA_LEGACY=y`, `CONFIG_INPUT_HALL_SENSOR_E7S=y`, `CONFIG_TOUCHSCREEN_NVT_A=y`, `CONFIG_TOUCHSCREEN_FOCAL_FT8719_E7T=y`.
4. **Storage & I/O schedulers (`sdm660-perf_defconfig`):**
   - `CONFIG_MMC=y`, `CONFIG_MMC_SDHCI_MSM=y`, `CONFIG_MMC_CQHCI_CRYPTO=y`, `CONFIG_F2FS_FS=y`.
   - `CONFIG_SCSI_UFSHCD=y` is compiled in because `sdm660-perf_defconfig` is shared across SDM660 devices, but `tulip` uses eMMC (`mmcblk0` / `c084000.sdhci`). See [0001-sdm660-common-emmc-mmcblk0.patch](../../../device/xiaomi/tulip/patches/0001-sdm660-common-emmc-mmcblk0.patch).
   - Both `CONFIG_IOSCHED_BFQ=y` (`CONFIG_BFQ_GROUP_IOSCHED=y`) and `CONFIG_CFQ_GROUP_IOSCHED=y` appear in defconfig (`CONFIG_IOSCHED_DEADLINE` is not set). Verify actual runtime `/sys/block/mmcblk0/queue/scheduler` choices on physical hardware before tuning.
5. **zRAM status:** `CONFIG_ZRAM=y`, `CONFIG_ZSMALLOC=y`, and `CONFIG_ZRAM_DEDUP=y` are enabled in the kernel, while `twolip/rootdir/etc/fstab.qcom` defines **no** `zram` swap entry (`swapon_all` is a no-op). Do not invent `zramsize` or compression ratios before Phase 4 hardware telemetry (ADR-0007).
6. **Do NOT mix Linux 4.4 and 4.19:** A 4.19 ROM image requires a matching 4.19 recovery/DTB.
7. **No kernel memory modifications:** Novamp OS prohibits custom kernel VM/OOM edits, aggressive process killing, or unsafe out-of-tree memory patches.

## Standalone config check (Phase 4 build host)

Once synced inside AOSP `kernel/xiaomi/sdm660` with AOSP's pinned Clang toolchain:

```sh
export ARCH=arm64
export SUBARCH=arm64
export CC=clang
export CLANG_TRIPLE=aarch64-linux-gnu-
make O=out vendor/sdm660-perf_defconfig \
  vendor/xiaomi/sdm660.config vendor/xiaomi/tulip.config
```

*(Phase 6 verified in CI run `49832108228` on commit `b7e2040`: compiled `Image.gz-dtb` (`24,954,171` bytes, `sha256=9b28e04021a58b14ba4c84b0f48f71da48c1b7f07b88e91d2ff1ca643f28dce9`), `sdm636-mtp-tulip.dtb` (`dtbo_count=0`), and `wlan.ko` (`sha256=e3b422228633ae9cad8313a0cb5c15a16a20f6a22d0adcf2459cb1bbee7fca2a`) with **`0` warnings** and strict **`CONFIG_CC_WERROR=y`** using AOSP 13's exact **`Android (8490178, based on r450784d) clang version 14.0.6`** / `LLD 14.0.6`. Required fixes: (1) `sed -E` out-of-tree `$(srctree)/` normalization across all 25 `camera_v2-legacy/` Makefiles, (2) [0002-camera-v2-legacy-msm-isp40-indentation.patch](patches/0002-camera-v2-legacy-msm-isp40-indentation.patch), and (3) [0001-camera-v2-legacy-vm-fault-t.patch](patches/0001-camera-v2-legacy-vm-fault-t.patch) — required even on `clang-r450784d` because `sdm660-perf_defconfig:741` enables `CONFIG_CC_WERROR=y`. Note: `qcacld-3.0/Kbuild:15` sets `MODNAME := wlan` so the module is `wlan.ko`, loaded via `insmod /vendor/lib/modules/wlan.ko` in `sdm660-common/rootdir/etc/init.target.rc:100` (NOT `qca_cld3_wlan.ko`). Kernel compilation does **NOT** prove bootability or working Wi-Fi until tested on physical `tulip` hardware.)*
