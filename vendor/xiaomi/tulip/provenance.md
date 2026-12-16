# Proprietary Vendor Blob Provenance — Xiaomi Redmi Note 6 Pro (`tulip`)

> **Policy ([ADR-0006](../../../docs/decisions/0006-proprietary-vendor-blobs-policy.md)):** ZERO proprietary binaries, firmware images, libraries, or extracted vendor makefiles may be committed to `Inexra1/novamp-os`. This document records verified **metadata and provenance counts** extracted from upstream `proprietary-files*.txt` lists on `2026-12-16`.

## 1. Entry count summary (**1,141 total entries**)

| List (upstream `lineage-20`) | Entries | Notes |
| --- | ---: | --- |
| `device/xiaomi/twolip/proprietary-files.txt` | **646** | **570 camera** (135 camera libs + 16 `libmmcamera` + 26 configs + 2 actuators + 376 chromatix + 11 fw + 2 OIS + 2 watermark); 30 fingerprint; 11 sensors; 9 ACDB audio; 8 GPU fw; 6 thermal; 10 gatekeeper/keymaster/keystore; 1 audio amp; 1 Wi-Fi |
| `device/xiaomi/sdm660-common/proprietary-files.txt` | **489** | Core SDM660 userspace HALs, RIL, IMS, QMI, Adreno, DSP, DRM, media, NFC/BT/Wi-Fi, power, sensors |
| `device/xiaomi/sdm660-common/proprietary-files-fm.txt` | **4** | Optional Qualcomm FM radio blobs (only needed if `BOARD_HAVE_QCOM_FM := true`) |
| `device/xiaomi/sdm660-common/proprietary-files-ir.txt` | **2** | Consumer IR blobs |
| **Total** | **1,141** | **Do not commit any of these binaries to Git** |

## 2. Upstream OEM firmware provenance notes

Community `sdm660-common` blobs are pinned across multiple compatible Qualcomm SDM660/636 stock firmware builds (as documented in upstream `lineage-20` headers):

- **Device-specific (`twolip`):** Xiaomi Redmi Note 6 Pro stock MIUI firmware (`V12.0.1.0.PEKMIXM`, Android 9 / Pie baseline — verify exact build when dumping from device).
- **Common SDM660 (`sdm660-common`):** Cross-sourced from Xiaomi `jasmine`, Xiaomi `wayne` (`V11.0.3.0.PDCCNXM`), Xiaomi `jason` (`V12.0.1.0.PCHCNXM`), CAT `S62Pro` (core + FM), and LG `caymanslm` (`SKQ1.211103.001`).

**Legal & engineering caveat:** Redistribution rights for cross-device OEM firmware blobs are **not** established. Extracting locally from an authorized device dump or user-owned MIUI package avoids redistribution risk; any public binary distribution requires independent legal review.

## 3. Required `blob_fixup()` patches (verified from `sdm660-common/extract-files.sh`)

When running `extract-files.sh` on Android 13, these binary patches are applied locally via `patchelf` (`prebuilts/extract-tools`):

1. **`vendor/lib/hw/camera.sdm660.so`** — Add `DT_NEEDED` dependency on **`libcamera_sdm660_shim.so`** (adapts legacy 3-argument `GraphicBuffer::lock` ABI to Android 13's 5-argument signature).
2. **`vendor/bin/hw/mlipayd@1.1`** and **`vendor/lib64/libmlipay*.so`** — Strip obsolete `vendor.xiaomi.hardware.mtdservice@1.0.so` dependency.
3. **Firmware path rewrite in `libmlipay*.so` (and related payment libs per upstream script)** — Replace `/system/etc/firmware` with `/vendor/firmware\0\0\0\0` (null-padded in-place replacement to keep string length identical).

*(Note: verify the complete `blob_fixup()` function in the synced `device/xiaomi/sdm660-common/extract-files.sh` during Phase 3, as upstream `sdm660-common` receives occasional updates.)*

## 4. Camera sensor library anomaly to verify on real hardware

Upstream `twolip/proprietary-files.txt` includes `libSonyIMX376*RmscLibrary.so` and `ov13855_eeprom` entries alongside `S5K2L7`, `S5K5E8`, `S5K3T1`, and `OV02A10`. Confirm on physical hardware via `dumpsys media.camera` and `/sys` camera probe logs which sensor modules are actually populated on the target unit.
