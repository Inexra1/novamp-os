#!/usr/bin/env python3
"""Lightweight Phase 1 repository structure, documentation, and policy checks.

IMPORTANT:
This script validates documentation links, directory layout, XML manifest syntax,
basic Android.bp brace balance, Rust crate metadata, and a guard against
accidentally committing proprietary binary blobs.

It does NOT compile AOSP, evaluate Soong blueprints, or prove that Android boots.
"""

from __future__ import annotations

import pathlib
import re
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
    "docs/architecture.md",
    "docs/decisions/README.md",
    "docs/phase-2-roadmap.md",
    "device/xiaomi/tulip/README.md",
    "kernel/xiaomi/tulip/README.md",
    "vendor/xiaomi/tulip/README.md",
    "system/README.md",
    "build/README.md",
    "build/manifests/novamp-aosp13-tulip.xml",
    "rust/README.md",
    "rust/Cargo.toml",
    "rust/novamp-core/Cargo.toml",
    "rust/novamp-core/Android.bp",
    "rust/novamp-diag/Cargo.toml",
    "rust/novamp-diag/Android.bp",
]

FORBIDDEN_BLOB_DIRS = ("device", "kernel", "vendor")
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

MARKDOWN_LINK_RE = re.compile(r"!?\[[^\]]*\]\(([^)]+)\)")
FENCED_CODE_RE = re.compile(r"```.*?```", re.DOTALL)


def check_required_paths(errors: list[str]) -> None:
    for rel in REQUIRED_PATHS:
        target = REPO_ROOT / rel
        if not target.exists():
            errors.append(f"Missing required path: {rel}")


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

        for project in root.findall("project"):
            name = project.attrib.get("name", "")
            path = project.attrib.get("path", "")
            rev = project.attrib.get("revision", "")
            if not name or not path or not rev:
                errors.append(f"Incomplete <project> entry in {rel_xml}: {project.attrib}")
            if name.startswith(FORBIDDEN_ENABLED_MANIFEST_PREFIXES):
                errors.append(
                    f"Proprietary mirror repository enabled by default in {rel_xml}: {name} "
                    "(must remain commented out per ADR-0006)"
                )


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


def check_android_bp_syntax(errors: list[str]) -> None:
    for bp_path in sorted(REPO_ROOT.rglob("Android.bp")):
        if ".git" in bp_path.parts or "target" in bp_path.parts:
            continue
        rel_bp = bp_path.relative_to(REPO_ROOT)
        text = bp_path.read_text(encoding="utf-8")
        # Strip // line comments and double-quoted strings for a lightweight structural check.
        in_str = False
        escaped = False
        depth = 0
        i = 0
        n = len(text)
        while i < n:
            ch = text[i]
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
            if ch == '"':
                in_str = True
            elif ch == "{":
                depth += 1
            elif ch == "}":
                depth -= 1
                if depth < 0:
                    errors.append(f"Unmatched closing brace in {rel_bp}")
                    break
            i += 1
        if in_str:
            errors.append(f"Unterminated string literal in {rel_bp}")
        if depth != 0:
            errors.append(f"Unbalanced braces in {rel_bp} (final depth={depth})")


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


def main() -> int:
    errors: list[str] = []
    check_required_paths(errors)
    check_markdown_links(errors)
    check_manifests(errors)
    check_forbidden_blobs(errors)
    check_android_bp_syntax(errors)
    check_rust_metadata(errors)
    check_rust_no_unsafe(errors)

    if errors:
        print("Repository validation FAILED:", file=sys.stderr)
        for err in errors:
            print(f"  - {err}", file=sys.stderr)
        return 1

    print(
        "Repository validation passed (structure, docs links, manifests, "
        "blob guard, Android.bp braces, Rust metadata)."
    )
    print("Note: This check does NOT compile AOSP or prove device bootability.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
