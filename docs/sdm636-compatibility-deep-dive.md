# SDM636 / Redmi Note 6 Pro (`tulip`) — Subsystem Compatibility Deep Dive

> **Evidence discipline:** Facts below are separated strictly into **(a) Verified upstream/config evidence** (inspected via GitHub API on `2026-12-16` from `LineageOS/android_device_xiaomi_{twolip,sdm660-common}`, `lineage-20`), **(b) Published hardware specs / community reports**, and **(c) Unverified / requires physical device testing**. No subsystem is claimed to work on Novamp OS because no build has been flashed yet.

## 1. Platform & hardware baseline

| Component | Specification | Source tier |
| --- | --- | --- |
| SoC | Qualcomm Snapdragon 636 (SDM636, `sdm660` family tree) | Verified spec |
| CPU | Kryo 260 octa-core (`4x 1.8 GHz + 4x 1.6 GHz`, `arm64-v8a` + `armeabi-v7a`) | Verified spec + `BoardConfigCommon.mk` |
| GPU / ISP | Adreno 509 / Qualcomm Spectra 160 ISP | Published spec |
| Memory / storage target | **4 GB RAM**, **64 GB eMMC 5.1** (3 GB variant also exists; `init_sdm660.cpp` branches at `>3072 MiB`) | Verified upstream `init_sdm660.cpp` + project target |
| Display | 6.26" IPS LCD, `2280x1080` (19:9 notched); 3 panel sources (`boe_ft8719`, `shenchao_nt36672a`, `tianma_nt36672a`) | Published spec + verified `twolip/configs/display/` |
| Launch OS / vendor patch | Android 8.1 (`product_launched_with_o_mr1.mk`), `VENDOR_SECURITY_PATCH := 2018-11-01` | Verified `twolip/BoardConfig.mk` |
| Codename note | Xiaomi **`tulip`**; LineageOS uses **`twolip`** (to avoid collision with ZTE Axon 7 Mini `tulip`) | Verified LineageOS wiki / repo |

## 2. Device tree & pure-AOSP boundary

- Upstream `LineageOS/android_device_xiaomi_twolip` (`5b0a7602e01d513db4a6166bded30cfec93b0567`) inherits `LineageOS/android_device_xiaomi_sdm660-common` (`f90dd88e6ed00c18bad5dd75454f6756685cc318`).
- `sdm660.mk` references LineageOS-only extras that must be audited/excluded for pure AOSP: `XiaomiDoze`, `IFAAService`, `livedisplay@2.0`, `trust@1.0`, `overlay-lineage`, and optional `FM2`.
- Pure AOSP `novamp_tulip` ([device/xiaomi/tulip/novamp_tulip.mk](../device/xiaomi/tulip/novamp_tulip.mk)) omits `vendor/lineage` entirely.

## 3. Kernel, storage, and power/RAM findings

- **Kernel target:** `LineageOS/android_kernel_xiaomi_sdm660` (`lineage-20`, commit `365e6cbdef02a80f31b5b0f9629b07a3701e98dc`, Linux **4.19.325**). OEM stock `MiCode/Xiaomi_Kernel_OpenSource` (`tulip-p-oss`) is stuck on Linux **4.4.153** and serves as reference only.
- **CPU governor / scheduler:** `init.qcom.power.rc` selects `schedutil` (`up_rate_limit_us 500`, `down_rate_limit_us 20000`) and configures `write /sys/block/sda/queue/scheduler cfq`.
- **Caveat #1 — eMMC vs. UFS path mismatch:** `tulip` uses eMMC (`mmcblk0`), not UFS (`sda`). Verify active block scheduler nodes on physical hardware in Phase 3.
- **Caveat #2 — `zram` swap absent in `fstab.qcom`:** `init.target.rc` runs `swapon_all /vendor/etc/fstab.qcom`, while verified `twolip/rootdir/etc/fstab.qcom` has **no** `zram` entry. Confirm memory-pressure behavior before adding conservative `zram` (ADR-0007).
- **Thermal / power HAL:** Uses `thermal-engine` and `android.hardware.power-service.xiaomi-libperfmgr` (`hardware/xiaomi/aidl/power-libperfmgr/Android.mk`). Note: that module links `libperfmgr` and `pixel-power-ext-V1-ndk` and checks that `hardware/google/interfaces` and `hardware/google/pixel` are in `PRODUCT_SOONG_NAMESPACES`.

## 4. Partitions, boot, and recovery

- Static non-A/B ext4 layout verified from `BoardConfig.mk` / `BoardConfigCommon.mk`:
  - `system`: `3,221,225,472` bytes (3.0 GiB)
  - `vendor`: `2,147,483,648` bytes (2.0 GiB)
  - `cache`: `268,435,456` bytes (256 MiB)
  - Community reports also note `cust` (`871,366,656` bytes) unused on pure AOSP; do **not** enable retrofitted dynamic partitions until exact `blockdev --getsize64` output is captured from hardware (ADR-0004 stays Proposed).
- `BOARD_AVB_ENABLE := false`, `BOARD_KERNEL_BASE := 0x00000000`, `BOARD_KERNEL_PAGESIZE := 4096`, `BOARD_KERNEL_IMAGE_NAME := Image.gz-dtb`.
- **Recovery requirement:** Only pair a Linux 4.19-compatible recovery with a Linux 4.19 ROM image; never mix 4.4 and 4.19 kernels/ramdisks.

## 5. VINTF & SELinux audit

| Area | Verified upstream state | Risk / Phase 3 action |
| --- | --- | --- |
| Keymaster mismatch | `sdm660.mk` requests `keymaster@4.0.vendor`, while `twolip/configs/manifest.xml` declares `keymaster@3.0` (`target-level` **3** vs **4**; kernel compatibility level **5**) | **High:** Run `m check-vintf-all` after sync and verify exact HAL version supported by extracted vendor blobs |
| Compatibility matrix | `sdm660-common/configs/compatibility_matrix.xml` and `framework_manifest.xml` exist upstream | Reconcile against pure AOSP `android-13.0.0_r75` matrix without LineageOS HIDL interfaces (`livedisplay`, `trust`) |
| SELinux base | `LineageOS/android_device_qcom_sepolicy` (`lineage-20.0-legacy-um`), plus `sdm660-common/sepolicy/{public,private}` (`attributes`, `system_app.te`) | **Enforcing required** on user/release builds; audit all `avc: denied` logs after boot without leaving `permissive` |
| Future Novamp services | No daemon yet; `novamp-diag` is read-only CLI | Dedicated unprivileged domain planned in [rust-binder-aidl-design.md](rust-binder-aidl-design.md) |

## 6. Subsystem-by-subsystem HAL status (verified upstream refs vs. testing status)

| Subsystem | Upstream Android 13 HAL / config | Phase 2 status |
| --- | --- | --- |
| **Audio** | `android.hardware.audio@5.0`, `tas2557` amp, 9 `twolip` ACDB files | Referenced; untested on Novamp OS |
| **Display** | `composer@2.1`, `gralloc.sdm660` / `mapper@3.0,4.0`, 3 QDCM panel XMLs; note `TARGET_SCREEN_HEIGHT := 2160` vs `2280` physical panel | Referenced; verify panel notch/density/bootanim |
| **Camera** | `provider@2.4`/`2.6`, `device@3.5`, `camera.sdm660.so` + `libcamera_sdm660_shim.so`, 570 vendor entries | See [camera-hardware-research.md](camera-hardware-research.md) |
| **Wi-Fi / BT** | `wifi@1.0` (`qca_cld3`), `component-overrides.xml` enables Bluetooth AVRCP controller, HID device, SAP | Referenced; untested |
| **GPS / GNSS** | `gnss@2.0` | Referenced; untested |
| **Sensors / FP** | `sensors@1.0`, `fingerprint@2.3` (30 vendor entries — Goodix/FPC variants) | Referenced; verify exact sensor variant on device |
| **IR / FM** | 2 IR blobs; 4 optional FM blobs (`S62Pro`) | IR optional/pending test; FM disabled by default |
| **Crypto / Health / Light / Vibrator / RIL** | `keymaster@3.0` vs `@4.0` (above), `health@2.1`, `light-service.xiaomi`, `vibrator@1.0`, `radio@1.5` | Keymaster mismatch blocks blind assumptions |
| **USB / IPA / Data** | `vendor/qcom/opensource/usb`, `data-ipa-cfg-mgr-legacy-um`, `dataservices` | Added to pinned manifest; untested |

## 7. Major unknown items (must be gathered from physical `tulip`)

1. Exact partition byte sizes via `blockdev --getsize64`.
2. Actual display panel variant (`boe` / `shenchao` / `tianma`) and fingerprint vendor (Goodix vs FPC).
3. Actual populated front/rear camera sensor modules (`dumpsys media.camera`).
4. Verified keymaster (`@3.0` vs `@4.0`) supported by device firmware + `persist`/TEE integrity.
5. `media_codecs_performance` real fps & thermal behavior under sustained 1080p/4K encoding.
