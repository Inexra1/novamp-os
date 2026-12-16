#!/usr/bin/env python3
"""Pre-build checker for a synced pure AOSP Android 13 workspace targeting tulip.

Run on the x86_64 Linux build host BEFORE running `m`:
    python3 build/scripts/check_aosp_tree.py --aosp-root ~/novamp-aosp13

Run built-in unit self-tests (safe anywhere, including CI without AOSP):
    python3 build/scripts/check_aosp_tree.py --self-test
"""

from __future__ import annotations

import argparse
import pathlib
import re
import sys
import tempfile


def inspect_aosp_root(root: pathlib.Path) -> tuple[list[str], list[str]]:
    """Return (errors, warnings) discovered in a candidate AOSP 13 tree."""
    errors: list[str] = []
    warnings: list[str] = []

    if not root.is_dir():
        return [f"AOSP root does not exist or is not a directory: {root}"], warnings

    # 1. Android 13 version guard
    ver_file = root / "build" / "make" / "core" / "version_defaults.mk"
    if not ver_file.exists():
        errors.append(f"Missing AOSP version file: {ver_file}")
    else:
        ver_text = ver_file.read_text(encoding="utf-8", errors="replace")
        m = re.search(r"^\s*PLATFORM_VERSION\.[^:=]+:=\s*(\S+)", ver_text, re.MULTILINE)
        if not m:
            warnings.append("Could not parse PLATFORM_VERSION in version_defaults.mk")
        elif not m.group(1).startswith("13"):
            errors.append(f"Expected pure AOSP Android 13, found PLATFORM_VERSION={m.group(1)}")

    # 2. Novamp OS links & Soong namespaces
    required_links = [
        root / "vendor" / "novamp" / "rust" / "Android.bp",
        root / "vendor" / "novamp" / "system" / "aidl" / "Android.bp",
        root / "device" / "xiaomi" / "tulip" / "novamp_tulip.mk",
        root / "device" / "xiaomi" / "tulip" / "BoardConfig.mk",
    ]
    for path in required_links:
        if not path.exists():
            errors.append(f"Missing Novamp integration path: {path}")

    # 3. TARGET_DEVICE=tulip patch check (0002)
    common_mk = root / "device" / "xiaomi" / "sdm660-common" / "Android.mk"
    if common_mk.exists():
        if not re.search(r"\btulip\b", common_mk.read_text(encoding="utf-8", errors="replace")):
            errors.append(
                "device/xiaomi/sdm660-common/Android.mk skips TARGET_DEVICE=tulip "
                "(apply 0002-tulip-target-device-filter.patch)"
            )
    else:
        errors.append(f"Missing upstream common Android.mk: {common_mk}")

    twolip_mk = root / "device" / "xiaomi" / "twolip" / "Android.mk"
    if twolip_mk.exists():
        if not re.search(r"\btulip\b", twolip_mk.read_text(encoding="utf-8", errors="replace")):
            errors.append(
                "device/xiaomi/twolip/Android.mk skips TARGET_DEVICE=tulip "
                "(apply 0002-tulip-target-device-filter.patch)"
            )
    else:
        errors.append(f"Missing upstream twolip Android.mk: {twolip_mk}")

    # 4. eMMC mmcblk0 patch check (0001)
    power_rc = root / "device" / "xiaomi" / "sdm660-common" / "rootdir" / "etc" / "init.qcom.power.rc"
    if power_rc.exists():
        if "/sys/block/sda/" in power_rc.read_text(encoding="utf-8", errors="replace"):
            errors.append(
                "init.qcom.power.rc still targets UFS /sys/block/sda/ "
                "(apply 0001-sdm660-common-emmc-mmcblk0.patch)"
            )
    else:
        warnings.append(f"Could not inspect {power_rc}")

    # 5. LineageOS leftovers in sdm660-common/manifest.xml
    common_manifest = root / "device" / "xiaomi" / "sdm660-common" / "manifest.xml"
    if common_manifest.exists():
        mtxt = common_manifest.read_text(encoding="utf-8", errors="replace")
        for token, reason in (
            ("vendor.lineage.livedisplay", "LineageOS-only HAL"),
            ("com.dsi.ant", "ANT+ disabled in Novamp OS default"),
            ("vendor.qti.hardware.fm", "FM disabled in Novamp OS default"),
        ):
            if token in mtxt:
                warnings.append(
                    f"sdm660-common/manifest.xml declares {token} ({reason}); "
                    "strip before check-vintf-all if service is omitted"
                )
    else:
        warnings.append(f"Missing {common_manifest}")

    # 6. Proprietary vendor extraction check (local only; never committed)
    for rel in (
        "vendor/xiaomi/sdm660-common/BoardConfigVendor.mk",
        "vendor/xiaomi/twolip/BoardConfigVendor.mk",
    ):
        if not (root / rel).exists():
            errors.append(f"Missing extracted vendor makefile: {root / rel}")

    # 7. Keymaster & hardware/google/pixel reminders
    twolip_manifest = root / "device" / "xiaomi" / "twolip" / "configs" / "manifest.xml"
    if twolip_manifest.exists() and "android.hardware.keymaster" in twolip_manifest.read_text(
        encoding="utf-8", errors="replace"
    ):
        warnings.append(
            "Verify twolip keymaster@3.0 service vs sdm660.mk keymaster@4.0.vendor lib "
            "using readelf -d and `m check-vintf-all`"
        )

    if not (root / "hardware" / "google" / "pixel" / "Android.bp").exists():
        warnings.append(
            "hardware/google/pixel/Android.bp missing — power-libperfmgr requires "
            "libperfmgr and pixel-power-ext-V1-ndk"
        )

    return errors, warnings


def run_self_test() -> int:
    with tempfile.TemporaryDirectory() as tmp:
        bad = pathlib.Path(tmp) / "bad"
        (bad / "build/make/core").mkdir(parents=True)
        (bad / "build/make/core/version_defaults.mk").write_text(
            "PLATFORM_VERSION.SP1A := 14\n", encoding="utf-8"
        )
        (bad / "device/xiaomi/sdm660-common/rootdir/etc").mkdir(parents=True)
        (bad / "device/xiaomi/sdm660-common/Android.mk").write_text(
            "ifneq ($(filter twolip,$(TARGET_DEVICE)),)\n", encoding="utf-8"
        )
        (bad / "device/xiaomi/twolip").mkdir(parents=True)
        (bad / "device/xiaomi/twolip/Android.mk").write_text(
            "ifeq ($(TARGET_DEVICE),twolip)\n", encoding="utf-8"
        )
        (bad / "device/xiaomi/sdm660-common/rootdir/etc/init.qcom.power.rc").write_text(
            "write /sys/block/sda/queue/iostats 0\n", encoding="utf-8"
        )
        bad_errs, _ = inspect_aosp_root(bad)
        joined = "\n".join(bad_errs)
        for expected in ("Android 13", "sdm660-common/Android.mk", "twolip/Android.mk", "sda"):
            if expected not in joined:
                print(f"self-test failed: expected '{expected}' in:\n{joined}", file=sys.stderr)
                return 1

        good = pathlib.Path(tmp) / "good"
        for rel, content in {
            "build/make/core/version_defaults.mk": "PLATFORM_VERSION.TQ3A := 13\n",
            "vendor/novamp/rust/Android.bp": "soong_namespace {}\n",
            "vendor/novamp/system/aidl/Android.bp": "soong_namespace {}\n",
            "device/xiaomi/tulip/novamp_tulip.mk": "PRODUCT_NAME := novamp_tulip\n",
            "device/xiaomi/tulip/BoardConfig.mk": "TARGET_SCREEN_HEIGHT := 2280\n",
            "device/xiaomi/sdm660-common/Android.mk": "filter tulip twolip\n",
            "device/xiaomi/twolip/Android.mk": "filter tulip twolip\n",
            "device/xiaomi/sdm660-common/rootdir/etc/init.qcom.power.rc": (
                "write /sys/block/mmcblk0/queue/iostats 0\n"
            ),
            "vendor/xiaomi/sdm660-common/BoardConfigVendor.mk": "# stub\n",
            "vendor/xiaomi/twolip/BoardConfigVendor.mk": "# stub\n",
            "hardware/google/pixel/Android.bp": "soong_namespace {}\n",
        }.items():
            p = good / rel
            p.parent.mkdir(parents=True, exist_ok=True)
            p.write_text(content, encoding="utf-8")

        good_errs, _ = inspect_aosp_root(good)
        if good_errs:
            print(f"self-test failed: unexpected errors on good fixture: {good_errs}", file=sys.stderr)
            return 1

    print("check_aosp_tree.py --self-test passed (bad and good synthetic trees).")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--aosp-root", type=pathlib.Path, help="Path to synced AOSP 13 tree")
    parser.add_argument("--self-test", action="store_true", help="Run built-in self-tests")
    args = parser.parse_args()

    if args.self_test:
        return run_self_test()
    if not args.aosp_root:
        parser.error("pass --aosp-root <path> or --self-test")

    errors, warnings = inspect_aosp_root(args.aosp_root)
    for w in warnings:
        print(f"WARNING: {w}")
    if errors:
        print("AOSP tree pre-build check FAILED:", file=sys.stderr)
        for e in errors:
            print(f"  - {e}", file=sys.stderr)
        return 1
    print("AOSP tree pre-build check passed (does NOT replace Soong/Kati/VINTF compilation).")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
