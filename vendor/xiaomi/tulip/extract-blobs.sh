#!/usr/bin/env bash
#
# Novamp OS — Safe local vendor blob extraction & verification wrapper (Phase 3)
#
# This script does NOT download, host, modify Git state, or redistribute proprietary binaries.
# It validates an existing AOSP 13 workspace and either:
#   - invokes upstream extract-files.sh against a user-supplied authorized dump or adb, OR
#   - verifies an already-extracted local vendor/xiaomi/ tree (--verify-only).
#

set -euo pipefail

AOSP_ROOT=""
SRC="adb"
DRY_RUN=0
VERIFY_ONLY=0
ONLY_COMMON=0
ONLY_TARGET=0

usage() {
  cat <<'EOF'
Usage: extract-blobs.sh --aosp-root <path> [OPTIONS]

Options:
  --aosp-root <path>  Path to synced pure AOSP Android 13 workspace (required)
  --src <path|adb>    Authorized stock dump directory (vendor/ + system/) or "adb" (default: adb)
  --only-common       Forward --only-common to extract-files.sh
  --only-target       Forward --only-target to extract-files.sh
  --dry-run           Validate workspace layout and prerequisites without running extraction
  --verify-only       Verify extracted vendor/xiaomi/ files and blob_fixup ELF entries
  -h, --help          Show this help message

Legal notice (ADR-0006):
  Proprietary vendor blobs extracted by this script remain under <aosp-root>/vendor/xiaomi/
  and MUST NOT be committed to Inexra1/novamp-os.
EOF
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --aosp-root)
      [[ $# -ge 2 ]] || { echo "error: --aosp-root requires a value" >&2; exit 2; }
      AOSP_ROOT="$2"
      shift 2
      ;;
    --src)
      [[ $# -ge 2 ]] || { echo "error: --src requires a value" >&2; exit 2; }
      SRC="$2"
      shift 2
      ;;
    --only-common)
      ONLY_COMMON=1
      shift
      ;;
    --only-target)
      ONLY_TARGET=1
      shift
      ;;
    --dry-run)
      DRY_RUN=1
      shift
      ;;
    --verify-only)
      VERIFY_ONLY=1
      shift
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      echo "error: unknown option: $1" >&2
      usage >&2
      exit 2
      ;;
  esac
done

if [[ -z "${AOSP_ROOT}" ]]; then
  echo "error: --aosp-root is required" >&2
  usage >&2
  exit 2
fi

if [[ "${ONLY_COMMON}" -eq 1 && "${ONLY_TARGET}" -eq 1 ]]; then
  echo "error: --only-common and --only-target are mutually exclusive" >&2
  exit 2
fi

verify_extracted_vendor() {
  local failed=0
  local expected_mk=(
    "${AOSP_ROOT}/vendor/xiaomi/sdm660-common/BoardConfigVendor.mk"
    "${AOSP_ROOT}/vendor/xiaomi/sdm660-common/sdm660-common-vendor.mk"
    "${AOSP_ROOT}/vendor/xiaomi/twolip/BoardConfigVendor.mk"
    "${AOSP_ROOT}/vendor/xiaomi/twolip/twolip-vendor.mk"
  )
  local expected_blobs=(
    "${AOSP_ROOT}/vendor/xiaomi/twolip/proprietary/vendor/lib/hw/camera.sdm660.so"
    "${AOSP_ROOT}/vendor/xiaomi/twolip/proprietary/vendor/bin/hw/android.hardware.keymaster@3.0-service-qti"
    "${AOSP_ROOT}/vendor/xiaomi/sdm660-common/proprietary/vendor/bin/mlipayd@1.1"
    "${AOSP_ROOT}/vendor/xiaomi/sdm660-common/proprietary/vendor/lib64/libmlipay.so"
    "${AOSP_ROOT}/vendor/xiaomi/sdm660-common/proprietary/vendor/lib64/libmlipay@1.1.so"
  )

  for f in "${expected_mk[@]}" "${expected_blobs[@]}"; do
    if [[ ! -f "${f}" ]]; then
      echo "missing: ${f}" >&2
      failed=1
    fi
  done

  if command -v readelf >/dev/null 2>&1; then
    local cam_so="${AOSP_ROOT}/vendor/xiaomi/twolip/proprietary/vendor/lib/hw/camera.sdm660.so"
    if [[ -f "${cam_so}" ]]; then
      if readelf -d "${cam_so}" | grep -q "libcamera_sdm660_shim.so"; then
        echo "ok: camera.sdm660.so links libcamera_sdm660_shim.so"
      else
        echo "error: camera.sdm660.so missing DT_NEEDED libcamera_sdm660_shim.so" >&2
        failed=1
      fi
    fi

    for mlipay in \
      "${AOSP_ROOT}/vendor/xiaomi/sdm660-common/proprietary/vendor/bin/mlipayd@1.1" \
      "${AOSP_ROOT}/vendor/xiaomi/sdm660-common/proprietary/vendor/lib64/libmlipay.so" \
      "${AOSP_ROOT}/vendor/xiaomi/sdm660-common/proprietary/vendor/lib64/libmlipay@1.1.so"; do
      if [[ -f "${mlipay}" ]]; then
        if readelf -d "${mlipay}" | grep -q "vendor.xiaomi.hardware.mtdservice@1.0.so"; then
          echo "error: ${mlipay} still references mtdservice@1.0.so" >&2
          failed=1
        else
          echo "ok: ${mlipay} stripped mtdservice@1.0.so"
        fi
      fi
    done

    for mlipay_lib in \
      "${AOSP_ROOT}/vendor/xiaomi/sdm660-common/proprietary/vendor/lib64/libmlipay.so" \
      "${AOSP_ROOT}/vendor/xiaomi/sdm660-common/proprietary/vendor/lib64/libmlipay@1.1.so"; do
      if [[ -f "${mlipay_lib}" ]]; then
        if grep -a -q "/system/etc/firmware" "${mlipay_lib}"; then
          echo "error: ${mlipay_lib} still contains /system/etc/firmware" >&2
          failed=1
        else
          echo "ok: ${mlipay_lib} firmware path rewritten"
        fi
      fi
    done
  else
    echo "warn: readelf not installed; skipped DT_NEEDED blob_fixup verification" >&2
  fi

  if [[ "${failed}" -ne 0 ]]; then
    echo "verify-only FAILED" >&2
    exit 1
  fi
  echo "verify-only PASSED (static file & blob_fixup checks only; not a runtime test)."
}

if [[ "${VERIFY_ONLY}" -eq 1 ]]; then
  verify_extracted_vendor
  exit 0
fi

REQUIRED_PATHS=(
  "${AOSP_ROOT}/tools/extract-utils/extract_utils.sh"
  "${AOSP_ROOT}/prebuilts/extract-tools"
  "${AOSP_ROOT}/device/xiaomi/sdm660-common/extract-files.sh"
  "${AOSP_ROOT}/device/xiaomi/twolip/extract-files.sh"
)

missing=0
for req in "${REQUIRED_PATHS[@]}"; do
  if [[ ! -e "${req}" ]]; then
    echo "error: missing required path: ${req}" >&2
    missing=1
  fi
done

if [[ "${SRC}" != "adb" ]]; then
  if [[ ! -d "${SRC}" ]]; then
    echo "error: --src directory does not exist: ${SRC}" >&2
    missing=1
  elif [[ ! -d "${SRC}/vendor" ]]; then
    echo "warn: --src directory lacks vendor/ subdirectory: ${SRC}/vendor" >&2
  fi
fi

if [[ "${missing}" -ne 0 ]]; then
  echo "abort: resolve missing paths after syncing build/manifests/novamp-aosp13-tulip.xml" >&2
  exit 1
fi

if [[ "${SRC}" == "adb" ]] && ! command -v adb >/dev/null 2>&1; then
  echo "error: adb not found in PATH (required when --src adb)" >&2
  exit 1
fi

EXTRA_ARGS=()
if [[ "${ONLY_COMMON}" -eq 1 ]]; then
  EXTRA_ARGS+=("--only-common")
elif [[ "${ONLY_TARGET}" -eq 1 ]]; then
  EXTRA_ARGS+=("--only-target")
fi

echo "Validated AOSP root: ${AOSP_ROOT}"
echo "Blob source:         ${SRC}"
echo "Note: output goes to ${AOSP_ROOT}/vendor/xiaomi/{sdm660-common,twolip} (NEVER commit to novamp-os)."
echo "Note: twolip/extract-files.sh also invokes proprietary-files-fm.txt & proprietary-files-ir.txt."

if [[ "${DRY_RUN}" -eq 1 ]]; then
  echo "Dry-run complete: prerequisites verified; extraction not executed."
  exit 0
fi

if [[ "${SRC}" == "adb" ]]; then
  (cd "${AOSP_ROOT}/device/xiaomi/twolip" && ./extract-files.sh "${EXTRA_ARGS[@]}")
else
  (cd "${AOSP_ROOT}/device/xiaomi/twolip" && ./extract-files.sh "${EXTRA_ARGS[@]}" "${SRC}")
fi

echo "Extraction finished. Run --verify-only to check generated makefiles and blob_fixup ELF tags."
