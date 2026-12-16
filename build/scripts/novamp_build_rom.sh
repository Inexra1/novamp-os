#!/usr/bin/env bash
# Copyright (C) 2026 Novamp OS Project
# SPDX-License-Identifier: Apache-2.0
#
# Reproducible Phase 5 AOSP 13 ROM bring-up script for Xiaomi Redmi Note 6 Pro (tulip).
# Must be run on a dedicated Linux x86_64 host (>=32 GiB RAM, >=400 GiB free SSD).
#
# Usage:
#   ./build/scripts/novamp_build_rom.sh --aosp-dir /data/aosp13 [--dry-run] [--skip-sync]
#                                       [--skip-blobs] [--prebuilt-kernel PATH]
#
# Strictly refuses to run a full AOSP sync/build on undersized hosts unless --dry-run is set.

set -euo pipefail

NOVAMP_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
AOSP_DIR=""
DRY_RUN=0
SKIP_SYNC=0
SKIP_BLOBS=0
PREBUILT_KERNEL=""
JOBS="$(nproc)"
MIN_RAM_GIB=30
MIN_DISK_GIB=380

while [ $# -gt 0 ]; do
  case "$1" in
    --aosp-dir) AOSP_DIR="$2"; shift 2 ;;
    --dry-run) DRY_RUN=1; shift ;;
    --skip-sync) SKIP_SYNC=1; shift ;;
    --skip-blobs) SKIP_BLOBS=1; shift ;;
    --prebuilt-kernel) PREBUILT_KERNEL="$2"; shift 2 ;;
    --jobs) JOBS="$2"; shift 2 ;;
    -h|--help)
      sed -n '2,14p' "$0"
      exit 0
      ;;
    *) echo "Unknown option: $1" >&2; exit 2 ;;
  esac
done

if [ -z "$AOSP_DIR" ]; then
  echo "Error: --aosp-dir is required" >&2
  exit 2
fi

run_cmd() {
  if [ "$DRY_RUN" -eq 1 ]; then
    echo "[dry-run] $*"
  else
    echo "[run] $*"
    "$@"
  fi
}

echo "=== Novamp OS AOSP 13 (android-13.0.0_r75) bring-up for tulip ==="
echo "NOVAMP_DIR=$NOVAMP_DIR"
echo "AOSP_DIR=$AOSP_DIR"
echo "JOBS=$JOBS DRY_RUN=$DRY_RUN"

# 1. Host safety checks
if [ "$DRY_RUN" -eq 0 ]; then
  if [ "$(uname -m)" != "x86_64" ]; then
    echo "Error: x86_64 host required (found $(uname -m))." >&2
    exit 1
  fi
  MEM_GIB="$(awk '/MemTotal/ {print int($2/1024/1024)}' /proc/meminfo)"
  mkdir -p "$AOSP_DIR"
  DISK_GIB="$(df -BG --output=avail "$AOSP_DIR" | tail -1 | tr -dc '0-9')"
  echo "Host RAM: ${MEM_GIB} GiB (min ${MIN_RAM_GIB}), Free disk: ${DISK_GIB} GiB (min ${MIN_DISK_GIB})"
  if [ "$MEM_GIB" -lt "$MIN_RAM_GIB" ] || [ "$DISK_GIB" -lt "$MIN_DISK_GIB" ]; then
    echo "Error: Build host undersized for AOSP 13. Refusing to start sync/build." >&2
    exit 1
  fi
fi

# 2. Sync android-13.0.0_r75 + pinned local manifest
if [ "$SKIP_SYNC" -eq 0 ]; then
  run_cmd mkdir -p "$AOSP_DIR/.repo/local_manifests"
  run_cmd cp "$NOVAMP_DIR/build/manifests/novamp-aosp13-tulip.xml" "$AOSP_DIR/.repo/local_manifests/"
  if [ "$DRY_RUN" -eq 1 ]; then
    echo "[dry-run] (cd $AOSP_DIR && repo init -u https://android.googlesource.com/platform/manifest -b refs/tags/android-13.0.0_r75 --depth=1)"
    echo "[dry-run] (cd $AOSP_DIR && repo sync -c -j$JOBS --no-clone-bundle --no-tags)"
  else
    (cd "$AOSP_DIR" && repo init -u https://android.googlesource.com/platform/manifest -b refs/tags/android-13.0.0_r75 --depth=1)
    (cd "$AOSP_DIR" && repo sync -c -j"$JOBS" --no-clone-bundle --no-tags)
  fi
fi

# 3. Verify tree & manifest conflict check
run_cmd python3 "$NOVAMP_DIR/build/scripts/audit_aosp_manifest_conflicts.py" \
  --aosp-manifest "$AOSP_DIR/.repo/manifests/default.xml" \
  --local-manifest "$NOVAMP_DIR/build/manifests/novamp-aosp13-tulip.xml"
run_cmd python3 "$NOVAMP_DIR/build/scripts/check_aosp_tree.py" --aosp-root "$AOSP_DIR"
run_cmd python3 "$NOVAMP_DIR/build/scripts/verify_kernel_config.py" --kernel-dir "$AOSP_DIR/kernel/xiaomi/sdm660"

# 4. Link Novamp OS tree & apply verified upstream patches 0001/0002/0003
run_cmd mkdir -p "$AOSP_DIR/vendor/novamp"
run_cmd ln -sfn "$NOVAMP_DIR/rust" "$AOSP_DIR/vendor/novamp/rust"
run_cmd ln -sfn "$NOVAMP_DIR/system" "$AOSP_DIR/vendor/novamp/system"
run_cmd ln -sfn "$NOVAMP_DIR/device/xiaomi/tulip" "$AOSP_DIR/device/xiaomi/tulip"

if [ "$DRY_RUN" -eq 1 ]; then
  echo "[dry-run] git -C $AOSP_DIR/device/xiaomi/sdm660-common apply 0001 + 0002"
  echo "[dry-run] git -C $AOSP_DIR/device/xiaomi/twolip apply 0003"
else
  git -C "$AOSP_DIR/device/xiaomi/sdm660-common" apply --check "$NOVAMP_DIR/device/xiaomi/tulip/patches/0001-sdm660-common-emmc-mmcblk0.patch"
  git -C "$AOSP_DIR/device/xiaomi/sdm660-common" apply "$NOVAMP_DIR/device/xiaomi/tulip/patches/0001-sdm660-common-emmc-mmcblk0.patch"
  git -C "$AOSP_DIR/device/xiaomi/sdm660-common" apply --check "$NOVAMP_DIR/device/xiaomi/tulip/patches/0002-sdm660-common-target-device-filter.patch"
  git -C "$AOSP_DIR/device/xiaomi/sdm660-common" apply "$NOVAMP_DIR/device/xiaomi/tulip/patches/0002-sdm660-common-target-device-filter.patch"
  git -C "$AOSP_DIR/device/xiaomi/twolip" apply --check "$NOVAMP_DIR/device/xiaomi/tulip/patches/0003-twolip-target-device-filter.patch"
  git -C "$AOSP_DIR/device/xiaomi/twolip" apply "$NOVAMP_DIR/device/xiaomi/tulip/patches/0003-twolip-target-device-filter.patch"
fi

# 5. Vendor blob verification (readelf audit for Keymaster & mlipay@1.1)
if [ "$SKIP_BLOBS" -eq 0 ]; then
  run_cmd "$NOVAMP_DIR/vendor/xiaomi/tulip/extract-blobs.sh" --verify-only --aosp-root "$AOSP_DIR"
  if [ "$DRY_RUN" -eq 0 ]; then
    echo "=== readelf NEEDED audit (Keymaster & mlipay) ==="
    for f in \
      "$AOSP_DIR/vendor/xiaomi/twolip/proprietary/vendor/lib64/hw/android.hardware.keymaster@3.0-impl-qti.so" \
      "$AOSP_DIR/vendor/xiaomi/sdm660-common/proprietary/vendor/lib64/libkeymasterutils.so" \
      "$AOSP_DIR/vendor/xiaomi/sdm660-common/proprietary/vendor/bin/mlipayd@1.1"; do
      if [ -f "$f" ]; then
        echo "--- $f ---"
        readelf -d "$f" | grep NEEDED || true
      fi
    done
  fi
fi

# 6. Build ARM64 kernel with AOSP 13 Clang (pure AOSP lacks vendor/lineage/build/tasks/kernel.mk)
# Approach A: prefer exact AOSP 13 clang-r450784d (14.0.6) so upstream msm_isp.c/msm_isp40.c
# stay unmodified. Only camera_v2-legacy/**/Makefile out-of-tree $(srctree)/ paths are fixed.
# Note: qcacld-3.0 Kbuild sets MODNAME := wlan -> produces wlan.ko (NOT qca_cld3_wlan.ko),
# loaded by sdm660-common/rootdir/etc/init.target.rc:100 (`insmod /vendor/lib/modules/wlan.ko`).
KERNEL_MOD_FILES=""
if [ -n "$PREBUILT_KERNEL" ]; then
  KERNEL_IMG="$PREBUILT_KERNEL"
else
  KERNEL_OUT="$AOSP_DIR/out/novamp-kernel"
  KERNEL_MOD_STAGE="$KERNEL_OUT/modules_staged"
  KERNEL_IMG="$KERNEL_OUT/arch/arm64/boot/Image.gz-dtb"
  if [ "$DRY_RUN" -eq 1 ]; then
    echo "[dry-run] apply kernel/xiaomi/tulip/patches/0001-camera-v2-legacy-vm-fault-t.patch + 0002-camera-v2-legacy-msm-isp40-indentation.patch"
    echo "[dry-run] fix camera_v2-legacy/**/Makefile -Idrivers/... -> -I\$(srctree)/drivers/.../camera_v2-legacy"
    echo "[dry-run] prefer prebuilts/clang/host/linux-x86/clang-r450784d (14.0.6)"
    echo "[dry-run] make -C $AOSP_DIR/kernel/xiaomi/sdm660 O=$KERNEL_OUT ARCH=arm64 CC=clang LLVM=1 vendor/sdm660-perf_defconfig vendor/xiaomi/sdm660.config vendor/xiaomi/tulip.config"
    echo "[dry-run] python3 $NOVAMP_DIR/build/scripts/verify_kernel_config.py --dot-config $KERNEL_OUT/.config"
    echo "[dry-run] make -C $AOSP_DIR/kernel/xiaomi/sdm660 O=$KERNEL_OUT ARCH=arm64 CC=clang LLVM=1 -j$JOBS Image.gz-dtb modules"
    echo "[dry-run] make -C $AOSP_DIR/kernel/xiaomi/sdm660 O=$KERNEL_OUT ARCH=arm64 CC=clang LLVM=1 INSTALL_MOD_PATH=$KERNEL_MOD_STAGE INSTALL_MOD_STRIP=1 modules_install"
    echo "[dry-run] stage wlan.ko (and any built .ko) for BOARD_VENDOR_KERNEL_MODULES -> /vendor/lib/modules/"
  else
    git -C "$AOSP_DIR/kernel/xiaomi/sdm660" apply --check "$NOVAMP_DIR/kernel/xiaomi/tulip/patches/0001-camera-v2-legacy-vm-fault-t.patch"
    git -C "$AOSP_DIR/kernel/xiaomi/sdm660" apply "$NOVAMP_DIR/kernel/xiaomi/tulip/patches/0001-camera-v2-legacy-vm-fault-t.patch"
    git -C "$AOSP_DIR/kernel/xiaomi/sdm660" apply --check "$NOVAMP_DIR/kernel/xiaomi/tulip/patches/0002-camera-v2-legacy-msm-isp40-indentation.patch"
    git -C "$AOSP_DIR/kernel/xiaomi/sdm660" apply "$NOVAMP_DIR/kernel/xiaomi/tulip/patches/0002-camera-v2-legacy-msm-isp40-indentation.patch"
    find "$AOSP_DIR/kernel/xiaomi/sdm660/drivers/media/platform/msm/camera_v2-legacy" \
      -name Makefile -exec sed -i -E \
      -e 's#-Idrivers/media/platform/msm/camera_v2(/|[[:space:]]|$)#-I$(srctree)/drivers/media/platform/msm/camera_v2-legacy\1#g' \
      -e 's#-Idrivers/#-I$(srctree)/drivers/#g' {} +
    if [ -d "$AOSP_DIR/prebuilts/clang/host/linux-x86/clang-r450784d/bin" ]; then
      CLANG_DIR="$AOSP_DIR/prebuilts/clang/host/linux-x86/clang-r450784d"
    else
      CLANG_DIR="$(find "$AOSP_DIR/prebuilts/clang/host/linux-x86" -maxdepth 1 -type d -name 'clang-r*' | sort | tail -n 1)"
    fi
    export PATH="$CLANG_DIR/bin:$PATH"
    echo "Kernel compiler: $(clang --version | head -n 1) ($CLANG_DIR)"
    make -C "$AOSP_DIR/kernel/xiaomi/sdm660" O="$KERNEL_OUT" ARCH=arm64 CC=clang LLVM=1 \
      vendor/sdm660-perf_defconfig vendor/xiaomi/sdm660.config vendor/xiaomi/tulip.config
    python3 "$NOVAMP_DIR/build/scripts/verify_kernel_config.py" --dot-config "$KERNEL_OUT/.config"
    make -C "$AOSP_DIR/kernel/xiaomi/sdm660" O="$KERNEL_OUT" ARCH=arm64 CC=clang LLVM=1 \
      -j"$JOBS" Image.gz-dtb modules
    rm -rf "$KERNEL_MOD_STAGE"
    mkdir -p "$KERNEL_MOD_STAGE"
    make -C "$AOSP_DIR/kernel/xiaomi/sdm660" O="$KERNEL_OUT" ARCH=arm64 CC=clang LLVM=1 \
      INSTALL_MOD_PATH="$KERNEL_MOD_STAGE" INSTALL_MOD_STRIP=1 modules_install
    # Pure AOSP lacks vendor/lineage/build/tasks/kernel.mk, so pass built .ko files explicitly.
    mapfile -t BUILT_KOS < <(find "$KERNEL_MOD_STAGE" -type f -name '*.ko' | sort)
    if [ "${#BUILT_KOS[@]}" -gt 0 ]; then
      KERNEL_MOD_FILES="${BUILT_KOS[*]}"
    fi
    echo "=== Kernel artifact checksums ==="
    for art in "$KERNEL_IMG" "$KERNEL_OUT/arch/arm64/boot/dts/vendor/qcom/sdm636-mtp-tulip.dtb" "${BUILT_KOS[@]}"; do
      if [ -f "$art" ]; then
        ls -lh "$art"
        sha256sum "$art"
      fi
    done
  fi
fi

# 7. Soong, AIDL, SELinux, VINTF & first ROM image build
if [ "$DRY_RUN" -eq 1 ]; then
  echo "[dry-run] source build/envsetup.sh && lunch novamp_tulip-userdebug"
  echo "[dry-run] m -j$JOBS libnovamp_core libnovamp_core_test novamp-diag novamp-diagd org.novamp.diagnostics-rust check-vintf-all"
  echo "[dry-run] m -j$JOBS TARGET_PREBUILT_KERNEL=$KERNEL_IMG bootimage systemimage vendorimage (plus BOARD_VENDOR_KERNEL_MODULES for wlan.ko)"
  echo "[dry-run] sha256sum out/target/product/tulip/{boot,system,vendor}.img"
  exit 0
fi

cd "$AOSP_DIR"
# shellcheck disable=SC1091
source build/envsetup.sh
lunch novamp_tulip-userdebug
m -j"$JOBS" libnovamp_core libnovamp_core_test novamp-diag novamp-diagd org.novamp.diagnostics-rust check-vintf-all
if [ -n "$KERNEL_MOD_FILES" ]; then
  m -j"$JOBS" TARGET_PREBUILT_KERNEL="$KERNEL_IMG" "BOARD_VENDOR_KERNEL_MODULES=$KERNEL_MOD_FILES" bootimage systemimage vendorimage
else
  m -j"$JOBS" TARGET_PREBUILT_KERNEL="$KERNEL_IMG" bootimage systemimage vendorimage
fi

echo "=== ROM image checksums ==="
OUT_PROD="$AOSP_DIR/out/target/product/tulip"
for img in boot.img system.img vendor.img recovery.img; do
  if [ -f "$OUT_PROD/$img" ]; then
    ls -lh "$OUT_PROD/$img"
    sha256sum "$OUT_PROD/$img"
  fi
done
