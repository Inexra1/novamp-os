# ADR-0008: Camera Recording Targets and Hardware Validation Gate

- **Status:** Accepted
- **Date:** 2026-12-16

## Context

Novamp Camera aims to deliver clean video capture on the Redmi Note 6 Pro (`tulip`, Snapdragon 636, Spectra 160 ISP). Phase 2 inspection of upstream `sdm660-common` configs shows:

- `media_profiles_V1_0.xml` declares `1080p@30` and `2160p@30` (plus high-speed `720p@240` / `1080p@120`), with **no** standard `1080p@60` or `2560x1440` (2K) profile.
- `media_codecs_performance.xml` reports measured AVC `1080p` encoding at **`40–40 fps`** and HEVC `1080p` at **`16–45 fps`** (`4K` HEVC `13–26 fps`).
- Community reports state `60 fps` GCam modes do not work on `tulip`.

## Decision

1. **`1080p @ 30 fps`** is the **essential baseline target** (rear and front).
2. **`1080p @ 60 fps`** is the **primary enhancement target**, strictly gated on real Camera2 probing and measured MP4 frame timestamps (never advertised as supported before proven).
3. **`2560x1440 (2K) @ 30 fps`** and **`3840x2160 (4K) @ 30 fps`** are secondary investigative modes subject to thermal, frame-drop, and Camera2 stream checks.
4. **`4K @ 60 fps`** is explicitly out of scope (exceeds the hardware encoder's `972,000` MB/s limit by 2×).
5. Novamp Camera must query `CameraCharacteristics` and `MediaCodecInfo` dynamically at runtime rather than hardcoding unsupported resolutions or frame rates.

## Consequences

- Prevents false capability claims and broken recording presets.
- Gives Phase 3 a deterministic validation gate encoded in `novamp_core::camera`.
