# Pre-Build Upstream Patch Queue (`device/xiaomi/tulip/patches/`)

Apply these **minimal, `git apply`-verified patches** to the pinned upstream checkouts inside your AOSP 13 tree before running `lunch novamp_tulip-userdebug`. Patches are intentionally kept out-of-tree so upstream Git revisions stay exact in `build/manifests/novamp-aosp13-tulip.xml`.

## Patch inventory (verified via `git apply --check` against pinned upstream files)

| Patch | Target repo (pinned SHA) | Why required |
| --- | --- | --- |
| [0001-sdm660-common-emmc-mmcblk0.patch](0001-sdm660-common-emmc-mmcblk0.patch) | `device/xiaomi/sdm660-common` (`f90dd88e`) | `tulip` uses eMMC (`c084000.sdhci`), not UFS `sda`. Rewrites 7 `/sys/block/sda/...` lines in `rootdir/etc/init.qcom.power.rc` to `mmcblk0`. |
| [0002-sdm660-common-target-device-filter.patch](0002-sdm660-common-target-device-filter.patch) | `device/xiaomi/sdm660-common` (`f90dd88e`) | Adds `tulip` to the `TARGET_DEVICE` filter in `Android.mk:9` so symlinks & `libinit_sdm660` build. |
| [0003-twolip-target-device-filter.patch](0003-twolip-target-device-filter.patch) | `device/xiaomi/twolip` (`5b0a7602`) | Accepts `tulip` alongside `twolip` in `twolip/Android.mk:19` so `libcamera_sdm660_shim`, overlays, `init.device.rc`, and `fstab.qcom` build. |

> **Phase 5 fix:** The earlier concatenated `0002-tulip-target-device-filter.patch` failed `git apply` on the second `Android.mk` section and has been split into `0002` + `0003`.

## Apply commands

```bash
git -C device/xiaomi/sdm660-common apply "$NOVAMP_DIR/device/xiaomi/tulip/patches/0001-sdm660-common-emmc-mmcblk0.patch"
git -C device/xiaomi/sdm660-common apply "$NOVAMP_DIR/device/xiaomi/tulip/patches/0002-sdm660-common-target-device-filter.patch"
git -C device/xiaomi/twolip        apply "$NOVAMP_DIR/device/xiaomi/tulip/patches/0003-twolip-target-device-filter.patch"
```

## Phase 5 upstream findings (no extra patches committed yet)

- **`sdm660-common/BoardConfigCommon.mk:159` and `twolip/BoardConfig.mk:56`** hard-include `vendor/xiaomi/sdm660-common/BoardConfigVendor.mk` and `vendor/xiaomi/twolip/BoardConfigVendor.mk` (NOT `-include`). Extract vendor blobs before invoking Kati / `lunch`.
- **`hardware/qcom-caf/common/os_pickup_aosp.mk`** includes `hardware/qcom/keymaster/Android.mk` when `BOARD_USES_QCOM_HARDWARE=true`.
- **`sdm660-perf_defconfig`** sets `CONFIG_LTO_CLANG=y` and **`sdm660.config`** sets `CONFIG_QCA_CLD_WLAN=m` (loadable Wi-Fi module; must be packaged into `/vendor/lib/modules/`). Pure AOSP has no `vendor/lineage/build/tasks/kernel.mk`, so compile `Image.gz-dtb` with `clang` first and pass `TARGET_PREBUILT_KERNEL`.
- **`device/xiaomi/tulip/sdm660_pure_aosp.mk`** and **`vintf/manifest_pure_aosp.xml`** already remove `ANT+`, `XiaomiDoze`, `FM2`, `IFAAService`, `LiveDisplay`, `overlay-lineage`, and `Trust`.
- **`vendor.xiaomi.hardware.mlipay@1.1`** and **`android.hardware.keymaster@4.0.vendor`** remain retained pending `readelf -d` + `m check-vintf-all` audit against real extracted vendor blobs (see `docs/android-13-build-readiness.md`).
