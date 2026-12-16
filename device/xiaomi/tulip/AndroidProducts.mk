#
# Copyright (C) 2026 Novamp OS Project
# SPDX-License-Identifier: Apache-2.0
#
# DRAFT — Phase 2 pure AOSP Android 13 product registration.
# NOT YET BUILT WITH SOONG/KATI (requires AOSP android-13.0.0_r75 sync and
# local extraction of authorized proprietary vendor blobs).
#

PRODUCT_MAKEFILES := \
    $(LOCAL_DIR)/novamp_tulip.mk

COMMON_LUNCH_CHOICES := \
    novamp_tulip-userdebug \
    novamp_tulip-user \
    novamp_tulip-eng
