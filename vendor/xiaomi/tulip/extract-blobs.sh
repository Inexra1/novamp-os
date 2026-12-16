#!/usr/bin/env bash
#
# Novamp OS — Safe local vendor blob extraction wrapper (Phase 2)
#
# This script does NOT download, host, or redistribute proprietary binaries.
# It validates an existing AOSP 13 workspace and invokes upstream extract-files.sh
# using a user-supplied authorized firmware dump path OR connected adb device.
#

set -euo pipefail

AOSP_ROOT=""
SRC="adb"
DRY_RUN=0

usage() {
  cat <<'EOF'
Usage: extract-blobs.sh --aosp-root <path> [--src <dump_dir|adb>] [--dry-run]

Options:
  --aosp-root <path>  Path to synced pure AOSP Android 13 workspace
  --src <path|adb>    Authorized stock dump directory (containing vendor/system) or "adb" (default: adb)
  --dry-run           Validate workspace layout and prerequisites without running extraction
  -h, --help          Show this help message

Legal notice (ADR-0006):
  Proprietary vendor blobs extracted by this script remain under vendor/xiaomi/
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
    --dry-run)
      DRY_RUN=1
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

if [[ "${SRC}" != "adb" && ! -d "${SRC}" ]]; then
  echo "error: --src directory does not exist: ${SRC}" >&2
  missing=1
fi

if [[ "${missing}" -ne 0 ]]; then
  echo "abort: resolve missing paths after syncing build/manifests/novamp-aosp13-tulip.xml" >&2
  exit 1
fi

if [[ "${SRC}" == "adb" ]] && ! command -v adb >/dev/null 2>&1; then
  echo "error: adb not found in PATH (required when --src adb)" >&2
  exit 1
fi

echo "Validated AOSP root: ${AOSP_ROOT}"
echo "Blob source:         ${SRC}"
echo "Note: output goes to ${AOSP_ROOT}/vendor/xiaomi/{sdm660-common,twolip} (NEVER commit to novamp-os)."

if [[ "${DRY_RUN}" -eq 1 ]]; then
  echo "Dry-run complete: prerequisites verified; extraction not executed."
  exit 0
fi

if [[ "${SRC}" == "adb" ]]; then
  (cd "${AOSP_ROOT}/device/xiaomi/twolip" && ./extract-files.sh)
else
  (cd "${AOSP_ROOT}/device/xiaomi/twolip" && ./extract-files.sh "${SRC}")
fi

echo "Extraction finished. Verify vendor/xiaomi/twolip/BoardConfigVendor.mk and blob_fixup logs."
