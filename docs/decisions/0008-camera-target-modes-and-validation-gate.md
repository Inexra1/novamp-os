# ADR-0008: Camera Recording Targets and Hardware Validation Gate

- **Status:** Accepted
- **Date:** 2026-12-16

## Context

Novamp Camera targets the Redmi Note 6 Pro (`tulip`, Snapdragon 636, Spectra 160 ISP). Phase 2 inspection of upstream `sdm660-common` configurations shows:

- `media_profiles_V1_0.xml` declares the standard `1080p@30` profile; no standard `1080p@60` or `2560x1440` (2K) profile is listed.
- `media_codecs_performance.xml` reports measured AVC `1080p` encoding at `40 fps` and HEVC `1080p` at up to `45 fps`.
- Community reports state that `60 fps` GCam modes do not work reliably on `tulip`.

## Decision

1. **`1080p @ 30 fps`** is the essential baseline target.
2. **`1080p @ 60 fps`** is the primary enhancement target, strictly gated on real Camera2 probing and measured MP4 frame timestamps. It must never be advertised as supported before proven.
3. **`2560x1440 (2K) @ 30 fps`** is an optional investigation, only if Camera2 stream negotiation and sustained recording tests demonstrate support.
4. **`720p @ 30 fps`** is the lower-resolution fallback, subject to runtime Camera2 and encoder validation.
5. **4K recording is excluded from Novamp Camera's product scope.** It must not appear as a planned preset, implementation target, or acceptance criterion.
6. Novamp Camera must query `CameraCharacteristics` and `MediaCodecInfo` dynamically at runtime rather than hardcoding unsupported resolutions or frame rates.

## Consequences

- Prevents false capability claims and unsupported recording presets.
- Keeps the product scope aligned with the approved recording requirements.
- Requires all recording modes to be validated on the actual device before being enabled.
