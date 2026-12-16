#
# Copyright (C) 2026 Novamp OS Project
# SPDX-License-Identifier: Apache-2.0
#
# DRAFT — Phase 3 pure AOSP BoardConfig for Xiaomi Redmi Note 6 Pro (tulip, SDM636).
#
# Verified baseline values cross-checked against pinned upstream commits (2026-12-16):
#   LineageOS/android_device_xiaomi_twolip        @ 5b0a7602e01d513db4a6166bded30cfec93b0567
#   LineageOS/android_device_xiaomi_sdm660-common @ f90dd88e6ed00c18bad5dd75454f6756685cc318
#   LineageOS/android_kernel_xiaomi_sdm660        @ 365e6cbdef02a80f31b5b0f9629b07a3701e98dc
#
# NOT YET BUILT WITH SOONG/KATI OR BOOT-TESTED. Verify exact partition sizes on physical
# hardware via `blockdev --getsize64` before considering dynamic partitions (ADR-0004).
#

# Include upstream hardware BoardConfig FIRST so Novamp pure-AOSP overrides below win.
# Optional include (-include) prevents hard failures when inspecting this standalone repo.
-include device/xiaomi/sdm660-common/BoardConfigCommon.mk
-include vendor/xiaomi/twolip/BoardConfigVendor.mk

# Required for Android 13 prebuilt vendor ELF copy rules when inheriting sdm660-common
BUILD_BROKEN_ELF_PREBUILT_PRODUCT_COPY_FILES := true

# Bootloader & platform
TARGET_BOOTLOADER_BOARD_NAME := sdm660
TARGET_NO_BOOTLOADER := true
BOARD_VENDOR := xiaomi
TARGET_BOARD_PLATFORM := sdm660
BOARD_USES_QCOM_HARDWARE := true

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

# Display properties (verified across ALL 3 e7t panel DTSIs in kernel_xiaomi_sdm660 @ 365e6cb:
# dsi-panel-{boe-e7t-ft8719,shenchao-e7t-nt36672a,tianma-e7t-nt36672a}-1080p-video.dtsi
# all declare qcom,mdss-dsi-panel-width=<1080> and qcom,mdss-dsi-panel-height=<2280>).
TARGET_SCREEN_WIDTH := 1080
TARGET_SCREEN_HEIGHT := 2280
TARGET_SCREEN_DENSITY := 440

# Kernel (Linux 4.19.325, ADR-0003; see kernel/xiaomi/tulip/kernel-spec.env)
# Phase 5 audit: sdm660-perf_defconfig sets CONFIG_LTO_CLANG=y and sdm660.config sets
# CONFIG_QCA_CLD_WLAN=m (module) + CONFIG_BUILD_ARM64_APPENDED_DTB_IMAGE=y.
# AOSP android-13.0.0_r75 ships prebuilts/clang/host/linux-x86 (NO gcc-4.9!), and pure AOSP
# does NOT ship LineageOS's vendor/lineage/build/tasks/kernel.mk — build Image.gz-dtb first
# (via build/scripts/novamp_build_rom.sh) and pass TARGET_PREBUILT_KERNEL at build time.
TARGET_KERNEL_SOURCE := kernel/xiaomi/sdm660
TARGET_KERNEL_VERSION := 4.19
TARGET_KERNEL_CLANG_COMPILE := true
TARGET_KERNEL_CONFIG := \
    vendor/sdm660-perf_defconfig \
    vendor/xiaomi/sdm660.config \
    vendor/xiaomi/tulip.config
BOARD_KERNEL_CMDLINE := \
    androidboot.configfs=true \
    androidboot.hardware=qcom \
    androidboot.usbcontroller=a800000.dwc3 \
    ehci-hcd.park=3 \
    loop.max_part=7 \
    lpm_levels.sleep_disabled=1 \
    msm_rtb.filter=0x37 \
    printk.devkmsg=on \
    sched_enable_hmp=1 \
    sched_enable_power_aware=1 \
    service_locator.enable=1 \
    usbcore.autosuspend=7 \
    user_debug=31
BOARD_KERNEL_BASE := 0x00000000
BOARD_KERNEL_PAGESIZE := 4096
BOARD_KERNEL_IMAGE_NAME := Image.gz-dtb
BOARD_FLASH_BLOCK_SIZE := 131072 # BOARD_KERNEL_PAGESIZE * 64

# Partitions (conservative static non-A/B layout; ADR-0004 remains Proposed)
BOARD_BOOTIMAGE_PARTITION_SIZE := 0x04000000     # 64 MiB (verified BoardConfigCommon.mk)
BOARD_RECOVERYIMAGE_PARTITION_SIZE := 0x04000000 # 64 MiB (verified BoardConfigCommon.mk)
BOARD_SYSTEMIMAGE_PARTITION_SIZE := 3221225472   # 3.0 GiB (verified twolip BoardConfig.mk)
BOARD_SYSTEMIMAGE_PARTITION_TYPE := ext4
BOARD_VENDORIMAGE_PARTITION_SIZE := 2147483648   # 2.0 GiB (verified twolip BoardConfig.mk)
BOARD_VENDORIMAGE_FILE_SYSTEM_TYPE := ext4
BOARD_CACHEIMAGE_PARTITION_SIZE := 268435456     # 256 MiB (verified BoardConfigCommon.mk)
BOARD_CACHEIMAGE_FILE_SYSTEM_TYPE := ext4
TARGET_COPY_OUT_VENDOR := vendor
TARGET_USERIMAGES_USE_EXT4 := true
TARGET_USERIMAGES_USE_F2FS := true

# Mount-point symlinks expected by Qualcomm vendor blobs
BOARD_ROOT_EXTRA_SYMLINKS := \
    /vendor/dsp:/dsp \
    /vendor/firmware_mnt:/firmware \
    /vendor/bt_firmware:/bt_firmware \
    /mnt/vendor/persist:/persist

# Display & Camera HAL flags (verified BoardConfigCommon.mk)
TARGET_USES_QTI_CAMERA_DEVICE := true
TARGET_USES_HWC2 := true
TARGET_USES_GRALLOC1 := true
TARGET_USES_GRALLOC4 := true
TARGET_USES_ION := true

# Recovery fstab (verified twolip path; has NO zram entry — do not invent swap settings)
TARGET_RECOVERY_FSTAB := device/xiaomi/twolip/rootdir/etc/fstab.qcom

# Init library (requires TARGET_DEVICE filter patch in sdm660-common/Android.mk for "tulip")
TARGET_INIT_VENDOR_LIB := //device/xiaomi/sdm660-common:libinit_sdm660
TARGET_RECOVERY_DEVICE_MODULES := libinit_sdm660
TARGET_FS_CONFIG_GEN := device/xiaomi/sdm660-common/config.fs

# VINTF manifests & matrix
# Phase 4 pure-AOSP manifest derived verbatim from sdm660-common/manifest.xml @ f90dd88e,
# stripping com.dsi.ant, vendor.lineage.livedisplay, and vendor.qti.hardware.fm.
# NOTE (Phase 5 blocker): verify keymaster@3.0 service vs keymaster@4.0.vendor lib and
# audit vendor.xiaomi.hardware.mlipay@1.1 using readelf -d + `m check-vintf-all`.
DEVICE_FRAMEWORK_MANIFEST_FILE := device/xiaomi/sdm660-common/framework_manifest.xml
DEVICE_MANIFEST_FILE := \
    device/xiaomi/tulip/vintf/manifest_pure_aosp.xml \
    device/xiaomi/twolip/configs/manifest.xml
DEVICE_MATRIX_FILE := device/xiaomi/sdm660-common/compatibility_matrix.xml

# SELinux (legacy Qualcomm baseline + Novamp read-only diagnostics policy; keep enforcing).
# Note: sdm660-common/sepolicy/private/system_app.te grants hal_client_domain(system_app, hal_mlipay).
# SYSTEM_EXT_PRIVATE_SEPOLICY_DIRS wires Novamp's coredomain novamp_diagd policy & file_contexts.
BOARD_VENDOR_SEPOLICY_DIRS += device/xiaomi/sdm660-common/sepolicy/vendor
PRODUCT_PRIVATE_SEPOLICY_DIRS += device/xiaomi/sdm660-common/sepolicy/private
PRODUCT_PUBLIC_SEPOLICY_DIRS += device/xiaomi/sdm660-common/sepolicy/public
SYSTEM_EXT_PRIVATE_SEPOLICY_DIRS += vendor/novamp/system/sepolicy/private

# Wi-Fi (qca_cld3)
# Phase 6 upstream check: qcacld-3.0/Kbuild sets MODNAME := wlan -> builds wlan.ko (NOT qca_cld3_wlan.ko).
# sdm660-common/rootdir/etc/init.target.rc:100 runs `insmod /vendor/lib/modules/wlan.ko`.
# sdm660-common/Android.mk:13-25 symlinks /vendor/firmware/wlan/qca_cld/{WCNSS_qcom_cfg.ini,wlan_mac.bin}.
# twolip/proprietary-files.txt:685 ships vendor/bin/cnss-daemon (from jasmine V11.0.8.0.QDIMIXM).
# In pure AOSP (no kernel.mk), novamp_build_rom.sh passes built *.ko via BOARD_VENDOR_KERNEL_MODULES.
BOARD_WLAN_DEVICE := qcwcn
BOARD_HOSTAPD_DRIVER := NL80211
BOARD_HOSTAPD_PRIVATE_LIB := lib_driver_cmd_$(BOARD_WLAN_DEVICE)
BOARD_WPA_SUPPLICANT_DRIVER := NL80211
BOARD_WPA_SUPPLICANT_PRIVATE_LIB := lib_driver_cmd_$(BOARD_WLAN_DEVICE)
WIFI_DRIVER_DEFAULT := qca_cld3
WIFI_DRIVER_STATE_CTRL_PARAM := "/dev/wlan"
WIFI_DRIVER_STATE_OFF := "OFF"
WIFI_DRIVER_STATE_ON := "ON"
WIFI_HIDL_FEATURE_DUAL_INTERFACE := true
WIFI_HIDL_UNIFIED_SUPPLICANT_SERVICE_RC_ENTRY := true
WPA_SUPPLICANT_VERSION := VER_0_8_X

# Explicitly disable optional LineageOS-era ANT+ / FM flags in pure AOSP default
BOARD_ANT_WIRELESS_DEVICE :=
BOARD_HAVE_QCOM_FM := false
BOARD_HAVE_IR := true

# Project Treble & VNDK (Android 13 baseline)
PRODUCT_FULL_TREBLE_OVERRIDE := true
BOARD_VNDK_VERSION := current
BOARD_AVB_ENABLE := false

# Vendor security patch reported by upstream twolip baseline (ancient — do NOT spoof!)
VENDOR_SECURITY_PATCH := 2018-11-01
