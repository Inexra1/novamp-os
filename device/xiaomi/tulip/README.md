# `device/xiaomi/tulip/` — Pure AOSP Device Integration Layer

Defines the **pure AOSP Android 13** product configuration for the **Xiaomi Redmi Note 6 Pro** (codename `tulip`, upstream LineageOS alias `twolip`, Qualcomm SDM636, 4 GB RAM / 64 GB eMMC 5.1 storage target).

> **Status:** Phase 3 **pre-build integration draft — NOT YET BUILT WITH SOONG/KATI OR BOOT-TESTED**. No fabricated HAL binaries, copied LineageOS device trees, or proprietary blobs are stored here.

## Files in this directory

| File | Purpose |
| --- | --- |
| [AndroidProducts.mk](AndroidProducts.mk) | Registers `novamp_tulip.mk` and `lunch` choices (`userdebug`, `user`, `eng`). |
| [novamp_tulip.mk](novamp_tulip.mk) | Pure AOSP 13 product definition (`core_64_bit.mk`, `full_base_telephony.mk`, `product_launched_with_o_mr1.mk`, `phone-xxhdpi-4096-dalvik-heap.mk`, `novamp_system.mk`). Zero `vendor/lineage` inheritance. |
| [device.mk](device.mk) | Inherits [sdm660_pure_aosp.mk](sdm660_pure_aosp.mk); registers shared `vendor/novamp/rust` & `vendor/novamp/system/aidl` namespaces, verified camera HAL3 props, `NoCutoutOverlay`, `TulipWifiOverlay`, `libcamera_sdm660_shim`, and QDCM XMLs. |
| [sdm660_pure_aosp.mk](sdm660_pure_aosp.mk) | Generated directly from `sdm660-common/sdm660.mk @ f90dd88e`, removing `XiaomiDoze`, `IFAAService`, `LiveDisplay`, `Trust`, `overlay-lineage`, `ANT+`, and `FM2` while keeping `mlipay` & `keymaster@4.0.vendor` annotated for Phase 5 blob audit. |
| [vintf/manifest_pure_aosp.xml](vintf/manifest_pure_aosp.xml) | Generated directly from `sdm660-common/manifest.xml @ f90dd88e`, stripping `com.dsi.ant`, `vendor.lineage.livedisplay`, and `vendor.qti.hardware.fm` (56 `<hal>` entries kept). |
| [BoardConfig.mk](BoardConfig.mk) | Includes `BoardConfigCommon.mk` **first** so pure-AOSP overrides win. Verified `TARGET_SCREEN_HEIGHT := 2280` (from all 3 kernel `e7t` panel DTSIs!), 64 MiB `boot`/`recovery`, 3 GiB `system`, 2 GiB `vendor`, 256 MiB `cache`, pure-AOSP VINTF XML path, `BOARD_HAVE_IR := true`, SELinux dirs, `qca_cld3` Wi-Fi, and `VENDOR_SECURITY_PATCH := 2018-11-01`. |
| [patches/](patches/README.md) | Source-proven pre-build patches for eMMC `mmcblk0` (`init.qcom.power.rc`), `TARGET_DEVICE=tulip` (`Android.mk`), and LineageOS decoupling checklist. |

## Key Phase 3 source-proven fixes

1. **Display height resolved (`2280` vs `2160`):** All three `e7t` (`tulip`) DSI panel DTSIs in `LineageOS/android_kernel_xiaomi_sdm660 @ 365e6cb` declare `qcom,mdss-dsi-panel-width = <1080>` and `qcom,mdss-dsi-panel-height = <2280>`. `twolip/BoardConfig.mk`'s `2160` is stale; `BoardConfig.mk` now uses `2280`.
2. **`TARGET_DEVICE=tulip` skip bug caught:** Both `sdm660-common/Android.mk` and `twolip/Android.mk` filter only on `twolip`, silently skipping symlinks, mount points, `libinit_sdm660`, `libcamera_sdm660_shim`, and overlays if `PRODUCT_DEVICE := tulip`. Fixed via [patches/0002-sdm660-common-target-device-filter.patch](patches/0002-sdm660-common-target-device-filter.patch) and [patches/0003-twolip-target-device-filter.patch](patches/0003-twolip-target-device-filter.patch).
3. **`BoardConfig.mk` include order fixed:** `-include BoardConfigCommon.mk` moved to the top so Novamp overrides are not silently overwritten.
4. **eMMC `mmcblk0` vs UFS `sda` fixed via patch:** See [patches/0001-sdm660-common-emmc-mmcblk0.patch](patches/0001-sdm660-common-emmc-mmcblk0.patch). `zram` remains intentionally unset in `fstab.qcom` pending Phase 4 hardware telemetry.
5. **Dalvik heap reconciliation:** `novamp_tulip.mk` uses `phone-xxhdpi-4096-dalvik-heap.mk`, matching `init_sdm660.cpp`'s `>3072 MiB` runtime override (whereas `twolip/device.mk` lists `phone-xhdpi-4096-dalvik-heap.mk`).

## Related documentation

- [docs/sdm636-compatibility-deep-dive.md](../../../docs/sdm636-compatibility-deep-dive.md)
- [docs/camera-hardware-research.md](../../../docs/camera-hardware-research.md)
- [docs/android-13-build-readiness.md](../../../docs/android-13-build-readiness.md)
- [build/manifests/novamp-aosp13-tulip.xml](../../../build/manifests/novamp-aosp13-tulip.xml)
