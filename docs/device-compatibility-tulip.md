# Xiaomi Redmi Note 6 Pro (`tulip` / `twolip`) Compatibility Report

**Research date:** 2026-12-16 (UTC)
**Physical device testing performed:** **None** (all hardware rows are unverified on physical hardware in this phase).

## 1. Critical codename note: `tulip` vs. `twolip`

- **Xiaomi stock / OEM codename:** `tulip` (verified via MiCode `tulip-p-oss`, MIUI firmware names, and `TARGET_OTA_ASSERT_DEVICE := tulip,twolip`).
- **LineageOS codename:** **`twolip`** (verified via `wiki.lineageos.org/devices/twolip/` and `LineageOS/android_device_xiaomi_twolip`). LineageOS assigns `tulip` to the **ZTE Axon 7 Mini** to avoid a namespace collision.
- **Project convention:** Novamp OS keeps `tulip` for project-facing documentation and paths (`device/xiaomi/tulip/`, `kernel/xiaomi/tulip/`, `vendor/xiaomi/tulip/`), while referencing upstream LineageOS repos under their real `twolip` name when syncing or comparing.

## 2. Hardware specification summary

Verified across `LineageOS/android_device_xiaomi_twolip` `README.md` and `wiki.lineageos.org/devices/twolip/` (minor RAM/storage SKU differences noted):

| Subsystem | Specification | Source notes |
| --- | --- | --- |
| Release date | September/October 2018 | Announced Sep 2018, released Oct 2018 |
| Models | `M1806E7TG`, `M1806E7TH`, `M1806E7TI` | Community firmware listings (`mifirmware.com`) |
| SoC | Qualcomm Snapdragon 636 (`SDM636`, `SDM660` platform family) | Verified |
| CPU | Octa-core Kryo 260 (4 × 1.8 GHz + 4 × 1.6 GHz) | Verified (`wiki.lineageos.org`) |
| Architecture | ARM64 (`arm64-v8a`, secondary `armeabi-v7a`) | Verified (`BoardConfigCommon.mk`: `armv8-a`, runtime `cortex-a73`) |
| GPU | Qualcomm Adreno 509 | Verified |
| RAM | 3 GB / 4 GB / 6 GB LPDDR4X | Wiki lists 3/4/6 GB; Lineage README lists 4/6 GB |
| Storage | 32 GB / 64 GB eMMC 5.1 + microSD (up to 256 GB) | Wiki lists 32/64 GB |
| Display | 6.26" IPS LCD, 1080 × 2280 (19:9, notched), 403 PPI; `TARGET_SCREEN_DENSITY := 440` | Multiple panel variants seen in QDCM configs: `boe_ft8719`, `shenchao_nt36672a`, `tianma_nt36672a` |
| Touchscreen | Multiple controller variants (`CONFIG_TOUCHSCREEN_NVT_A`, `CONFIG_TOUCHSCREEN_FOCAL_FT8719_E7T`) | Verified in `tulip.config`; aftermarket displays reported sensitive in community kernels |
| Rear cameras | 12 MP (f/1.9, PDAF) + 5 MP depth sensor | Verified |
| Front cameras | 20 MP (f/2.0) + 2 MP depth sensor | Verified (`properties.mk` references `imx376_ofilm` and `imx376_sunny`) |
| Connectivity | 2G/3G/4G LTE (Dual SIM), Wi-Fi 802.11 a/b/g/n/ac (`qca_cld3`), Bluetooth 5.0, GPS/GLONASS, FM (`cherokee`), IR blaster | Verified |
| Biometrics / Sensors | Rear fingerprint (`goodix` / `fpc` extension in manifests), Hall sensor (`E7S`), accel/gyro/compass/light/prox/barometer/pedometer | Verified |
| Audio | Internal codec + `tas2557` amplifier firmware, 3.5 mm jack | Verified (`proprietary-files.txt` headers & `audio_platform_info`) |
| Battery | 4000 mAh non-removable Li-Po | Verified |
| Launch OS / Final stock OS | Launched Android 8.1.0 (API 27, `product_launched_with_o_mr1.mk`); final stock MIUI 12 `V12.0.1.0.PEKMIXM` (Android 9, SPL `2020-11-05`, Xiaomi EOL Oct 2021) | Launch verified; MIUI EOL community-confirmed via firmware archives |

## 3. Verified upstream device tree availability

All inspected directly via GitHub API on `2026-12-16`:

| Repository | Branch | HEAD Commit | Commit Date | Status / Notes |
| --- | --- | --- | --- | --- |
| `LineageOS/android_device_xiaomi_twolip` | `lineage-20` | `5b0a7602e0` | `2023-06-27` | Android 13 device tree; static non-A/B two-stage init; `target-level="3"` in device manifest |
| `LineageOS/android_device_xiaomi_sdm660-common` | `lineage-20` | `f90dd88e6e` | `2026-11-15` | Actively updated common tree (K4.19 `post_boot`, SDM636/660 powerhint, DT2W); `target-level="4"` |
| `lineageos-sdm660/android_device_xiaomi_twolip` | `lineage-21` | *(checked via search)* | `2026-09-26` | Community mirror/continuation (gralloc4 camera patch, target-level 4) |
| `Evolution-X-Devices/device_xiaomi_twolip` | `udc` | *(search only)* | `2024-05-15` | Android 14 community tree |
| `xyz-sundram/device_xiaomi_twolip` | `tiramisu` | *(search only)* | `2023-09-27` | Android 13 community tree |
| `LineageOS/android_device_xiaomi_twolip` | `lineage-18.1` | *(inspected `BoardConfig.mk`)* | — | Last officially supported LineageOS branch (Android 11, kernel 4.4) |

**Wiki discrepancy flagged:** `wiki.lineageos.org/devices/twolip/` still lists kernel `4.4` and previously supported versions `17.1`/`18.1` because official builds ended at LineageOS 18.1. However, the `lineage-20` GitHub branch of `sdm660-common` and `android_kernel_xiaomi_sdm660` actually uses **Linux 4.19.325**!

## 4. Compatible kernel sources and configuration

| Repository | Branch | HEAD Commit | Kernel Version | Config fragments | Status |
| --- | --- | --- | --- | --- | --- |
| `LineageOS/android_kernel_xiaomi_sdm660` | `lineage-20` | `365e6cbdef` (`2026-11-15`) | **4.19.325** | `vendor/sdm660-perf_defconfig` + `vendor/xiaomi/sdm660.config` + `vendor/xiaomi/tulip.config` | **Recommended** for Novamp OS A13 (verified active, LLVM/Clang support, legacy Ion v1 compat) |
| `LineageOS/android_kernel_xiaomi_sdm660` | `lineage-18.1` | `2e69f2ae55` (`2022-02-09`) | **4.4.302** | `tulip_defconfig` | Fallback / legacy baseline; older kernel complicates modern Android 13+ BPF/cgroup/FBEv2 features |
| `MiCode/Xiaomi_Kernel_OpenSource` | `tulip-p-oss` | `547bbe80b0` (`2019-05-13`) | **4.4.153** | *(uninspected)* | Original Xiaomi Pie OEM kernel drop; EOL reference only |

Verified `arch/arm64/configs/vendor/xiaomi/tulip.config` (in `lineage-20`):
- `CONFIG_MACH_XIAOMI_TULIP=y`
- `CONFIG_MSMB_CAMERA_LEGACY=y`
- `CONFIG_INPUT_HALL_SENSOR_E7S=y`
- `CONFIG_TOUCHSCREEN_NVT_A=y`
- `CONFIG_TOUCHSCREEN_FOCAL_FT8719_E7T=y`

*Community note:* Several unofficial Android 13–17 ROMs (e.g., ScarletX, SiLonT, Southwest-NG, San-Kernel) also ship Linux 4.19 kernels for `tulip`. Community `tulip` kernels emphasize separating 4.4 vs 4.19 builds because vendor/recovery/DTB assumptions differ.

## 5. Vendor blobs and provenance (NO blobs committed here)

Inspected headers from `proprietary-files.txt` in `LineageOS/android_device_xiaomi_twolip` (685 lines) and `LineageOS/android_device_xiaomi_sdm660-common` (555 lines) on `lineage-20`:

- **Device-specific (`twolip`):**
  - Camera HAL/libs/configs/firmware: `tulip V10.3.6.0.PEKMIXM` (uses `libcamera_sdm660_shim.so` via `patchelf` in `extract-files.sh`)
  - Camera watermark & Wi-Fi firmware: `jasmine V11.0.8.0.QDIMIXM` (Xiaomi Mi A2, SDM660)
  - Sensors (selected entries): `PL2_sprout` Android 10 `QKQ1.190828.002 00WW_4_150`
  - Audio ACDB/amplifier (`tas2557`), Goodix fingerprint, Gatekeeper, Keymaster QTI, thermal, graphics firmware
- **Common (`sdm660-common`):**
  - Primary baseline: `jasmine V11.0.28.0.QDIMIXM` (ADSP, audio, charger, GPS, keymaster, listen, media, perf, peripheral manager, soter, time services, TUI)
  - Secondary baseline: `Cat S62 Pro` Android 11 `RKQ1.210406.002 1.015.00` (ANT+, BT, CNE, DPM, DRM, FM, graphics/HDR/SDM/Vulkan, postprocessing, QMI, radio/IMS, Widevine)
  - Additional OEM sources: `wayne V11.0.3.0.PDCCNXM` (Mlipay), `jason V12.0.1.0.PCHCNXM` (Soter), `caymanslm SKQ1.211103.001` (power-off alarm)
- **Public mirror repositories observed (for reference only — NOT redistributed here):**
  - `TheMuppets/proprietary_vendor_xiaomi_twolip` (`lineage-20` @ `ff07b5f9b9`, pushed `2023-02-24`)
  - `TheMuppets/proprietary_vendor_xiaomi_sdm660-common` (`lineage-20` @ `2c042d21c1`, pushed `2026-06-11`)
- **Licensing warning:** All proprietary blobs belong to Qualcomm Technologies, Inc., Xiaomi Inc., or the respective OEMs. Having SHA-1 hashes or public community mirrors does **not** grant redistribution permission. Extract locally or obtain explicit legal authorization before distributing builds.

## 6. Boot image and partition layout

### Verified upstream `lineage-20` layout (Static non-A/B, two-stage init)

Directly verified in `LineageOS/android_device_xiaomi_twolip` (`BoardConfig.mk`, `fstab.qcom`) and `sdm660-common` (`BoardConfigCommon.mk`):

| Setting | Value | Notes |
| --- | --- | --- |
| Slot scheme | Non-A/B (A-only) | `fstab.qcom` comments `# Non-A/B fstab.qcom variant` |
| Init mounting | Two-stage init (`first_stage_mount`) | Switched in commit `5b0a760` (`/dev/block/by-name/system`, `/dev/block/by-name/vendor`) |
| `BOARD_KERNEL_BASE` | `0x00000000` | Verified |
| `BOARD_KERNEL_PAGESIZE` | `4096` | Verified |
| `BOARD_FLASH_BLOCK_SIZE` | `131072` (`pagesize * 64`) | Verified |
| `BOARD_KERNEL_IMAGE_NAME` | `Image.gz-dtb` | Verified (kernel + appended DTB) |
| Boot image header version | Not explicitly set in `BoardConfigCommon.mk` (defaults to legacy v0 unless overridden by AOSP target rules) | **Unverified on device** — confirm with `unpack_bootimg` on stock `boot.img` in Phase 2 |
| `BOARD_BOOTIMAGE_PARTITION_SIZE` | `67,108,864` bytes (`0x04000000`, 64 MiB) | Verified |
| `BOARD_RECOVERYIMAGE_PARTITION_SIZE` | `67,108,864` bytes (`0x04000000`, 64 MiB) | Verified |
| `BOARD_SYSTEMIMAGE_PARTITION_SIZE` | `3,221,225,472` bytes (3.0 GiB) | Verified |
| `BOARD_VENDORIMAGE_PARTITION_SIZE` | `2,147,483,648` bytes (2.0 GiB) | Verified |
| `BOARD_CACHEIMAGE_PARTITION_SIZE` | `268,435,456` bytes (256 MiB) | Verified |
| Filesystems | `system`/`vendor`: `ext4` (`ro`); `data`/`cache`: `f2fs` preferred, `ext4` fallback; `modem`/`bluetooth`: `vfat`; `dsp`/`persist`: `ext4` | Verified |
| Encryption in `fstab.qcom` | `fileencryption=ice` (inline crypto engine / FBE) | Verify `fscrypt` v1 vs v2 compatibility on Linux 4.19 + AOSP 13 |
| Verified Boot | `BOARD_AVB_ENABLE := false` | Typical for unlocked community builds; `VENDOR_SECURITY_PATCH := 2018-11-01` |
| Kernel VINTF | `sdm660-common/manifest.xml`: `<manifest target-level="4">` + `<kernel target-level="5" />`; `twolip/configs/manifest.xml`: `<manifest target-level="3">` | **Mismatch to reconcile** in Phase 2 (`target-level="3"` vs `"4"`; `keymaster@3.0`, `vendor.goodix.hardware.fingerprint@1.0`) |

### Community-reported retrofitted dynamic partitions (NOT adopted yet)

- **Community reports** (OrangeFox R12 README and `shivrajtode/android_device_xiaomi_tulip-AERA#1`, Dec 2026) indicate many unofficial Android 13–17 `tulip` ROMs use **retrofitted dynamic partitions** pooling `system` (3 GiB) + `vendor` (2 GiB) + `cust` (**reported** `871,366,656` bytes / ~830.8 MiB on `mmcblk0p63`, vs. `872,415,232` on `whyred` — **1 MiB difference!**).
- **Critical safety warning:** Confirm exact byte sizes via `blockdev --getsize64` on real `tulip` hardware before ever adopting retrofitted dynamic partitions. For Phase 2 initial bringup, the **static non-A/B** layout from LineageOS `lineage-20` is simpler and safer unless AOSP 13 image size exceeds 3.0 GiB (see ADR-0004).
- **Ramdisk limit note (community-reported):** OrangeFox R12 notes pruning compressed ramdisk to fit under `33 MiB` on `tulip` — verify actual boot/recovery limits against stock images before finalizing recovery builds.

## 7. Hardware compatibility & verification matrix

No physical Xiaomi Redmi Note 6 Pro was available or flashed during Phase 1.

| Feature | Upstream `lineage-20` support | Community A13 ROM reports | Novamp OS physical test |
| --- | --- | --- | --- |
| Boot to Android 13 framework | Tree present (static non-A/B, K4.19) | Reported working (unofficial LOS 20, LMODROID, DerpFest, Evolution X) | **Untested** |
| Display (BOE/Tianma/Shenchao panels) | QDCM calibration XMLs included | Working; aftermarket touch panel sensitivity reported | **Untested** |
| Touch (NVT / Focaltech FT8719) | Drivers enabled in `tulip.config` | DT2W reported buggy on some 4.4 builds; DT2W updated in `sdm660-common` Nov 2026 | **Untested** |
| Wi-Fi (`qca_cld3`) & Bluetooth 5.0 | Declared in manifests / blobs | Working in community builds | **Untested** |
| RIL / LTE / Dual SIM / VoLTE / IMS | Legacy HIDL `radio@1.4` + QTI IMS | Working in community builds; requires stock IMS provisioning note | **Untested** |
| Rear & front cameras (4 sensors) | Legacy `camera.sdm660.so` + shim (`camera.provider@2.4/legacy/0`) | Historically prone to gralloc/shim regressions across Android versions | **Untested** |
| Audio (`@5.0`, `tas2557`) | Declared + ACDB blobs | Some community A13 builds note audio edge bugs (e.g., DerpFest 2025 note) | **Untested** |
| Fingerprint (Goodix / FPC) | Goodix `@1.0` + FPC extension declared | Working in community builds; verify both variants | **Untested** |
| GPS / Sensors / IR / FM | Declared in common/device trees | Mostly working; verify per-sensor calibration | **Untested** |
| Encryption (FBE / ICE / `fscrypt`) | `fileencryption=ice` in `fstab.qcom` | Community A13 4.19 builds report FBEv2; legacy recovery mismatch risks | **Untested** |
| SELinux enforcing | Legacy-um ruleset present | Some unofficial ROMs run enforcing; must validate denials for Novamp services | **Untested** |
| Keymaster / Gatekeeper / DRM | Keymaster 3.0 / QSEECom / Widevine blobs | Play Integrity / SafetyNet fails with unlocked bootloader | **Untested** |

## 8. Community development resources

- LineageOS Wiki (`twolip`): `https://wiki.lineageos.org/devices/twolip/`
- LineageOS `lineage-20` device/common/kernel repos:
  - `https://github.com/LineageOS/android_device_xiaomi_twolip`
  - `https://github.com/LineageOS/android_device_xiaomi_sdm660-common`
  - `https://github.com/LineageOS/android_kernel_xiaomi_sdm660`
- Xiaomi OEM Kernel Open Source (`tulip-p-oss`): `https://github.com/MiCode/Xiaomi_Kernel_OpenSource/tree/tulip-p-oss`
- Community dynamic-partition recovery reference: `https://github.com/Vektor010/OrangeFox-tulip-R12` (note: contains vendor blobs in its own tree — reference documentation only, do not copy blobs)
- Firmware archives (for local user extraction of stock images; verify Xiaomi anti-rollback index before any firmware flash): `https://xiaomifirmware.com/firmware/tulip/`
