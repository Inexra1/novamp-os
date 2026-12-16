#!/usr/bin/env python3
"""Verify Novamp OS kernel spec and real SDM660/tulip kernel config fragments.

Checks:
  1. Local kernel/xiaomi/tulip/kernel-spec.env matches BoardConfig.mk.
  2. Optional --config-dir containing sdm660-perf_defconfig, sdm660.config, and
     tulip.config (from kernel/xiaomi/sdm660) verifies required ARM64/tulip drivers.

Usage:
  python3 build/scripts/verify_kernel_config.py --kernel-dir /path/to/kernel/xiaomi/sdm660
  python3 build/scripts/verify_kernel_config.py --self-test
"""

from __future__ import annotations

import argparse
import pathlib
import sys

REPO_ROOT = pathlib.Path(__file__).resolve().parents[2]

REQUIRED_OPTIONS = {
    "CONFIG_ARM64": "y",
    "CONFIG_MODULES": "y",
    "CONFIG_LTO_CLANG": "y",
    "CONFIG_BUILD_ARM64_APPENDED_DTB_IMAGE": "y",
    "CONFIG_MACH_XIAOMI_TULIP": "y",
    "CONFIG_MSMB_CAMERA_LEGACY": "y",
    "CONFIG_MMC_SDHCI_MSM": "y",
    "CONFIG_ZRAM": "y",
    "CONFIG_ZSMALLOC": "y",
    "CONFIG_EXT4_FS": "y",
    "CONFIG_F2FS_FS": "y",
    "CONFIG_ANDROID_BINDER_IPC": "y",
    "CONFIG_SECURITY_SELINUX": "y",
    "CONFIG_ION_LEGACY": "y",
    "CONFIG_QCA_CLD_WLAN": "m",
    "CONFIG_TOUCHSCREEN_NVT_A": "y",
    "CONFIG_TOUCHSCREEN_FOCAL_FT8719_E7T": "y",
}

# Checked only on generated .config (resolved through Kconfig dependencies).
GENERATED_DOT_CONFIG_EXTRA = {
    "CONFIG_WLAN": "y",
    "CONFIG_CFG80211": "y",
}


def parse_kconfig_files(paths: list[pathlib.Path]) -> dict[str, str]:
    values: dict[str, str] = {}
    for p in paths:
        for raw in p.read_text(encoding="utf-8").splitlines():
            line = raw.strip()
            if not line or line.startswith("#"):
                continue
            if "=" in line:
                key, val = line.split("=", 1)
                values[key.strip()] = val.strip()
    return values


def check_repo_metadata() -> list[str]:
    errors: list[str] = []
    board = (REPO_ROOT / "device/xiaomi/tulip/BoardConfig.mk").read_text(encoding="utf-8")
    spec = (REPO_ROOT / "kernel/xiaomi/tulip/kernel-spec.env").read_text(encoding="utf-8")
    for token in (
        "TARGET_KERNEL_CLANG_COMPILE := true",
        "vendor/sdm660-perf_defconfig",
        "vendor/xiaomi/sdm660.config",
        "vendor/xiaomi/tulip.config",
        "BOARD_KERNEL_IMAGE_NAME := Image.gz-dtb",
    ):
        if token not in board:
            errors.append(f"BoardConfig.mk missing '{token}'")
    if "4.19.325" not in spec:
        errors.append("kernel-spec.env missing verified version 4.19.325")
    return errors


def check_kernel_dir(kernel_dir: pathlib.Path) -> list[str]:
    configs = [
        kernel_dir / "arch/arm64/configs/vendor/sdm660-perf_defconfig",
        kernel_dir / "arch/arm64/configs/vendor/xiaomi/sdm660.config",
        kernel_dir / "arch/arm64/configs/vendor/xiaomi/tulip.config",
    ]
    missing = [str(p) for p in configs if not p.exists()]
    if missing:
        return [f"Missing kernel config file: {m}" for m in missing]

    merged = parse_kconfig_files(configs)
    errors: list[str] = []
    for opt, expected in REQUIRED_OPTIONS.items():
        if opt in ("CONFIG_ARM64", "CONFIG_MODULES") and opt not in merged:
            # Implicitly enabled by ARCH=arm64 or default Kconfig; enforced on --dot-config.
            continue
        actual = merged.get(opt)
        if actual != expected:
            errors.append(f"Kernel option {opt}: expected '{expected}', got '{actual}'")
    return errors


def check_dot_config(dot_config: pathlib.Path) -> list[str]:
    if not dot_config.exists():
        return [f"Generated .config not found: {dot_config}"]
    parsed = parse_kconfig_files([dot_config])
    errors: list[str] = []
    for opt, expected in {**REQUIRED_OPTIONS, **GENERATED_DOT_CONFIG_EXTRA}.items():
        actual = parsed.get(opt)
        if actual != expected:
            errors.append(f"Generated .config {opt}: expected '{expected}', got '{actual}'")
    return errors


def self_test() -> int:
    errs = check_repo_metadata()
    assert not errs, f"Repo metadata check failed: {errs}"
    sample = "\n".join(f"{k}={v}" for k, v in REQUIRED_OPTIONS.items())
    import tempfile

    with tempfile.TemporaryDirectory() as td:
        tmp = pathlib.Path(td) / "test.config"
        tmp.write_text(sample, encoding="utf-8")
        parsed = parse_kconfig_files([tmp])
        assert parsed["CONFIG_QCA_CLD_WLAN"] == "m"
        assert parsed["CONFIG_LTO_CLANG"] == "y"
    print("verify_kernel_config.py self-test PASSED")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--kernel-dir", type=pathlib.Path)
    parser.add_argument("--dot-config", type=pathlib.Path)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()

    if args.self_test:
        return self_test()

    errors = check_repo_metadata()
    if args.kernel_dir:
        errors.extend(check_kernel_dir(args.kernel_dir))
    if args.dot_config:
        errors.extend(check_dot_config(args.dot_config))
    if errors:
        for err in errors:
            print(f"ERROR: {err}", file=sys.stderr)
        return 1
    print("Kernel metadata and config checks PASSED.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
