#
# Copyright (C) 2026 Novamp OS Project
# SPDX-License-Identifier: Apache-2.0
#
# DRAFT — Phase 3 pure-AOSP device makefile for Xiaomi Redmi Note 6 Pro (tulip).
#
# PURE AOSP DECOUPLING POLICY:
# - Intentionally does NOT directly inherit device/xiaomi/twolip/device.mk or
#   device/xiaomi/sdm660-common/sdm660.mk blindly, because upstream sdm660.mk pulls
#   LineageOS-only extras (XiaomiDoze, IFAAService, vendor.lineage.livedisplay@2.0,
#   vendor.lineage.trust@1.0, overlay-lineage, ANT+, and FM2 via BOARD_HAVE_QCOM_FM:=true).
# - Instead, Phase 3 defines explicit pure-AOSP namespaces, verified device overlays,
#   and Novamp modules, and documents the exact upstream packages to pull via a
#   reviewed sdm660-common pure-AOSP hardware list (see patches/README.md).
#
# NOT YET BUILT: requires AOSP android-13.0.0_r75 sync, pre-build patches applied to
# the synced tree, and authorized local vendor extraction (vendor/xiaomi/tulip/extract-blobs.sh).
#

DEVICE_PATH := device/xiaomi/tulip

# Shared Soong namespace for Novamp OS Rust workspace (rust/Android.bp defines soong_namespace {})
# and read-only diagnostics AIDL contract (system/aidl/Android.bp defines soong_namespace {}).
PRODUCT_SOONG_NAMESPACES += \
    vendor/novamp/rust \
    vendor/novamp/system/aidl

# Upstream hardware Soong namespaces required once synced from novamp-aosp13-tulip.xml
# (referenced unconditionally only when present in the synced AOSP 13 tree):
PRODUCT_SOONG_NAMESPACES += \
    hardware/google/interfaces \
    hardware/google/pixel \
    hardware/xiaomi \
    vendor/qcom/opensource/usb/etc \
    device/xiaomi/sdm660-common \
    device/xiaomi/twolip

# Core pure-AOSP Novamp Rust library, read-only diagnostics CLI, and future Binder daemon
# (zero unsafe code, zero process killing, zero aggressive RAM cleaning).
PRODUCT_PACKAGES += \
    libnovamp_core \
    novamp-diag

# Uncomment once verified under AOSP 13 Soong (rust/novamp-diagd/Android.bp):
# PRODUCT_PACKAGES += \
#     novamp-diagd \
#     novamp_diagd.rc

# Verified device-specific hardware packages & overlays (NO overlay-lineage, NO FM2, NO ANT+):
PRODUCT_PACKAGES += \
    libcamera_sdm660_shim \
    NoCutoutOverlay \
    TulipWifiOverlay \
    fstab.qcom \
    init.device.rc \
    android.hardware.usb@1.0-service.basic

# Verified display calibration XMLs (3 physical panel sources matching kernel e7t DTSIs)
PRODUCT_COPY_FILES += \
    device/xiaomi/twolip/configs/display/qdcm_calib_data_boe_ft8719_fhdplus_video_mode_dsi_panel.xml:$(TARGET_COPY_OUT_VENDOR)/etc/qdcm_calib_data_boe_ft8719_fhdplus_video_mode_dsi_panel.xml \
    device/xiaomi/twolip/configs/display/qdcm_calib_data_shenchao_nt36672a_fhdplus_video_mode_dsi_panel.xml:$(TARGET_COPY_OUT_VENDOR)/etc/qdcm_calib_data_shenchao_nt36672a_fhdplus_video_mode_dsi_panel.xml \
    device/xiaomi/twolip/configs/display/qdcm_calib_data_tianma_nt36672a_fhdplus_video_mode_dsi_panel.xml:$(TARGET_COPY_OUT_VENDOR)/etc/qdcm_calib_data_tianma_nt36672a_fhdplus_video_mode_dsi_panel.xml

# Verified AOSP overlay (excludes overlay-lineage!)
DEVICE_PACKAGE_OVERLAYS += \
    device/xiaomi/twolip/overlay

# Camera/HAL3 baseline properties verified from twolip/properties.mk (no unsupported FPS flags)
PRODUCT_PROPERTY_OVERRIDES += \
    persist.vendor.bokeh.switch.lux=290 \
    persist.vendor.camera.HAL3.enabled=1 \
    persist.vendor.camera.depth.focus.cb=0 \
    persist.vendor.camera.exif.make=Xiaomi \
    persist.vendor.camera.expose.aux=1 \
    persist.vendor.camera.imglib.usefdlite=1 \
    persist.vendor.camera.isp.clock.optmz=0 \
    persist.vendor.camera.isp.turbo=1 \
    persist.vendor.camera.linkpreview=0 \
    persist.vendor.camera.preview.ubwc=0 \
    persist.vendor.camera.stats.test=0 \
    persist.vendor.imx376_ofilm.light.lux=275 \
    persist.vendor.imx376_ofilm.low.lux=290 \
    persist.vendor.imx376_sunny.light.lux=275 \
    persist.vendor.imx376_sunny.low.lux=290

# Pure-AOSP common hardware list derived from sdm660-common/sdm660.mk @ f90dd88e
# (removes XiaomiDoze, IFAAService, LiveDisplay, Trust, overlay-lineage, ANT+, FM2;
# inherits vendor/xiaomi/sdm660-common/sdm660-common-vendor.mk via if-exists).
$(call inherit-product, device/xiaomi/tulip/sdm660_pure_aosp.mk)

# Inherit extracted device-specific proprietary vendor makefile when present locally (ADR-0006)
$(call inherit-product-if-exists, vendor/xiaomi/twolip/twolip-vendor.mk)

# Future 6-app Novamp suite targets (Novamp Files and Novamp Music are EXCLUDED):
#   NovampBrowser  (org.novamp.browser)
#   NovampCamera   (org.novamp.camera)
#   NovampSettings (org.novamp.settings)
#   NovampMonitor  (org.novamp.monitor)
#   NovampNotes    (org.novamp.notes)
#   NovampMedia    (org.novamp.media)  [MVP implemented in apps/novamp-media/]
#
# Proprietary Google apps (Play Store, YouTube, Drive, Files by Google) are NOT bundled;
# see docs/gms-and-google-apps.md.
