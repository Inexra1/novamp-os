# Novamp Camera (`apps/novamp-camera/`)

> **Status:** Phase 2 architecture specification — grounded in verified `tulip` metadata ([camera research](../../docs/camera-hardware-research.md), [ADR-0008](../../docs/decisions/0008-camera-target-modes-and-validation-gate.md)). No recording mode is claimed to work until tested on physical hardware.

## Architecture split

- **UI / Framework layer (Kotlin/Java):** Android 13 Camera2 API (`CameraManager`, `CameraCaptureSession`) + `MediaCodec` / `MediaMuxer` recording pipeline.
- **Native layer (C/C++ NDK/JNI + Rust config evaluator):**
  - Shared `novamp_core::camera` budget model documents SDM636 ceilings and helps prevent unrealistic presets.
  - Selective C/C++ native code only where measured latency demands it (YUV/buffer handling, gyro/EIS timestamp math, frame-drop instrumentation).

## Recording mode policy for Redmi Note 6 Pro (`tulip`)

| Mode | Policy | Evidence / validation gate |
| --- | --- | --- |
| **1080p @ 30 fps** | **Essential baseline** | Standard profile declared upstream; still requires on-device validation |
| **1080p @ 60 fps** | **Primary enhancement target (gated)** | No standard profile listed; requires Camera2 FPS-range, encoder and MP4 timestamp tests |
| **1440p @ 30 fps** | Optional investigation (gated) | No standard profile listed; requires Camera2 stream negotiation and sustained recording tests |
| **720p @ 30 fps** | Fallback (gated) | Must be confirmed through runtime Camera2 and encoder capability queries |

**4K recording is excluded from Novamp Camera's product scope.**

## Mandatory runtime design rule

Query `CameraCharacteristics` (`SCALER_STREAM_CONFIGURATION_MAP`, `CONTROL_AE_AVAILABLE_TARGET_FPS_RANGES`, `CONTROL_VIDEO_STABILIZATION_MODES`, `HIGH_SPEED_VIDEO_CONFIGURATIONS`) and `MediaCodecList` dynamically. Never hardcode unsupported resolutions or frame rates, and verify written MP4 frame timestamps during device testing.
