# `vendor/xiaomi/tulip/` — Proprietary Vendor Blob Policy

**No proprietary vendor blobs are stored in this repository.**

Do **not** commit `.so`, `.bin`, `.mbn`, `.elf`, `.img`, firmware files, or extracted `proprietary/` trees here. `.gitignore` and `build/scripts/validate_repo.py` enforce this rule. See [ADR-0006](../../../docs/decisions/0006-proprietary-vendor-blobs-policy.md).

## Provenance summary (verified 2026-12-16)

Inspected headers from upstream `proprietary-files.txt` on `lineage-20`:

- **`LineageOS/android_device_xiaomi_twolip`** (685 lines):
  - Camera HAL/libs/configs/firmware: `tulip V10.3.6.0.PEKMIXM`
  - Camera watermark & Wi-Fi firmware: `jasmine V11.0.8.0.QDIMIXM`
  - Sensors (subset): `PL2_sprout` Android 10 `QKQ1.190828.002 00WW_4_150`
  - Audio ACDB/`tas2557`, Goodix fingerprint, Gatekeeper, Keymaster QTI, thermal, graphics firmware
- **`LineageOS/android_device_xiaomi_sdm660-common`** (555 lines):
  - Primary: `jasmine V11.0.28.0.QDIMIXM`
  - Secondary: `Cat S62 Pro` Android 11 `RKQ1.210406.002 1.015.00`
  - Additional: `wayne V11.0.3.0.PDCCNXM` (Mlipay), `jason V12.0.1.0.PCHCNXM` (Soter), `caymanslm SKQ1.211103.001` (power-off alarm)

## Obtaining blobs locally in Phase 2

1. Acquire firmware legally for your own hardware (final stock Global MIUI for `tulip`: `V12.0.1.0.PEKMIXM`, Android 9, or `V10.3.6.0.PEKMIXM` for camera blobs matching upstream SHA-1 hashes) or pull from an authorized device over ADB.
2. Run the upstream `extract-files.sh` workflow locally inside your AOSP workspace (requires `LineageOS/android_tools_extract-utils`).
3. Note: Public community mirrors such as `TheMuppets/proprietary_vendor_xiaomi_twolip` and `TheMuppets/proprietary_vendor_xiaomi_sdm660-common` exist for reference, but **their availability does not grant redistribution permission** for copyrighted Qualcomm/Xiaomi binaries.
