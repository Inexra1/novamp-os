# `build/` — Manifests, Build Guide & Validation Tooling

Contains pure AOSP Android 13 build configuration, host documentation, and validation scripts:

- `manifests/novamp-aosp13-tulip.xml` — Pinned AOSP 13 (`android-13.0.0_r75`) local manifest with full 40-character commit SHAs verified on `2026-12-16`. **Not yet synced or compiled.**
- `env/novamp-build-guide.md` — Reproducible x86_64 Linux build procedure, stage-by-stage disk/RAM estimates, artifact paths, `sha256sum` verification, and exact first-build commands.
- `scripts/validate_repo.py` — Zero-dependency Python 3 repository validator run in CI (layout, links, pinned manifest + Android 13 policy, `Android.bp` structure + `rust/Android.bp` namespace, `TARGET_SCREEN_HEIGHT := 2280` check, AIDL syntax, pure-AOSP makefiles, shell syntax, Rust metadata/no-unsafe, blob guard, 6-app scope rejecting `novamp-music`, and 4K camera exclusion check).
- `scripts/check_aosp_tree.py` — Pre-build validator for an actual synced AOSP 13 tree (`--aosp-root`, plus `--self-test` run in CI).

## Important limitations

- Nothing in `build/` compiles AOSP, evaluates `Android.bp` via `soong_ui`, or produces a bootable ROM image.
- Proprietary vendor mirror repositories remain **commented out** in the manifest per [ADR-0006](../docs/decisions/0006-proprietary-vendor-blobs-policy.md).
