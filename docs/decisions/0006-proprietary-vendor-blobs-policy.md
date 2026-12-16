# ADR-0006: Prohibit proprietary vendor blobs in Git; extract locally with provenance tracking

- **Status:** Accepted (Phase 1)
- **Date:** 2026-12-16

## Context

Booting Android 13 on Xiaomi Redmi Note 6 Pro requires ~1,200+ proprietary entries across `sdm660-common` and `twolip` `proprietary-files.txt` (sourced from Xiaomi `tulip`, Xiaomi `jasmine`, Cat S62 Pro, Nokia `PL2_sprout`, Xiaomi `wayne`/`jason`, and `caymanslm`). These binaries are copyrighted by Qualcomm Technologies, Inc., Xiaomi Inc., and third-party vendors with no open-source redistribution license.

## Decision

1. **Never commit proprietary blobs** (`.so`, `.bin`, `.mbn`, `.elf`, firmware images, extracted `vendor/xiaomi/*/proprietary/` trees) to this repository.
2. Add explicit `.gitignore` entries and a CI guard (`build/scripts/validate_repo.py`) that fails if binary blob extensions appear under `device/`, `kernel/`, or `vendor/`.
3. Keep `vendor/xiaomi/tulip/` limited to policy and provenance documentation until an authorized extraction workflow (`extract-files.sh` against user-owned hardware/firmware) is wired up in Phase 2.
4. Keep proprietary vendor mirror entries commented out by default in `build/manifests/novamp-aosp13-tulip.xml`.

## Consequences

- This public repository remains clean and legally safe to host and contribute to.
- Users and CI cannot produce a flashable device ROM solely from cloning this repo without supplying properly extracted vendor blobs locally.
