# `device/xiaomi/tulip/` — Pure AOSP Device Integration Layer

This directory defines the **pure AOSP Android 13** product configuration for the **Xiaomi Redmi Note 6 Pro** (codename `tulip`, community alias `twolip`, Qualcomm SDM636, 4 GB RAM / 64 GB storage target).

> **Status:** Phase 2 **draft integration skeleton — NOT YET BUILT OR BOOT-TESTED**. No fabricated HAL binaries, copied LineageOS device trees, or proprietary blobs are stored here.

## Files in this directory

| File | Purpose |
| --- | --- |
| `AndroidProducts.mk` | Registers `novamp_tulip.mk` and `lunch` choices (`userdebug`, `user`, `eng`). |
| `novamp_tulip.mk` | Pure AOSP 13 product definition (`core_64_bit.mk`, `full_base_telephony.mk`, `product_launched_with_o_mr1.mk`, 4 GB Dalvik heap, `novamp_system.mk`). Zero `vendor/lineage` inheritance. |
| `device.mk` | Bridges `novamp_tulip` to local `device/xiaomi/twolip` hardware definitions and registers `libnovamp_core` + `novamp-diag`. |
| `BoardConfig.mk` | Verified SDM636 arm64/arm32 architecture, Linux 4.19 kernel config fragments, static ext4 partition sizes, Treble/VNDK settings, and optional upstream includes. |

## How `novamp_tulip` differs from `lineage_twolip`

1. **No LineageOS product stack:** omits `vendor/lineage`, LineageOS branding, updater, and Lineage-only system apps.
2. **Scoped Novamp layer:** adds only `libnovamp_core`, `novamp-diag`, and `system/novamp_system.mk` in Phase 2/3.
3. **Honest upstream gaps to strip in Phase 3:** `sdm660-common/sdm660.mk` currently references `XiaomiDoze`, `IFAAService`, `livedisplay@2.0`, `trust@1.0`, `overlay-lineage`, and `FM2`. Phase 3 must audit and decouple each of those when removing LineageOS dependencies from the synced tree.
4. **Screen height check:** Redmi Note 6 Pro has a physical `2280x1080` (19:9 notched) panel, while upstream `twolip/BoardConfig.mk` sets `TARGET_SCREEN_HEIGHT := 2160`. Re-verify during Phase 3 boot animation / display bringup.

## Related documentation

- [docs/sdm636-compatibility-deep-dive.md](../../../docs/sdm636-compatibility-deep-dive.md)
- [docs/device-compatibility-tulip.md](../../../docs/device-compatibility-tulip.md)
- [docs/camera-hardware-research.md](../../../docs/camera-hardware-research.md)
- [build/manifests/novamp-aosp13-tulip.xml](../../../build/manifests/novamp-aosp13-tulip.xml)
