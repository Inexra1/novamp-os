#
# Copyright (C) 2026 Novamp OS Project
# SPDX-License-Identifier: Apache-2.0
#
# DRAFT — Phase 2 pure AOSP Android 13 product definition for Xiaomi Redmi Note 6 Pro (tulip).
#
# PURE AOSP POLICY (ADR-0001 / ADR-0002):
# - Strictly Android 13 (android-13.0.0_r75). No Android 14+ components.
# - Intentionally does NOT inherit vendor/lineage or LineageOS product packages.
# - Reuses community device/common trees ONLY as hardware bringup references.
# - NOT YET BUILT: requires AOSP sync + upstream sdm660-common/twolip + local vendor blobs.
#

# Base pure AOSP 64-bit telephony configuration
$(call inherit-product, $(SRC_TARGET_DIR)/product/core_64_bit.mk)
$(call inherit-product, $(SRC_TARGET_DIR)/product/full_base_telephony.mk)

# Target launch API level (Android 8.1 / Oreo MR1 launched device; verified in LineageOS/android_build)
$(call inherit-product, $(SRC_TARGET_DIR)/product/product_launched_with_o_mr1.mk)

# Conservative Dalvik heap tuned for 4 GB RAM hardware (matches init_sdm660.cpp >3072 MiB tier).
# Does NOT modify kernel VM/lmkd or introduce aggressive process killing.
$(call inherit-product, frameworks/native/build/phone-xxhdpi-4096-dalvik-heap.mk)

# Inherit Novamp OS lightweight system layer configuration
$(call inherit-product-if-exists, vendor/novamp/system/novamp_system.mk)

# Inherit Novamp device integration layer for tulip
$(call inherit-product, device/xiaomi/tulip/device.mk)

# Product identity
PRODUCT_NAME := novamp_tulip
PRODUCT_DEVICE := tulip
PRODUCT_BRAND := Xiaomi
PRODUCT_MANUFACTURER := Xiaomi
PRODUCT_MODEL := Redmi Note 6 Pro

# Preserve Xiaomi board/vendor identifiers for OTA assertions and hardware matching
PRODUCT_GMS_CLIENTID_BASE := android-xiaomi
TARGET_VENDOR_PRODUCT_NAME := tulip

# Keep build fingerprint neutral until Phase 3 CTS/SafetyNet/signing policy is finalized.
# Do NOT hardcode LineageOS branding or spoof unsupported security patch levels.
