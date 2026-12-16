# Novamp Camera (`apps/novamp-camera/`)

- **Package / Soong target:** `org.novamp.camera` / `NovampCamera` (`product_specific: true`, API 33)
- **Status:** Phase 3 integration contract — **NO recording mode claimed working yet** ([docs/camera-hardware-research.md](../../docs/camera-hardware-research.md), [ADR-0008](../../docs/decisions/0008-camera-target-modes-and-validation-gate.md)).

## Implementation boundary

- **Kotlin/Java UI & capture layer:** Android 13 Camera2 API (`CameraManager`, `CameraCaptureSession`) + `MediaCodec` / `MediaMuxer`.
- **Native layer:** Shared `novamp_core::camera` budget model (`rust/novamp-core/src/camera.rs`); selective C/C++ NDK/JNI only where measured latency requires it (buffer copies, gyro/EIS timestamps, frame-drop logging).
- **Permissions:** `CAMERA`, `RECORD_AUDIO`, scoped `MediaStore` write (optional location off by default).

## Phase 3 recording mode contract (`tulip` — **4K excluded**)

| Mode | Policy | Hardware evidence |
| --- | --- | --- |
| **1080p @ 30 fps** | **Required baseline** | In `media_profiles_V1_0.xml`; AVC measured `40–40 fps` |
| **1080p @ 60 fps** | **Enhancement target (gated)** | Absent from `media_profiles_V1_0.xml`; exceeds measured AVC `40` & HEVC `45` fps; enable only if `ffprobe` verifies ~60 unique fps |
| **1440p @ 30 fps** | **Optional (gated)** | Absent from `media_profiles_V1_0.xml`; enable only if advertised by Camera2 & accepted by hardware encoder |
| **720p @ 30 fps** | **Fallback** | In `media_profiles_V1_0.xml` (14 Mbps); AVC measured `32–37 fps` |
| **4K (`2160p`)** | **Explicitly excluded** | Hidden/disabled per Phase 3 scope & ADR-0008 |

**Prohibitions:** Never duplicate frames, fake FPS metadata, or upscale video to claim native recording support.
