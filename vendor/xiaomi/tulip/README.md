# `vendor/xiaomi/tulip/` — Proprietary Blob Policy & Reproducible Extraction

Novamp OS **never** stores copyrighted or proprietary vendor binaries, firmware images, or generated proprietary makefiles in Git ([ADR-0006](../../../docs/decisions/0006-proprietary-vendor-blobs-policy.md)).

## Contents

| File | Purpose |
| --- | --- |
| [provenance.md](provenance.md) | Verified 1,141-entry blob breakdown (`646` `twolip` + `489` core + `4` FM + `2` IR), OEM firmware sources, and required `blob_fixup()` `patchelf` patches. |
| [extract-blobs.sh](extract-blobs.sh) | Safe wrapper script validating an AOSP 13 workspace and invoking upstream `extract-files.sh` against an authorized local firmware dump or connected `adb` device (`--dry-run` supported). |

## Quick usage (Phase 3 build host)

```sh
# Validate paths first without extracting:
vendor/xiaomi/tulip/extract-blobs.sh \
  --aosp-root ~/novamp-aosp13 \
  --src /path/to/authorized-stock-dump \
  --dry-run

# Run extraction:
vendor/xiaomi/tulip/extract-blobs.sh \
  --aosp-root ~/novamp-aosp13 \
  --src /path/to/authorized-stock-dump
```

Or extract directly from an owned device with USB debugging enabled by omitting `--src` (defaults to `adb`).

## Remaining blockers

- No physical `tulip` unit or authorized stock dump was available during Phase 2, so blob extraction has **not** been executed yet.
- Cross-device OEM blobs used by upstream `sdm660-common` (`jasmine`, `wayne`, `jason`, `S62Pro`, `caymanslm`) require legal review before any public binary redistribution.
- `camera.sdm660.so` ABI shim (`libcamera_sdm660_shim.so`) must be verified on Android 13 runtime after extraction.
