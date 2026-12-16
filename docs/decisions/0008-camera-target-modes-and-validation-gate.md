# ADR-0008: Camera Recording Targets and Hardware Validation Gate (Updated Phase 3)

- **Status:** Accepted (updated in Phase 3)
- **Date:** 2026-12-16

## Context

Novamp Camera targets reliable, honest video recording on the Xiaomi Redmi Note 6 Pro (`tulip`, Snapdragon 636, Spectra 160 ISP). Verified upstream `sdm660-common` configs show:

- `media_profiles_V1_0.xml` declares `720p@30` (14 Mbps) and `1080p@30` (20 Mbps), with **no** standard `1080p@60` or `2560x1440` (1440p) profile.
- `media_codecs_performance.xml` measures AVC `720p` at `32–37 fps`, AVC `1080p` at `40–40 fps`, and HEVC `1080p` at `16–45 fps`.
- Community reports state `60 fps` GCam modes do not work on `tulip`.
- Per explicit project direction in Phase 3, **4K (`2160p`) is excluded** from Novamp Camera's planned recording modes.

## Decision

1. **`1080p @ 30 fps`** is the **required baseline**.
2. **`1080p @ 60 fps`** is the **enhancement target**, strictly gated on real Camera2 probing and measured MP4 frame timestamps (`ffprobe`).
3. **`1440p @ 30 fps`** is **optional**, enabled only if genuinely supported by both Camera2 and the hardware encoder.
4. **`720p @ 30 fps`** is the **fallback** mode.
5. **4K (`2160p`) is explicitly excluded** from Novamp Camera's planned recording modes.
6. **No cheating:** Never enable unsupported profiles, duplicate frames, fake frame rates, or upscale lower-resolution video while claiming native recording support.
7. Runtime presets must be built dynamically from `CameraCharacteristics` and `MediaCodecList` — encoded statically in `novamp_core::camera::TULIP_VIDEO_MODES` and `is_planned_novamp_mode()`.

## Consequences

- Keeps Novamp Camera aligned with real SDM636 thermal/encoder headroom and avoids false claims.
- Focuses Phase 4 camera testing strictly on `720p30`, `1080p30`, `1080p60`, and `1440p30`.
