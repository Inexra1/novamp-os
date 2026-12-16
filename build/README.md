# `build/` — Manifests & Repository Validation

Contains reproducible build-planning metadata and Phase 1 validation scripts:

- `manifests/novamp-aosp13-tulip.xml` — Draft AOSP `repo` local manifest template referencing verified upstream repositories and branches for `android-13.0.0_r75`. **Not yet synced or compiled.**
- `scripts/validate_repo.py` — Lightweight Python 3 stdlib validator run in CI (structure, docs links, XML syntax, `Android.bp` brace balance, Rust crate metadata, and proprietary-blob guard).

## Important limitations

- Nothing in `build/` compiles AOSP or produces a ROM image in Phase 1.
- The local manifest lists branch names (with observed `2026-12-16` commit prefixes in comments). During Phase 2, once `repo sync` succeeds and builds pass, pin every `<project>` `revision` to a verified full 40-character SHA for strict reproducibility.
- Proprietary vendor mirror repositories remain **commented out** in the manifest per [ADR-0006](../docs/decisions/0006-proprietary-vendor-blobs-policy.md).
- Additional dependencies referenced by `sdm660.mk` (such as `vendor/qcom/opensource/usb/etc` and `hardware/google/pixel` / `libperfmgr`, or replacements for `vendor.lineage.*`) still need to be audited and added or removed during Phase 2.
