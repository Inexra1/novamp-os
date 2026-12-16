# Novamp Camera (`apps/novamp-camera/`)

> **Status:** Phase 2 architecture specification — grounded in verified `tulip` metadata ([docs/camera-hardware-research.md](../../docs/camera-hardware-research.md), [ADR-0008](../../docs/decisions/0008-camera-target-modes-and-validation-gate.md)). **No recording mode is claimed to work until tested on physical hardware.**

## Architecture split

- **UI / Framework layer (Kotlin/Java):** Android 13 **Camera2 API** (`CameraManager`, `CameraCaptureSession`) + `MediaCodec` / `MediaMuxer` recording pipeline.
- **Native layer (C/C++ NDK/JNI + Rust config evaluator):**
  - Shared `novamp_core::camera` budget model (`rust/novamp-core/src/camera.rs`) documents SDM636 ceilings and prevents unrealistic presets.
  - Selective C/C++ native layer only where measured latency demands it (YUV/buffer handling, gyro/EIS timestamp math, frame-drop instrumentation).

## Recording mode policy for Redmi Note 6 Pro (`tulip`)

| Mode | Policy | Verified Phase 2 evidence |
| --- | --- | --- |
| **1080p @ 30 fps** | **Essential baseline** | Declared in `media_profiles_V1_0.xml` (rear `cam0`/`cam2`, front `cam1`) |
| **1080p @ 60 fps** | **Primary enhancement target (gated)** | **Not** in `media_profiles_V1_0.xml`; measured AVC `1080p` is `40–40 fps`, HEVC `16–45 fps`; community reports `60 fps` broken on GCam |
| **1440p (2K) @ 30 fps** | Exploratory (gated) | **Not** in `media_profiles_V1_0.xml`; requires Camera2 `StreamConfigurationMap` check |
| **2160p (4K) @ 30 fps** | Optional / thermal-gated | Declared at 42 Mbps; HEVC measured `13–26 fps` |
| **2160p (4K) @ 60 fps** | **Disabled** | Exceeds encoder `972,000` MB/s limit by 2× |

## Mandatory runtime design rule

Query `CameraCharacteristics` (`SCALER_STREAM_CONFIGURATION_MAP`, `CONTROL_AE_AVAILABLE_TARGET_FPS_RANGES`, `CONTROL_VIDEO_STABILIZATION_MODES`, `HIGH_SPEED_VIDEO_CONFIGURATIONS`) and `MediaCodecList` dynamically at launch. Never hardcode unsupported resolutions or frame rates, and verify written MP4 frame timestamps in Phase 3 tests.
