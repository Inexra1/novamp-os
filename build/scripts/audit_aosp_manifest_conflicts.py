#!/usr/bin/env python3
"""Compare Novamp OS local manifest against a real AOSP android-13.0.0_r75 default.xml.

Detects:
  - Direct project path collisions (causes `repo sync` failures)
  - Linkfile destination collisions
  - Nested project path overlaps (parent/child repo conflict)
  - Presence/absence of key integration paths (external/json-c, hardware/google/*, etc.)

Usage:
  python3 build/scripts/audit_aosp_manifest_conflicts.py --aosp-manifest path/to/default.xml
  python3 build/scripts/audit_aosp_manifest_conflicts.py --self-test
"""

from __future__ import annotations

import argparse
import pathlib
import sys
import xml.etree.ElementTree as ET

REPO_ROOT = pathlib.Path(__file__).resolve().parents[2]
DEFAULT_LOCAL_MANIFEST = REPO_ROOT / "build/manifests/novamp-aosp13-tulip.xml"


def audit_manifests(aosp_xml: str, local_xml: str) -> tuple[list[str], dict[str, str]]:
    aosp_root = ET.fromstring(aosp_xml)
    local_root = ET.fromstring(local_xml)

    aosp_paths: dict[str, str] = {}
    aosp_links: dict[str, str] = {}
    for proj in aosp_root.findall("project"):
        name = proj.attrib["name"]
        path = proj.attrib.get("path", name)
        aosp_paths[path] = name
        for lf in proj.findall("linkfile"):
            aosp_links[lf.attrib["dest"]] = name

    issues: list[str] = []
    for proj in local_root.findall("project"):
        name = proj.attrib["name"]
        path = proj.attrib.get("path", name)
        if path in aosp_paths:
            issues.append(f"COLLISION: path={path} AOSP={aosp_paths[path]} LOCAL={name}")
        if path in aosp_links:
            issues.append(f"LINKFILE_COLLISION: path={path} AOSP_SRC={aosp_links[path]} LOCAL={name}")
        for lf in proj.findall("linkfile"):
            dest = lf.attrib["dest"]
            if dest in aosp_paths:
                issues.append(f"LOCAL_LINKFILE_COLLISION: dest={dest} AOSP={aosp_paths[dest]}")
            if dest in aosp_links:
                issues.append(f"LINKFILE_DEST_COLLISION: dest={dest} AOSP={aosp_links[dest]}")
        for ap in aosp_paths:
            if ap.startswith(path + "/") or path.startswith(ap + "/"):
                issues.append(f"NESTED_OVERLAP: local={path} aosp={ap} ({aosp_paths[ap]})")

    key_status: dict[str, str] = {}
    for key in (
        "external/json-c",
        "hardware/google/pixel",
        "hardware/google/pixel-sepolicy",
        "hardware/google/interfaces",
        "device/qcom/sepolicy-legacy-um",
        "prebuilts/clang/host/linux-x86",
        "prebuilts/rust",
        "prebuilts/gcc/linux-x86/aarch64/aarch64-linux-android-4.9",
    ):
        if key in aosp_paths:
            key_status[key] = f"present ({aosp_paths[key]})"
        else:
            key_status[key] = "absent"

    return issues, key_status


def self_test() -> int:
    aosp_sample = """<manifest>
      <project name="platform/hardware/google/pixel" path="hardware/google/pixel" />
      <project name="platform/external/foo" path="external/foo" />
    </manifest>"""
    clean_local = """<manifest>
      <project name="LineageOS/android_external_json-c" path="external/json-c" />
    </manifest>"""
    bad_local = """<manifest>
      <project name="LineageOS/android_hardware_google_pixel" path="hardware/google/pixel" />
    </manifest>"""

    issues_ok, status = audit_manifests(aosp_sample, clean_local)
    assert not issues_ok, f"Unexpected issues: {issues_ok}"
    assert status["external/json-c"] == "absent"
    assert status["hardware/google/pixel"].startswith("present")

    issues_bad, _ = audit_manifests(aosp_sample, bad_local)
    assert len(issues_bad) == 1 and "COLLISION:" in issues_bad[0], issues_bad
    print("audit_aosp_manifest_conflicts.py self-test PASSED")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--aosp-manifest", type=pathlib.Path)
    parser.add_argument("--local-manifest", type=pathlib.Path, default=DEFAULT_LOCAL_MANIFEST)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()

    if args.self_test:
        return self_test()
    if not args.aosp_manifest or not args.aosp_manifest.exists():
        print("Error: --aosp-manifest must point to an existing default.xml", file=sys.stderr)
        return 2

    issues, key_status = audit_manifests(
        args.aosp_manifest.read_text(encoding="utf-8"),
        args.local_manifest.read_text(encoding="utf-8"),
    )
    print("Key AOSP base paths:")
    for k, v in key_status.items():
        print(f"  {k}: {v}")
    if issues:
        print("\nManifest conflicts detected:", file=sys.stderr)
        for item in issues:
            print(f"  - {item}", file=sys.stderr)
        return 1
    print("\nNo project path, linkfile, or nested collisions detected.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
