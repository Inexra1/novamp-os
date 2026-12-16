# ADR-0002: Keep `tulip` project naming while tracking upstream `twolip` & CAF dependencies

- **Status:** Accepted (Phase 1)
- **Date:** 2026-12-16

## Context

Xiaomi's official codename for the Redmi Note 6 Pro is `tulip`. LineageOS uses `twolip` because `tulip` collides with ZTE Axon 7 Mini. Additionally, `LineageOS/android_device_xiaomi_twolip` depends on `sdm660-common`, `hardware/xiaomi`, `device/qcom/sepolicy-legacy-um`, `hardware/qcom-caf/sdm660/{audio,display,media}`, `hardware/lineage/compat`, and `vendor/lineage`.

## Decision

1. Use `tulip` for Novamp OS documentation, directory paths (`device/xiaomi/tulip/`, `kernel/xiaomi/tulip/`, `vendor/xiaomi/tulip/`), and product naming (`novamp_tulip`).
2. Keep upstream LineageOS repository names intact (`twolip`) in `build/manifests/novamp-aosp13-tulip.xml` and documentation so references stay accurate and resolvable.
3. Keep `TARGET_OTA_ASSERT_DEVICE := tulip,twolip` when porting device configs, and preserve codename normalization (`tulip` <-> `twolip`) in `novamp-core`.
4. Do **not** adopt `vendor/lineage` branding/product makefiles; replace them with pure AOSP inheritance in Phase 2 while tracking minimal CAF/compat dependencies explicitly.

## Consequences

- Zero confusion when cross-referencing upstream commits or Xiaomi firmware packages.
- Requires explicit Phase 2 porting work to decouple `lineage_twolip.mk`, `vendor.lineage.livedisplay`, and `vendor.lineage.trust` from pure AOSP.
