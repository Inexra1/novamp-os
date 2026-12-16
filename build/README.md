# `build/` — Manifests, Build Guide & Repository Validation

Contains reproducible pure AOSP Android 13 build configuration, host documentation, and Phase 1/2 validation scripts:

- `manifests/novamp-aosp13-tulip.xml` — Pinned AOSP 13 (`android-13.0.0_r75`) local manifest template with full 40-character commit SHAs verified on `2026-12-16`. **Not yet synced or compiled.**
- `env/novamp-build-guide.md` — Reproducible build procedure, host prerequisites, incremental Soong/VINTF validation steps, and realistic cloud vs. local compute assessment.
- `scripts/validate_repo.py` — Zero-dependency Python 3 validator run in CI (layout, relative Markdown links, XML manifest schema + full-SHA pinning + Android 13-only policy + duplicate-path check, `Android.bp` braces/brackets/parens/module check, AIDL syntax check, Rust metadata & no-unsafe guard, proprietary blob guard, scope guard confirming `apps/novamp-music` is absent, and shell/makefile checks).

## Important limitations

- Nothing in `build/` compiles AOSP or produces a bootable ROM image yet.
- Proprietary vendor mirror repositories remain **commented out** in the manifest per [ADR-0006](../docs/decisions/0006-proprietary-vendor-blobs-policy.md).
- `hardware/google/pixel` (optional override for `libperfmgr`), FM radio, and ANT+ repos remain optional/commented until audited during Phase 3 AOSP sync.
