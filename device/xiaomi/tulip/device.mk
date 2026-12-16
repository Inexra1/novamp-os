#
# Copyright (C) 2026 Novamp OS Project
# SPDX-License-Identifier: Apache-2.0
#
# DRAFT — Phase 2 device makefile bridging pure AOSP Novamp OS with upstream
# SDM660/twolip hardware references.
#
# NOT YET BUILT: requires full AOSP 13 sync and authorized local vendor extraction.
#

DEVICE_PATH := device/xiaomi/tulip

# Reference upstream device hardware definitions when synced locally via
# build/manifests/novamp-aosp13-tulip.xml.
# NOTE (Phase 3 audit): sdm660-common/sdm660.mk pulls LineageOS-specific extras
# (XiaomiDoze, livedisplay@2.0, trust@1.0, IFAAService, overlay-lineage).
# Phase 3 must extract/gate pure-AOSP hardware packages cleanly instead of
# leaving unresolved LineageOS dependencies.
$(call inherit-product-if-exists, device/xiaomi/twolip/device.mk)

# Register Novamp OS Rust workspace when linked at vendor/novamp/rust
PRODUCT_SOONG_NAMESPACES += \
    vendor/novamp/rust/novamp-core \
    vendor/novamp/rust/novamp-diag

# Pure-AOSP, read-only Novamp core library and diagnostics CLI (zero unsafe code).
# No background daemon, no kernel memory edits, no aggressive process killing.
PRODUCT_PACKAGES += \
    libnovamp_core \
    novamp-diag

# Future Phase 3/4 app integration placeholders (do NOT uncomment until implemented):
#   NovampBrowser
#   NovampFiles
#   NovampCamera
#   NovampSettings
#   NovampMonitor
#   NovampNotes
# (Novamp Music is explicitly excluded from project scope.)
