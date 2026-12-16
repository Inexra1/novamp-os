#
# Copyright (C) 2026 Novamp OS Project
# SPDX-License-Identifier: Apache-2.0
#
# DRAFT — Phase 2 pure AOSP BoardConfig for Xiaomi Redmi Note 6 Pro (tulip, SDM636).
#
# Verified baseline values cross-checked against:
#   LineageOS/android_device_xiaomi_twolip        @ 5b0a7602e01d513db4a6166bded30cfec93b0567
#   LineageOS/android_device_xiaomi_sdm660-common @ f90dd88e6ed00c18bad5dd75454f6756685cc318
#
# NOT YET BUILT OR BOOT-TESTED. Verify exact partition sizes on physical hardware
# using `blockdev --getsize64` before enabling dynamic partitions (ADR-0004).
#

# Architecture (Qualcomm Snapdragon 636, Kryo 260, arm64 primary + arm32 secondary)
TARGET_ARCH := arm64
TARGET_ARCH_VARIANT := armv8-a
TARGET_CPU_ABI := arm64-v8a
TARGET_CPU_ABI2 :=
TARGET_CPU_VARIANT := generic
TARGET_CPU_VARIANT_RUNTIME := cortex-a73

TARGET_2ND_ARCH := arm
TARGET_2ND_ARCH_VARIANT := armv8-a
TARGET_2ND_CPU_ABI := armeabi-v7a
TARGET_2ND_CPU_ABI2 := armeabi
TARGET_2ND_CPU_VARIANT := generic
TARGET_2ND_CPU_VARIANT_RUNTIME := cortex-a73

# Device assertions (accept both Xiaomi codename "tulip" and LineageOS alias "twolip")
TARGET_OTA_ASSERT_DEVICE := tulip,twolip

# Display properties
# Note: Redmi Note 6 Pro physical panel is 2280x1080 (19:9 notched). Upstream twolip
# sets TARGET_SCREEN_HEIGHT := 2160 for boot animation; re-verify during Phase 3 bringup.
TARGET_SCREEN_WIDTH := 1080
TARGET_SCREEN_HEIGHT := 2160
TARGET_SCREEN_DENSITY := 440

# Kernel (Linux 4.19.325, ADR-0003; see kernel/xiaomi/tulip/kernel-spec.env)
TARGET_KERNEL_SOURCE := kernel/xiaomi/sdm660
TARGET_KERNEL_VERSION := 4.19
TARGET_KERNEL_CONFIG := \
    vendor/sdm660-perf_defconfig \
    vendor/xiaomi/sdm660.config \
    vendor/xiaomi/tulip.config
BOARD_KERNEL_BASE := 0x00000000
BOARD_KERNEL_PAGESIZE := 4096
BOARD_KERNEL_IMAGE_NAME := Image.gz-dtb
BOARD_FLASH_BLOCK_SIZE := 131072 # BOARD_KERNEL_PAGESIZE * 64

# Partitions (conservative static non-A/B layout; ADR-0004 remains Proposed)
BOARD_SYSTEMIMAGE_PARTITION_SIZE := 3221225472 # 3.0 GiB (verified against twolip BoardConfig.mk)
BOARD_SYSTEMIMAGE_PARTITION_TYPE := ext4
BOARD_VENDORIMAGE_PARTITION_SIZE := 2147483648 # 2.0 GiB (verified against twolip BoardConfig.mk)
BOARD_VENDORIMAGE_FILE_SYSTEM_TYPE := ext4
BOARD_CACHEIMAGE_PARTITION_SIZE := 268435456   # 256 MiB (verified against sdm660-common)
BOARD_CACHEIMAGE_FILE_SYSTEM_TYPE := ext4

# Project Treble & VNDK (Android 13 baseline)
PRODUCT_FULL_TREBLE_OVERRIDE := true
BOARD_VNDK_VERSION := current
BOARD_AVB_ENABLE := false

# Vendor security patch reported by upstream twolip baseline (ancient — document honestly!)
VENDOR_SECURITY_PATCH := 2018-11-01

# Include upstream common hardware BoardConfig and local vendor BoardConfig when present.
# Optional include avoids silent failures when inspecting this standalone repo.
-include device/xiaomi/sdm660-common/BoardConfigCommon.mk
-include vendor/xiaomi/twolip/BoardConfigVendor.mk
