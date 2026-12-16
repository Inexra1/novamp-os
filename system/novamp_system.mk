#
# Copyright (C) 2026 Novamp OS Project
# SPDX-License-Identifier: Apache-2.0
#
# DRAFT — Phase 2 pure AOSP Android 13 system layer snippet.
# Keeps the system lightweight by omission rather than aggressive RAM cleaning
# or kernel VM modifications (ADR-0007).
#

# Isolate Novamp AIDL / system modules behind an explicit Soong namespace
PRODUCT_SOONG_NAMESPACES += \
    vendor/novamp/system/aidl

# Conservative pure-AOSP defaults (no LineageOS packages, no telemetry bloat).
# Future Phase 3/4 RRO overlays and signature permissions will be registered here.
PRODUCT_SYSTEM_EXT_PROPERTIES += \
    ro.novamp.base=aosp13 \
    ro.novamp.target=tulip
