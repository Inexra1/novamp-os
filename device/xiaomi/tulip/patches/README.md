# Pre-Build Upstream Patches (Phase 3 — Unapplied Until AOSP Sync)

Because Novamp OS does **not** fork entire LineageOS device/common trees into this repository, the minimal patches below fix **source-proven build and hardware bugs** discovered when auditing the pinned `lineage-20` upstream commits (`2026-12-16`).

Apply them inside a synced pure AOSP 13 workspace **before** running `m`. Run `python3 build/scripts/check_aosp_tree.py --aosp-root <tree>` afterwards to confirm.

## Patches in this directory

| Patch | Target repo (pinned SHA) | Bug fixed |
| --- | --- | --- |
| [0001-sdm660-common-emmc-mmcblk0.patch](0001-sdm660-common-emmc-mmcblk0.patch) | `device/xiaomi/sdm660-common` @ `f90dd88e` | `init.qcom.power.rc` writes 7 block-layer tunables to `/sys/block/sda/` (UFS path), whereas `tulip` uses eMMC (`mmcblk0`, SDHCI `c084000.sdhci`). Rewrites path to `mmcblk0` only — does **not** invent scheduler/zRAM parameters. |
| [0002-tulip-target-device-filter.patch](0002-tulip-target-device-filter.patch) | `device/xiaomi/sdm660-common` @ `f90dd88e` & `device/xiaomi/twolip` @ `5b0a7602` | Both `Android.mk` files filter on `twolip` and silently skip `TARGET_DEVICE := tulip` (omitting `libinit_sdm660`, `libcamera_sdm660_shim`, WCNSS/RFS/EGL symlinks, mount points, `NoCutoutOverlay`, `TulipWifiOverlay`, `init.device.rc`, and `fstab.qcom`!). |

## Phase 4 status of pure-AOSP decoupling

- **`device/xiaomi/tulip/sdm660_pure_aosp.mk` is NOW generated and wired into `device.mk`**, derived verbatim from `sdm660-common/sdm660.mk @ f90dd88e` with `ANT+`, `XiaomiDoze`, `FM2`, `IFAAService`, `LiveDisplay`, `overlay-lineage`, and `Trust` removed.
- **`device/xiaomi/tulip/vintf/manifest_pure_aosp.xml` is NOW generated and wired into `BoardConfig.mk`**, removing `com.dsi.ant`, `vendor.lineage.livedisplay`, and `vendor.qti.hardware.fm` (56 HAL entries retained).
- **`vendor.xiaomi.hardware.mlipay@1.1` & `android.hardware.keymaster@4.0.vendor`** remain retained pending Phase 5 `readelf -d` / `m check-vintf-all` audit against real extracted vendor blobs (do not strip blindly).

## Manual checks remaining post-sync

Because `device/xiaomi/tulip/device.mk` deliberately omits `twolip/device.mk` and `sdm660.mk`, generate or maintain `device/xiaomi/tulip/sdm660_pure_aosp.mk` from `device/xiaomi/sdm660-common/sdm660.mk` with these **LineageOS / optional items removed**:

1. **Remove LineageOS-only packages & overlays:**
   - `XiaomiDoze`
   - `IFAAService`
   - `vendor.lineage.livedisplay@2.0-service-sdm` and `vendor.lineage.livedisplay@2.0-service-sysfs`
   - `vendor.lineage.trust@1.0-service`
   - `overlay-lineage` (from both `sdm660-common` and `twolip`)
   - `vendor.lineage.livedisplay` block inside `device/xiaomi/sdm660-common/manifest.xml`
2. **Disable optional subsystems omitted from default Novamp OS manifest:**
   - ANT+: `AntHalService-Soong`, `com.dsi.ant@1.0.vendor`, and `com.dsi.ant` in `sdm660-common/manifest.xml`
   - FM radio: `BOARD_HAVE_QCOM_FM` (`FM2`, `libqcomfm_jni`, `qcom.fmradio*`, `vendor.qti.hardware.fm` in `sdm660-common/manifest.xml`)
3. **Audit Xiaomi payment daemon (`mlipay`):**
   - `vendor.xiaomi.hardware.mlipay@1.1.vendor`, `vendor.xiaomi.hardware.mlipay` in `sdm660-common/manifest.xml`, and `hal_client_domain(system_app, hal_mlipay)` in `sepolicy/private/system_app.te` — verify whether any extracted blob depends on it; omit if unneeded for pure AOSP.
4. **Do NOT alter `fstab.qcom` for `zram` yet:**
   - Kernel `sdm660-perf_defconfig` enables `CONFIG_ZRAM=y` and `CONFIG_ZRAM_DEDUP=y`, while `twolip/rootdir/etc/fstab.qcom` omits a `zram` entry. Defer deciding `zramsize` until Phase 4 hardware telemetry measures real 4 GB RAM pressure (ADR-0007).
5. **Re-verify `init.qcom.power.rc` scheduler on physical hardware:**
   - Check `cat /sys/block/mmcblk0/queue/scheduler` on booted `tulip` to confirm `cfq` vs `bfq` (`CONFIG_IOSCHED_BFQ=y` and `CONFIG_CFQ_GROUP_IOSCHED=y` are both present in `sdm660-perf_defconfig`).
