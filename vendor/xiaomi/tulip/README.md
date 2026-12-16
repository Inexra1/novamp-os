# `vendor/xiaomi/tulip/` — Proprietary Blob Policy & Reproducible Extraction

Novamp OS **never** stores copyrighted or proprietary vendor binaries, firmware images, or generated proprietary makefiles in Git ([ADR-0006](../../../docs/decisions/0006-proprietary-vendor-blobs-policy.md)).

## Contents

| File | Purpose |
| --- | --- |
| [provenance.md](provenance.md) | Corrected 1,141-entry blob breakdown, exact upstream OEM firmware pins, exact `blob_fixup()` script & path attribution, Keymaster `@3.0` service vs `@4.0.vendor` lib analysis, and legitimate stock dump layout requirements. |
| [extract-blobs.sh](extract-blobs.sh) | Safe wrapper script validating an AOSP 13 workspace, running upstream `extract-files.sh` (`--dry-run`, `--only-common`, `--only-target`), and verifying extracted makefiles + ELF `blob_fixup()` patches via `--verify-only` (uses `readelf` when installed). |

## Quick usage (Phase 4 build host)

```sh
# 1. Validate paths first without extracting:
vendor/xiaomi/tulip/extract-blobs.sh \
  --aosp-root ~/novamp-aosp13 \
  --src /path/to/authorized-stock-dump \
  --dry-run

# 2. Run extraction (never downloads anything):
vendor/xiaomi/tulip/extract-blobs.sh \
  --aosp-root ~/novamp-aosp13 \
  --src /path/to/authorized-stock-dump

# 3. Verify generated makefiles and blob_fixup ELF entries:
vendor/xiaomi/tulip/extract-blobs.sh \
  --aosp-root ~/novamp-aosp13 \
  --verify-only
```

Or extract directly from a device you own with USB debugging enabled by omitting `--src` (defaults to `adb`).

## Remaining blockers

- No physical `tulip` unit or authorized stock dump was available during Phase 3, so extraction and `--verify-only` have **not** been executed on real blobs yet.
- Cross-device OEM blobs used by upstream `sdm660-common` (`jasmine`, `S62Pro`, `wayne`, `jason`, `PL2_sprout`) require legal review before any public binary redistribution.
- `android.hardware.keymaster@3.0-service-qti` vs `android.hardware.keymaster@4.0.vendor` runtime linking must be verified via `readelf -d` and `m check-vintf-all`.
