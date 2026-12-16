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

*(Untested in Phase 3 sandbox — no Clang or kernel source tree present locally. Phase 5 CI ran real ARM64 out-of-tree `O=` builds of `365e6cb` on `ubuntu-latest` with Ubuntu Clang `21.1.8` and caught four real upstream issues under `CONFIG_MSMB_CAMERA_LEGACY=y`: (1) all 25 Makefiles under `drivers/media/platform/msm/camera_v2-legacy/` omit `$(srctree)/` on `-Idrivers/...` and omit `-legacy` on `camera_v2` (`camera.c:33: 'msm.h'`), (2) `common/Makefile` & `sensor/io/Makefile` omit `$(srctree)/` on `-Idrivers/misc/` (`msm_camera_tz_util.c:19: 'qseecom_kernel.h'`), (3) `isp/msm_isp40.c:242` triggers `-Werror,-Wmisleading-indentation` under Clang 21, and (4) `isp/msm_isp.c:492` fails hard with `-Wincompatible-function-pointer-types` (`int` vs `vm_fault_t` in `.fault` callback; default error in Clang 16+/21, requires upstream patch or AOSP 13's Clang 14 `clang-r450784d`). See `build/scripts/novamp_build_rom.sh` and `.github/workflows/ci.yml`.)*
