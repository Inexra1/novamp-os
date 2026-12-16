#!/usr/bin/env python3
"""Lightweight Phase 3 repository structure, manifest, blueprint, and policy checks.

IMPORTANT:
This script validates documentation links, directory layout, Android 13 XML manifest
consistency (full SHA pinning, duplicate paths, remotes, version policy), Android.bp
structural balance and module names, AIDL syntax basics, makefile LineageOS guards,
6-app scope constraints (explicitly excluding novamp-music), Phase 3 tulip display/
namespace/camera/provenance consistency, Rust metadata & unsafe guard, shell syntax,
check_aosp_tree.py self-tests, and proprietary binary blob guards.

It does NOT compile AOSP, evaluate Soong blueprints, or prove that Android boots.
"""

from __future__ import annotations

import pathlib
import re
import subprocess
import sys
import xml.etree.ElementTree as ET

REPO_ROOT = pathlib.Path(__file__).resolve().parents[2]

REQUIRED_PATHS = [
    "README.md",
    "LICENSE",
    ".gitignore",
    ".editorconfig",
    ".github/workflows/ci.yml",
    "docs/repository-audit.md",
    "docs/android-13-compatibility.md",
    "docs/device-compatibility-tulip.md",
    "docs/sdm636-compatibility-deep-dive.md",
    "docs/camera-hardware-research.md",
    "docs/rust-binder-aidl-design.md",
    "docs/android-13-build-readiness.md",
    "docs/architecture.md",
    "docs/decisions/README.md",
    "docs/decisions/0007-4gb-ram-and-no-aggressive-ram-killer.md",
    "docs/decisions/0008-camera-target-modes-and-validation-gate.md",
    "docs/phase-2-roadmap.md",
    "device/xiaomi/tulip/README.md",
    "device/xiaomi/tulip/AndroidProducts.mk",
    "device/xiaomi/tulip/novamp_tulip.mk",
    "device/xiaomi/tulip/device.mk",
    "device/xiaomi/tulip/BoardConfig.mk",
    "device/xiaomi/tulip/patches/README.md",
    "device/xiaomi/tulip/patches/0001-sdm660-common-emmc-mmcblk0.patch",
    "device/xiaomi/tulip/patches/0002-sdm660-common-target-device-filter.patch",
    "device/xiaomi/tulip/patches/0003-twolip-target-device-filter.patch",
    "kernel/xiaomi/tulip/README.md",
    "kernel/xiaomi/tulip/kernel-spec.env",
    "vendor/xiaomi/tulip/README.md",
    "vendor/xiaomi/tulip/provenance.md",
    "vendor/xiaomi/tulip/extract-blobs.sh",
    "system/README.md",
    "system/novamp_system.mk",
    "system/aidl/README.md",
    "system/aidl/Android.bp",
    "system/aidl/org/novamp/diagnostics/INovampDiagnostics.aidl",
    "apps/README.md",
    "build/README.md",
    "build/env/novamp-build-guide.md",
    "build/manifests/novamp-aosp13-tulip.xml",
    "build/scripts/check_aosp_tree.py",
    "rust/README.md",
    "rust/Android.bp",
    "rust/Cargo.toml",
    "rust/novamp-core/Cargo.toml",
    "rust/novamp-core/Android.bp",
    "rust/novamp-core/src/camera.rs",
    "rust/novamp-core/src/system_info.rs",
    "rust/novamp-diag/Cargo.toml",
    "rust/novamp-diag/Android.bp",
    "rust/novamp-diagd/Android.bp",
    "rust/novamp-diagd/src/main.rs",
    "device/xiaomi/tulip/sdm660_pure_aosp.mk",
    "device/xiaomi/tulip/vintf/manifest_pure_aosp.xml",
    "system/init/Android.bp",
    "system/init/novamp_diagd.rc",
    "system/sepolicy/private/file_contexts",
    "system/sepolicy/private/service.te",
    "system/sepolicy/private/service_contexts",
    "system/sepolicy/private/novamp_diagd.te",
    "apps/novamp-media/Android.bp",
    "apps/novamp-media/DEPENDENCIES.md",
    "apps/novamp-media/app/build.gradle.kts",
    "apps/novamp-media/app/src/main/AndroidManifest.xml",
    "build/scripts/audit_aosp_manifest_conflicts.py",
    "build/scripts/verify_kernel_config.py",
    "build/scripts/novamp_build_rom.sh",
    "docs/gms-and-google-apps.md",
    "docs/media-hardware-validation.md",
    "docs/phase5-device-test-checklist.md",
]

EXPECTED_APPS = [
    "novamp-browser",
    "novamp-camera",
    "novamp-settings",
    "novamp-monitor",
    "novamp-notes",
    "novamp-media",
]

FORBIDDEN_APP_DIRS = ("novamp-music", "novamp-files")

FORBIDDEN_BLOB_DIRS = ("device", "kernel", "vendor", "apps", "system")
FORBIDDEN_BLOB_SUFFIXES = {
    ".so",
    ".bin",
    ".mbn",
    ".elf",
    ".img",
    ".zip",
    ".tgz",
    ".tar",
    ".gz",
    ".xz",
    ".apk",
    ".jar",
    ".apex",
    ".acdb",
    ".fw",
}

FORBIDDEN_ENABLED_MANIFEST_PREFIXES = ("TheMuppets/",)
FORBIDDEN_A14_TOKENS = ("android-14", "android-15", "android-16", "lineage-21", "lineage-22")
FULL_SHA_RE = re.compile(r"^[0-9a-f]{40}$")

ALLOWED_BP_MODULES = {
    "package",
    "soong_namespace",
    "rust_defaults",
    "rust_library",
    "rust_binary",
    "rust_test",
    "rust_test_host",
    "aidl_interface",
    "android_app",
    "prebuilt_etc",
}
BP_TOP_MODULE_RE = re.compile(r"^([a-z][a-z0-9_]*)\s*\{", re.MULTILINE)
BP_NAME_RE = re.compile(r'\bname\s*:\s*"([^"]+)"')

MARKDOWN_LINK_RE = re.compile(r"!?\[[^\]]*\]\(([^)]+)\)")
FENCED_CODE_RE = re.compile(r"```.*?```", re.DOTALL)


def check_required_paths(errors: list[str]) -> None:
    for rel in REQUIRED_PATHS:
        target = REPO_ROOT / rel
        if not target.exists():
            errors.append(f"Missing required path: {rel}")


def check_app_scope(errors: list[str]) -> None:
    apps_dir = REPO_ROOT / "apps"
    if not apps_dir.exists():
        errors.append("Missing apps/ directory")
        return
    for app in EXPECTED_APPS:
        readme = apps_dir / app / "README.md"
        if not readme.exists():
            errors.append(f"Missing scoped app documentation: apps/{app}/README.md")
    for forbidden in FORBIDDEN_APP_DIRS:
        if (apps_dir / forbidden).exists():
            errors.append(f"Out-of-scope app directory present: apps/{forbidden}")
    actual_dirs = sorted(p.name for p in apps_dir.iterdir() if p.is_dir())
    if actual_dirs != sorted(EXPECTED_APPS):
        errors.append(
            f"apps/ directory mismatch: expected {sorted(EXPECTED_APPS)}, found {actual_dirs}"
        )


def check_markdown_links(errors: list[str]) -> None:
    for md_path in sorted(REPO_ROOT.rglob("*.md")):
        if ".git" in md_path.parts or "target" in md_path.parts:
            continue
        raw = md_path.read_text(encoding="utf-8")
        cleaned = FENCED_CODE_RE.sub("", raw)
        for match in MARKDOWN_LINK_RE.finditer(cleaned):
            href = match.group(1).strip()
            if (
                not href
                or href.startswith("#")
                or href.startswith("http://")
                or href.startswith("https://")
                or href.startswith("mailto:")
            ):
                continue
            target_part = href.split("#", 1)[0].strip()
            if not target_part:
                continue
            resolved = (md_path.parent / target_part).resolve()
            if not resolved.exists():
                rel_md = md_path.relative_to(REPO_ROOT)
                errors.append(f"Broken relative link in {rel_md}: {href}")


def check_manifests(errors: list[str]) -> None:
    manifest_dir = REPO_ROOT / "build" / "manifests"
    manifests = sorted(manifest_dir.glob("*.xml"))
    if not manifests:
        errors.append("No XML manifests found under build/manifests/")
        return

    for xml_path in manifests:
        rel_xml = xml_path.relative_to(REPO_ROOT)
        try:
            tree = ET.parse(xml_path)
        except ET.ParseError as exc:
            errors.append(f"Invalid XML in {rel_xml}: {exc}")
            continue

        root = tree.getroot()
        if root.tag != "manifest":
            errors.append(f"Manifest root tag must be <manifest> in {rel_xml}, got <{root.tag}>")
            continue

        remotes = {r.attrib.get("name", "") for r in root.findall("remote")}
        seen_paths: set[str] = set()

        for project in root.findall("project"):
            name = project.attrib.get("name", "")
            path = project.attrib.get("path", "")
            rev = project.attrib.get("revision", "")
            remote = project.attrib.get("remote", "")
            if not name or not path or not rev:
                errors.append(f"Incomplete <project> entry in {rel_xml}: {project.attrib}")
                continue
            if path in seen_paths:
                errors.append(f"Duplicate manifest path in {rel_xml}: {path}")
            seen_paths.add(path)
            if remote and remote not in remotes:
                errors.append(f"Unknown remote '{remote}' for {name} in {rel_xml}")
            if not FULL_SHA_RE.match(rev):
                errors.append(
                    f"Manifest revision is not a pinned 40-char SHA in {rel_xml}: "
                    f"{name} -> {rev}"
                )
            if name.startswith(FORBIDDEN_ENABLED_MANIFEST_PREFIXES):
                errors.append(
                    f"Proprietary mirror repository enabled by default in {rel_xml}: {name} "
                    "(must remain commented out per ADR-0006)"
                )

        # Ensure no active Android 14+ revisions or branch references slip into the manifest.
        raw_lower = xml_path.read_text(encoding="utf-8").lower()
        for token in FORBIDDEN_A14_TOKENS:
            if token in raw_lower:
                errors.append(f"Forbidden Android 14+ reference '{token}' found in {rel_xml}")


def check_forbidden_blobs(errors: list[str]) -> None:
    for top in FORBIDDEN_BLOB_DIRS:
        base = REPO_ROOT / top
        if not base.exists():
            continue
        for file_path in sorted(base.rglob("*")):
            if not file_path.is_file():
                continue
            if file_path.suffix.lower() in FORBIDDEN_BLOB_SUFFIXES:
                rel = file_path.relative_to(REPO_ROOT)
                errors.append(f"Forbidden binary/blob extension tracked under {top}/: {rel}")
    # Repo-wide guard against unauthorized APKs / Android bundles / DEX binaries.
    for file_path in sorted(REPO_ROOT.rglob("*")):
        if ".git" in file_path.parts or "target" in file_path.parts or "build" in file_path.parts:
            continue
        if file_path.is_file() and file_path.suffix.lower() in {".apk", ".aab", ".dex"}:
            rel = file_path.relative_to(REPO_ROOT)
            errors.append(f"Unauthorized Android binary tracked in repo: {rel}")


def strip_c_comments_and_strings(text: str) -> tuple[str, bool]:
    out: list[str] = []
    in_str = False
    in_block = False
    escaped = False
    i = 0
    n = len(text)
    while i < n:
        ch = text[i]
        if in_block:
            if ch == "*" and i + 1 < n and text[i + 1] == "/":
                in_block = False
                i += 2
            else:
                if ch == "\n":
                    out.append("\n")
                i += 1
            continue
        if in_str:
            if escaped:
                escaped = False
            elif ch == "\\":
                escaped = True
            elif ch == '"':
                in_str = False
            i += 1
            continue
        if ch == "/" and i + 1 < n and text[i + 1] == "/":
            while i < n and text[i] != "\n":
                i += 1
            continue
        if ch == "/" and i + 1 < n and text[i + 1] == "*":
            in_block = True
            i += 2
            continue
        if ch == '"':
            in_str = True
            i += 1
            continue
        out.append(ch)
        i += 1
    return "".join(out), in_str or in_block


def check_delimiters(text: str, rel: pathlib.Path, errors: list[str]) -> None:
    pairs = {"{": "}", "[": "]", "(": ")"}
    closers = {v: k for k, v in pairs.items()}
    stack: list[str] = []
    for ch in text:
        if ch in pairs:
            stack.append(ch)
        elif ch in closers:
            if not stack or stack[-1] != closers[ch]:
                errors.append(f"Mismatched delimiter '{ch}' in {rel}")
                return
            stack.pop()
    if stack:
        errors.append(f"Unclosed delimiters {stack} in {rel}")


def check_android_bp_syntax(errors: list[str]) -> None:
    for bp_path in sorted(REPO_ROOT.rglob("Android.bp")):
        if ".git" in bp_path.parts or "target" in bp_path.parts:
            continue
        rel_bp = bp_path.relative_to(REPO_ROOT)
        raw = bp_path.read_text(encoding="utf-8")
        cleaned, unterminated = strip_c_comments_and_strings(raw)
        if unterminated:
            errors.append(f"Unterminated string or block comment in {rel_bp}")
            continue
        check_delimiters(cleaned, rel_bp, errors)

        for match in BP_TOP_MODULE_RE.finditer(cleaned):
            mod_type = match.group(1)
            if mod_type not in ALLOWED_BP_MODULES:
                errors.append(f"Unexpected Soong module type '{mod_type}' in {rel_bp}")

        seen_names: set[str] = set()
        for match in BP_NAME_RE.finditer(raw):
            mod_name = match.group(1)
            if mod_name in seen_names:
                errors.append(f"Duplicate module name '{mod_name}' in {rel_bp}")
            seen_names.add(mod_name)


def check_aidl_syntax(errors: list[str]) -> None:
    for aidl_path in sorted(REPO_ROOT.rglob("*.aidl")):
        if ".git" in aidl_path.parts:
            continue
        rel = aidl_path.relative_to(REPO_ROOT)
        raw = aidl_path.read_text(encoding="utf-8")
        cleaned, unterminated = strip_c_comments_and_strings(raw)
        if unterminated:
            errors.append(f"Unterminated string or block comment in {rel}")
            continue
        check_delimiters(cleaned, rel, errors)
        if "package " not in cleaned or "interface " not in cleaned:
            errors.append(f"AIDL file missing package/interface declaration: {rel}")


def check_pure_aosp_makefiles(errors: list[str]) -> None:
    for top in ("device", "system"):
        base = REPO_ROOT / top
        if not base.exists():
            continue
        for mk_path in sorted(base.rglob("*.mk")):
            rel = mk_path.relative_to(REPO_ROOT)
            for lineno, line in enumerate(mk_path.read_text(encoding="utf-8").splitlines(), 1):
                stripped = line.lstrip()
                if stripped.startswith("#"):
                    continue
                if "vendor/lineage" in stripped:
                    errors.append(
                        f"Pure-AOSP violation: active vendor/lineage reference in {rel}:{lineno}"
                    )


def check_shell_scripts(errors: list[str]) -> None:
    for sh_path in sorted(REPO_ROOT.rglob("*.sh")):
        if ".git" in sh_path.parts or "target" in sh_path.parts:
            continue
        rel = sh_path.relative_to(REPO_ROOT)
        res = subprocess.run(["bash", "-n", str(sh_path)], capture_output=True, text=True)
        if res.returncode != 0:
            errors.append(f"Shell syntax error in {rel}: {res.stderr.strip()}")


def check_rust_metadata(errors: list[str]) -> None:
    for cargo_toml in sorted((REPO_ROOT / "rust").glob("*/Cargo.toml")):
        rel = cargo_toml.relative_to(REPO_ROOT)
        content = cargo_toml.read_text(encoding="utf-8")
        for expected in ('edition = "2021"', 'license = "Apache-2.0"', 'rust-version = "1.64"'):
            if expected not in content:
                errors.append(f"Missing required metadata ({expected}) in {rel}")


def check_rust_no_unsafe(errors: list[str]) -> None:
    for rs_path in sorted((REPO_ROOT / "rust").rglob("*.rs")):
        if "target" in rs_path.parts:
            continue
        rel = rs_path.relative_to(REPO_ROOT)
        text = rs_path.read_text(encoding="utf-8")
        if re.search(r"\bunsafe\b", text) and not re.search(r"#!\[forbid\(unsafe_code\)\]", text):
            errors.append(f"Unexpected 'unsafe' token without #![forbid(unsafe_code)] in {rel}")


def check_phase3_consistency(errors: list[str]) -> None:
    # 1. Verified kernel DTS display height (2280)
    board_cfg = (REPO_ROOT / "device/xiaomi/tulip/BoardConfig.mk").read_text(encoding="utf-8")
    if "TARGET_SCREEN_HEIGHT := 2280" not in board_cfg:
        errors.append("BoardConfig.mk must declare DTS-verified TARGET_SCREEN_HEIGHT := 2280")
    if "sdm660-common/configs/manifest.xml" in board_cfg:
        errors.append("BoardConfig.mk references wrong path sdm660-common/configs/manifest.xml")

    # 2. Shared Rust Soong namespace matches device.mk registration
    rust_bp = (REPO_ROOT / "rust/Android.bp").read_text(encoding="utf-8")
    device_mk = (REPO_ROOT / "device/xiaomi/tulip/device.mk").read_text(encoding="utf-8")
    if "soong_namespace" not in rust_bp:
        errors.append("rust/Android.bp missing shared soong_namespace {}")
    if "vendor/novamp/rust" not in device_mk:
        errors.append("device.mk missing vendor/novamp/rust in PRODUCT_SOONG_NAMESPACES")

    # 3. Corrected mlipay path in provenance.md
    prov = (REPO_ROOT / "vendor/xiaomi/tulip/provenance.md").read_text(encoding="utf-8")
    if "vendor/bin/hw/mlipayd@1.1" in prov:
        errors.append("provenance.md contains stale wrong path vendor/bin/hw/mlipayd@1.1")

    # 4. 4K excluded from TULIP_VIDEO_MODES in camera.rs
    cam_rs = (REPO_ROOT / "rust/novamp-core/src/camera.rs").read_text(encoding="utf-8")
    m = re.search(r"pub const TULIP_VIDEO_MODES:.*?=\s*&\[(.*?)\];", cam_rs, re.DOTALL)
    if not m:
        errors.append("Could not locate TULIP_VIDEO_MODES in rust/novamp-core/src/camera.rs")
    elif "2160" in m.group(1) or "3840" in m.group(1):
        errors.append("4K (2160p/3840) must remain excluded from TULIP_VIDEO_MODES")

    # 5. AIDL design doc matches unstable: true Rust crate name
    aidl_doc = (REPO_ROOT / "docs/rust-binder-aidl-design.md").read_text(encoding="utf-8")
    if "org_novamp_diagnostics-V1-rust" in aidl_doc:
        errors.append("docs/rust-binder-aidl-design.md still cites versioned -V1-rust crate name")

    # 6. Pre-build AOSP tree checker self-test
    res = subprocess.run(
        [sys.executable, str(REPO_ROOT / "build/scripts/check_aosp_tree.py"), "--self-test"],
        capture_output=True,
        text=True,
    )
    if res.returncode != 0:
        errors.append(f"check_aosp_tree.py --self-test failed: {res.stderr.strip()}")


def check_phase4_consistency(errors: list[str]) -> None:
    # 1. Stripped pure-AOSP VINTF manifest parses cleanly and excludes removed HALs.
    vintf_path = REPO_ROOT / "device/xiaomi/tulip/vintf/manifest_pure_aosp.xml"
    try:
        vintf_root = ET.parse(vintf_path).getroot()
        hal_names = {
            (hal.findtext("name") or "").strip() for hal in vintf_root.findall("hal")
        }
        for dropped in ("com.dsi.ant", "vendor.lineage.livedisplay", "vendor.qti.hardware.fm"):
            if any(h.startswith(dropped) for h in hal_names):
                errors.append(f"Stripped HAL '{dropped}' still active in {vintf_path.name}")
    except ET.ParseError as exc:
        errors.append(f"Invalid XML in manifest_pure_aosp.xml: {exc}")

    # 2. sdm660_pure_aosp.mk has no active LineageOS/ANT+/FM2 entries.
    sdm_mk = (REPO_ROOT / "device/xiaomi/tulip/sdm660_pure_aosp.mk").read_text(encoding="utf-8")
    for lineno, line in enumerate(sdm_mk.splitlines(), 1):
        if line.lstrip().startswith("#"):
            continue
        for banned in (
            "XiaomiDoze",
            "IFAAService",
            "livedisplay",
            "trust@1.0",
            "overlay-lineage",
            "AntHalService",
            "FM2",
        ):
            if banned in line:
                errors.append(f"Banned active entry '{banned}' in sdm660_pure_aosp.mk:{lineno}")

    # 3. Read-only diagnostics daemon lifecycle & enforcing SELinux checks.
    rc_text = (REPO_ROOT / "system/init/novamp_diagd.rc").read_text(encoding="utf-8")
    if "user system" not in rc_text or "user root" in rc_text:
        errors.append("novamp_diagd.rc must run under 'user system' (never root)")
    te_text = (REPO_ROOT / "system/sepolicy/private/novamp_diagd.te").read_text(encoding="utf-8")
    te_active = "\n".join(
        l for l in te_text.splitlines() if not l.lstrip().startswith("#")
    )
    if re.search(r"\bpermissive\b", te_active):
        errors.append("novamp_diagd.te must remain enforcing (no 'permissive')")
    diagd_rs = (REPO_ROOT / "rust/novamp-diagd/src/main.rs").read_text(encoding="utf-8")
    if "#![forbid(unsafe_code)]" not in diagd_rs:
        errors.append("rust/novamp-diagd/src/main.rs missing #![forbid(unsafe_code)]")
    aidl_text = (
        REPO_ROOT / "system/aidl/org/novamp/diagnostics/INovampDiagnostics.aidl"
    ).read_text(encoding="utf-8")
    for method in ("getMaxThermalMillicelsius", "getCpuUtilizationPercent"):
        if method not in aidl_text:
            errors.append(f"INovampDiagnostics.aidl missing method {method}")

    # 4. Novamp Media Player API 33, Media3 1.1.1, XML, zero-GMS, zero-INTERNET checks.
    media_root = REPO_ROOT / "apps/novamp-media"
    gradle_text = (media_root / "app/build.gradle.kts").read_text(encoding="utf-8")
    for required in (
        'namespace = "org.novamp.media"',
        'applicationId = "org.novamp.media"',
        "compileSdk = 33",
        "minSdk = 33",
        "targetSdk = 33",
        'val media3Version = "1.1.1"',
    ):
        if required not in gradle_text:
            errors.append(f"apps/novamp-media/app/build.gradle.kts missing '{required}'")
    for xml_path in sorted(media_root.rglob("*.xml")):
        try:
            ET.parse(xml_path)
        except ET.ParseError as exc:
            errors.append(f"Invalid XML in {xml_path.relative_to(REPO_ROOT)}: {exc}")
    for src in sorted(media_root.rglob("*")):
        if src.is_file() and src.suffix.lower() in {".kts", ".kt", ".xml"}:
            body = src.read_text(encoding="utf-8")
            if "com.google.android.gms" in body:
                errors.append(f"GMS dependency forbidden in {src.relative_to(REPO_ROOT)}")
            if "android.permission.INTERNET" in body:
                errors.append(f"INTERNET permission forbidden in {src.relative_to(REPO_ROOT)}")


def check_phase5_consistency(errors: list[str]) -> None:
    fc_text = (REPO_ROOT / "system/sepolicy/private/file_contexts").read_text(encoding="utf-8")
    if "/system_ext/bin/novamp-diagd" not in fc_text or "novamp_diagd_exec" not in fc_text:
        errors.append("file_contexts missing /system_ext/bin/novamp-diagd -> novamp_diagd_exec")
    te_text = (REPO_ROOT / "system/sepolicy/private/novamp_diagd.te").read_text(encoding="utf-8")
    if "coredomain" not in te_text:
        errors.append("novamp_diagd.te missing required Treble coredomain attribute")
    board_cfg = (REPO_ROOT / "device/xiaomi/tulip/BoardConfig.mk").read_text(encoding="utf-8")
    if "SYSTEM_EXT_PRIVATE_SEPOLICY_DIRS += vendor/novamp/system/sepolicy/private" not in board_cfg:
        errors.append("BoardConfig.mk missing SYSTEM_EXT_PRIVATE_SEPOLICY_DIRS for novamp sepolicy")
    if "TARGET_KERNEL_CLANG_COMPILE := true" not in board_cfg:
        errors.append("BoardConfig.mk missing TARGET_KERNEL_CLANG_COMPILE := true")
    for script in (
        "build/scripts/audit_aosp_manifest_conflicts.py",
        "build/scripts/verify_kernel_config.py",
    ):
        res = subprocess.run(
            [sys.executable, str(REPO_ROOT / script), "--self-test"],
            capture_output=True,
            text=True,
        )
        if res.returncode != 0:
            errors.append(f"{script} --self-test failed: {res.stderr.strip()}")


def main() -> int:
    errors: list[str] = []
    check_required_paths(errors)
    check_app_scope(errors)
    check_markdown_links(errors)
    check_manifests(errors)
    check_forbidden_blobs(errors)
    check_android_bp_syntax(errors)
    check_aidl_syntax(errors)
    check_pure_aosp_makefiles(errors)
    check_shell_scripts(errors)
    check_rust_metadata(errors)
    check_rust_no_unsafe(errors)
    check_phase3_consistency(errors)
    check_phase4_consistency(errors)
    check_phase5_consistency(errors)

    if errors:
        print("Repository validation FAILED:", file=sys.stderr)
        for err in errors:
            print(f"  - {err}", file=sys.stderr)
        return 1

    print(
        "Repository validation passed (structure, 6-app scope incl. novamp-media, "
        "docs links, pinned manifests, blob/APK guard, Android.bp, AIDL, pure-AOSP "
        "makefiles & VINTF, novamp-diagd SELinux/rc, API 33/GMS-free checks, shell syntax, "
        "check_aosp_tree self-test, Rust metadata)."
    )
    print(
        "Note: Static validation only; does NOT compile AOSP Soong, build a ROM image, "
        "or prove physical device bootability."
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
