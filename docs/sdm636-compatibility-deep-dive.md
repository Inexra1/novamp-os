# SDM636 / Redmi Note 6 Pro (`tulip`) — Subsystem Compatibility Deep Dive

> **Evidence discipline:** Facts below distinguish **(a) Verified upstream/kernel/config evidence** (inspected at pinned SHAs on `2026-12-16`), **(b) Published hardware specs / community reports**, and **(c) Untested on physical hardware**. No subsystem is claimed to work on Novamp OS yet.

## 1. Platform & hardware baseline

| Component | Specification | Source tier |
| --- | --- | --- |
| SoC | Qualcomm Snapdragon 636 (SDM636, `sdm660` family tree) | Verified spec |
| CPU | Kryo 260 octa-core (`4x 1.8 GHz + 4x 1.6 GHz`, `arm64-v8a` + `armeabi-v7a`) | Verified spec + `BoardConfigCommon.mk` |
| GPU / ISP | Adreno 509 / Qualcomm Spectra 160 ISP | Published spec |
| Memory / storage | **4 GB RAM**, **64 GB eMMC 5.1** (`init_sdm660.cpp` branches at `>3072 MiB`) | Verified `init_sdm660.cpp` + `fstab.qcom` SDHCI |
| Display | **`1080x2280`** (19:9 notched); ALL 3 `e7t` panel DTSIs (`boe_ft8719`, `shenchao_nt36672a`, `tianma_nt36672a`) declare `panel-width=<1080>`, `panel-height=<2280>` | **Verified kernel DTS** (`365e6cb`) |
| Launch OS / vendor patch | Android 8.1 (`product_launched_with_o_mr1.mk`), `VENDOR_SECURITY_PATCH := 2018-11-01` | Verified `twolip/BoardConfig.mk` |
| Codename note | Xiaomi **`tulip`**; LineageOS uses **`twolip`** (`Android.mk` filter bug fixed via patch `0002`) | Verified `Android.mk` |

## 2. Device tree & pure-AOSP decoupling

- Upstream `twolip/device.mk` inherits `sdm660-common/sdm660.mk` (which pulls `XiaomiDoze`, `IFAAService`, `vendor.lineage.livedisplay@2.0`, `vendor.lineage.trust@1.0`, `overlay-lineage`, `ANT+`) and sets `BOARD_HAVE_QCOM_FM := true` (`FM2`).
- `sdm660-common/Android.mk` filters `jasmine_sprout jason lavender platina twolip wayne whyred` and `twolip/Android.mk` filters `twolip` — **missing `tulip`**, which would silently skip `libinit_sdm660`, `libcamera_sdm660_shim`, RFS/WCNSS/EGL/IMS symlinks, mount points, and overlays. Fixed via [device/xiaomi/tulip/patches/0002-sdm660-common-target-device-filter.patch](../device/xiaomi/tulip/patches/0002-sdm660-common-target-device-filter.patch) and [device/xiaomi/tulip/patches/0003-twolip-target-device-filter.patch](../device/xiaomi/tulip/patches/0003-twolip-target-device-filter.patch).
- Pure AOSP `device/xiaomi/tulip/device.mk` deliberately avoids inheriting `twolip/device.mk` directly; see [device/xiaomi/tulip/patches/README.md](../device/xiaomi/tulip/patches/README.md) for the exact stripping checklist.

## 3. Kernel, storage, and power/RAM findings

- **Kernel target:** `LineageOS/android_kernel_xiaomi_sdm660 @ 365e6cbdef02a80f31b5b0f9629b07a3701e98dc` (Linux **4.19.325**).
- **eMMC vs. UFS bug fixed via patch:** `sdm660-common/rootdir/etc/init.qcom.power.rc` writes 7 block tunables to `/sys/block/sda/` (lines 39–40, 44, 79–82), whereas `tulip` uses eMMC (`mmcblk0`, SDHCI `c084000.sdhci`). Fixed in [0001-sdm660-common-emmc-mmcblk0.patch](../device/xiaomi/tulip/patches/0001-sdm660-common-emmc-mmcblk0.patch).
- **I/O scheduler:** `sdm660-perf_defconfig` enables `CONFIG_IOSCHED_BFQ=y`, `CONFIG_BFQ_GROUP_IOSCHED=y`, and `CONFIG_CFQ_GROUP_IOSCHED=y` (`CONFIG_IOSCHED_DEADLINE` is not set). Confirm actual `/sys/block/mmcblk0/queue/scheduler` choices on physical hardware before tuning.
- **zRAM:** `CONFIG_ZRAM=y`, `CONFIG_ZSMALLOC=y`, and `CONFIG_ZRAM_DEDUP=y` are enabled in defconfig, while `twolip/rootdir/etc/fstab.qcom` has **no** `zram` entry (`swapon_all` is a no-op). Do not guess `zramsize` before hardware telemetry (ADR-0007).
- **Power HAL:** `android.hardware.power-service.xiaomi-libperfmgr` checks that `hardware/google/interfaces` and `hardware/google/pixel` are in `PRODUCT_SOONG_NAMESPACES` and links `libperfmgr` + `pixel-power-ext-V1-ndk`. `init.device.rc` selects `powerhint_636.json`.

## 4. Partitions, boot, and recovery

Static non-A/B ext4 layout verified from `BoardConfigCommon.mk` and `twolip/BoardConfig.mk`:
- `boot`: `0x04000000` (64 MiB), `recovery`: `0x04000000` (64 MiB)
- `system`: `3,221,225,472` bytes (3.0 GiB)
- `vendor`: `2,147,483,648` bytes (2.0 GiB)
- `cache`: `268,435,456` bytes (256 MiB)
- `BOARD_AVB_ENABLE := false`, `BOARD_KERNEL_BASE := 0x00000000`, `BOARD_KERNEL_PAGESIZE := 4096`, `BOARD_KERNEL_IMAGE_NAME := Image.gz-dtb`.
- **Recovery rule:** Pair only a Linux 4.19-compatible recovery with a Linux 4.19 ROM; never mix 4.4 and 4.19.

## 5. VINTF & SELinux audit (verified file locations corrected!)

In `sdm660-common`, **`manifest.xml`, `framework_manifest.xml`, and `compatibility_matrix.xml` sit at the repo ROOT** (not inside `configs/`!):

| Area | Verified upstream state | Risk / Phase 4 action |
| --- | --- | --- |
| **Keymaster** | `twolip/proprietary-files.txt` ships `keymaster@3.0-service-qti`; `twolip/configs/manifest.xml` (`target-level="3"`) declares `keymaster@3.0`; `sdm660.mk` installs **`keymaster@4.0.vendor` interface lib** (NOT a `@4.0` service!) | **High:** Audit `readelf -d` on extracted blobs + pass `m check-vintf-all` |
| **LineageOS / ANT+ / FM HALs in manifest** | `sdm660-common/manifest.xml` (`target-level="4"`) declares `vendor.lineage.livedisplay@2.0`, `com.dsi.ant@1.0`, `vendor.qti.hardware.fm@1.0`, and `vendor.xiaomi.hardware.mlipay@1.1` | **Done in Phase 4:** `device/xiaomi/tulip/vintf/manifest_pure_aosp.xml` strips `livedisplay`, `ant`, and `fm` (56 HAL entries kept); `mlipay@1.1` retained pending Phase 5 `readelf` + `check-vintf-all` audit. |
| **SELinux** | `device/qcom/sepolicy-legacy-um` + `sdm660-common/sepolicy/{vendor,private,public}` (21 vendor `.te`/contexts files; `private/system_app.te` has `hal_client_domain(system_app, hal_mlipay)`) | Keep **Enforcing**; audit `hal_mlipay` and capture real `avc: denied` logs post-boot |
| **Future Novamp service** | No daemon yet; `novamp-diag` is read-only CLI | Dedicated unprivileged domain in [rust-binder-aidl-design.md](rust-binder-aidl-design.md) |

## 6. Subsystem summary

| Subsystem | Upstream Android 13 HAL / config | Status |
| --- | --- | --- |
| Audio | `audio@5.0`, `tas2557` amp, 9 `twolip` ACDB files | Referenced; untested |
| Display | `composer@2.1`, `gralloc.sdm660` / `mapper@3.0,4.0`, 3 QDCM XMLs, **`1080x2280`** verified in DTS | Referenced; untested |
| Camera | `provider@2.4`/`2.6`, `device@3.5`, `camera.sdm660.so` + `libcamera_sdm660_shim.so`, 4 DTS sensors | See [camera-hardware-research.md](camera-hardware-research.md) (4K excluded) |
| Wi-Fi / BT / GNSS | `wifi@1.0` (`qca_cld3`), `bluetooth@1.0` + A2DP offload, `gnss@2.0` | Referenced; untested |
| Sensors / FP | `sensors@1.0`, `fingerprint@2.3` (Goodix/FPC, `init.device.rc` perms) | Verify sensor variant on hardware |
| IR / FM / ANT+ | IR (`lirc`/`spi` blobs); FM & ANT+ disabled by default in Novamp OS | IR pending test; FM/ANT+ off |
| Crypto / Health / RIL | `keymaster@3.0` service vs `@4.0.vendor` lib, `health@2.1`, `radio@1.5` | Keymaster check required |
