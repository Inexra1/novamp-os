# `device/xiaomi/tulip/` — Device Integration Boundary

No device tree files (`BoardConfig.mk`, `device.mk`, `fstab.qcom`, overlays, or SEPolicy) are fabricated or vendored here in Phase 1.

## Upstream reference (verified 2026-12-16)

- Device tree: `LineageOS/android_device_xiaomi_twolip` — branch `lineage-20` (observed head `5b0a7602e0`, `2023-06-27`)
- Common SDM660 tree: `LineageOS/android_device_xiaomi_sdm660-common` — branch `lineage-20` (observed head `f90dd88e6e`, `2026-11-15`)

Note: LineageOS uses the codename **`twolip`** because `tulip` is already assigned to the ZTE Axon 7 Mini. See [ADR-0002](../../../docs/decisions/0002-tulip-vs-twolip-codename-and-lineage-dependencies.md).

## Phase 2 porting checklist

- [ ] Replace `lineage_twolip.mk` (`vendor/lineage/config/common_full_phone.mk`) with a pure AOSP `novamp_tulip.mk`.
- [ ] Audit and decouple Lineage-specific HAL packages (`vendor.lineage.livedisplay@2.0`, `vendor.lineage.trust@1.0-service`).
- [ ] Reconcile VINTF manifest `target-level="3"` (`twolip/configs/manifest.xml`) vs `target-level="4"` (`sdm660-common/manifest.xml`).
- [ ] Keep `TARGET_OTA_ASSERT_DEVICE := tulip,twolip`.
- [ ] Confirm boot image header version, `cust` partition size, and `fscrypt` version on physical hardware before adopting dynamic partitions (see [ADR-0004](../../../docs/decisions/0004-static-vs-retrofitted-dynamic-partitions.md)).
- [ ] Verify `libcamera_sdm660_shim` builds cleanly against AOSP 13 `android-13.0.0_r75`.
