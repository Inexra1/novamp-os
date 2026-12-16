# Camera Hardware Research — Xiaomi Redmi Note 6 Pro (`tulip`)

> **Core honesty rule:** No camera recording mode is claimed to work on Novamp OS until tested on a physical Redmi Note 6 Pro running an Android 13 build. Every claim below distinguishes **verified upstream XML/blob metadata**, **published specs/community reports**, and **unproven targets**.

## 1. Verified hardware & ISP baseline

- **ISP / SoC:** Qualcomm Spectra 160 ISP on Snapdragon 636 (published spec: up to 24 MP single / 16 MP dual capture).
- **Camera sensor & actuator libraries verified in `LineageOS/android_device_xiaomi_twolip/proprietary-files.txt` (`5b0a7602e01d513db4a6166bded30cfec93b0567`, 570 of 646 device blobs are camera-related):**

| Position | Sensor module(s) in vendor list | Notes / ambiguity |
| --- | --- | --- |
| Rear main | **Samsung `S5K2L7`** (12 MP, f/1.9, Dual Pixel PDAF) + **`AK7374`** actuator | Ofilm and QTech multi-source chromatix variants |
| Rear depth | **Samsung `S5K5E8`** (5 MP) | Secondary depth camera |
| Front main | **Samsung `S5K3T1`** (20 MP, f/2.0) | Ofilm and Sunny variants; `libSonyIMX376*RmscLibrary.so` also present in blob list |
| Front depth | **OmniVision `OV02A10`** (2 MP) | Secondary depth camera; `ov13855_eeprom` also listed upstream — **verify on real hardware** |

- **Android 13 HAL shim required:** `vendor/lib/hw/camera.sdm660.so` requires `patchelf` injection of **`libcamera_sdm660_shim.so`** (adapts 3-argument `GraphicBuffer::lock` to Android 13's 5-argument ABI).
- **Important vendor encoder flags (`sdm660-common/vendor.prop`):**
  - `persist.vendor.camera.preview.ubwc=0` (UBWC disabled on preview path)
  - `vendor.vidc.enc.disable_bframes=1` (B-frames disabled)
  - `vendor.vidc.enc.disable.pq=true` (encoder PQ disabled)

## 2. Encoder ceiling vs. measured performance vs. declared profiles

Inspected directly from `LineageOS/android_device_xiaomi_sdm660-common` (`lineage-20`):

### A. Declared codec ceilings (`configs/media_codecs.xml`)
- Hardware AVC and HEVC encoders declare max resolution **`3840x2160`**, `blocks-per-second` max **`972,000`**, and `performance-point-3840x2160 = 24`.
- Theoretical macroblock math (16×16 macroblocks):
  - `1920x1080 @ 30 fps` = `8,160 * 30` = **`244,800` MB/s** (25.2% of `972,000`)
  - `1920x1080 @ 60 fps` = `8,160 * 60` = **`489,600` MB/s** (50.4% of `972,000`)
  - `2560x1440 @ 30 fps` = `14,400 * 30` = **`432,000` MB/s** (44.4% of `972,000`)
  - `3840x2160 @ 30 fps` = `32,400 * 30` = **`972,000` MB/s** (100.0% of `972,000` — zero headroom!)
  - `3840x2160 @ 60 fps` = **`1,944,000` MB/s** (200% — **impossible** on hardware encoder)

### B. Measured encoder frame rates (`configs/media_codecs_performance.xml`)
**Critical finding:** Real measured rates sit well below the theoretical macroblock limit:
- **AVC (`OMX.qcom.video.encoder.avc`) `1920x1080`:** **`40–40 fps`** (`1280x720`: `32–37 fps` measured!)
- **HEVC (`OMX.qcom.video.encoder.hevc`) `1920x1080`:** **`16–45 fps`**
- **HEVC `3840x2160`:** **`13–26 fps`**

*(Note: A single third-party aggregator site claimed SDM636 supports `4K@60fps`. That directly contradicts Qualcomm/GSMArena specs, the `972,000` MB/s codec limit, and `performance-point-3840x2160=24`. We reject the `4K@60` claim.)*

### C. Declared CamcorderProfiles (`configs/media_profiles_V1_0.xml`)
- **Camera 0 (rear main) & Camera 2:** `1080p @ 30 fps`, `2160p @ 30 fps` (42 Mbps).
- **Camera 1 (front main):** `1080p @ 30 fps`.
- **Standard `1080p @ 60 fps` profile:** **NOT PRESENT.**
- **Standard `2560x1440` (2K) profile:** **NOT PRESENT.**
- **High-speed (`ConstrainedHighSpeedCaptureSession`) profiles on Camera 0:** `720p @ 240 fps`, `1080p @ 120 fps` (42 Mbps).

### D. Community & review reports (unverified on Novamp OS)
- **GSMArena review:** Stock MIUI camera caps recording at `1080p @ 30 fps` (AVC ~16 Mbps, mono audio 96 kbps, gyro EIS); Open Camera can record `4K @ 30 fps` on stock hardware.
- **XDA GCam thread (`tulip`):** 4K@30 and slow-motion (120 fps more reliable than 240 fps) reported working; **`60 fps` video mode reported NOT working** on tested GCam ports.

## 3. Honest recording-mode verdict matrix

| Mode | Novamp priority | Macroblock math | `media_profiles` | Measured encoder perf | Status |
| --- | --- | --- | --- | --- | --- |
| **1080p @ 30 fps** | **Essential baseline** | 25.2% | Declared (cam0/1/2) | Within measured range | **Target baseline** (must validate on hardware) |
| **1080p @ 60 fps** | **Primary enhancement target** | 50.4% | **Absent** | **Exceeds measured AVC 40 fps & HEVC 45 fps** | **Unproven / likely HAL- or encoder-limited** (investigate only; do NOT promise!) |
| **1440p (2K) @ 30 fps** | Secondary investigation | 44.4% | **Absent** | Untested directly | **Unproven** (depends on Camera2 `StreamConfigurationMap` & encoder alignment) |
| **2160p (4K) @ 30 fps** | Optional investigation | 100.0% | Declared (cam0/2, 42 Mbps) | HEVC measured 13–26 fps | **Unproven / thermal & dropped-frame risk** |
| **2160p (4K) @ 60 fps** | Out of scope | **200%** | Absent | Impossible | **Unsupported hardware limit** |
| **720p@240 / 1080p@120 high-speed** | Exploratory | High-speed path | Declared (cam0) | Separate session path | **Unproven** (community reports 120 fps > 240 fps reliability) |

*(This exact encoder budget model is encoded in `rust/novamp-core/src/camera.rs` and surfaced via `novamp-diag --camera-profiles`.)*

## 4. Phase 3 on-device Camera2 probe checklist

Before enabling any mode above `1080p @ 30 fps` in **Novamp Camera**:

1. Capture `dumpsys media.camera` on a booted Android 13 build (`CONTROL_AE_AVAILABLE_TARGET_FPS_RANGES`, `SCALER_STREAM_CONFIGURATION_MAP`, `HIGH_SPEED_VIDEO_CONFIGURATIONS`, `INFO_SUPPORTED_HARDWARE_LEVEL`).
2. Benchmark sustained 10-minute **1080p @ 30 fps** encoding (dropped frames, thermal throttling, battery drain, audio sync).
3. Test whether **1080p @ 60 fps** is even exposed by `camera.sdm660.so`; if exposed, measure actual written frame timestamps in the MP4 container (never trust requested FPS!).
4. Check `2560x1440 @ 30 fps` stream negotiation via `MediaRecorder` / `MediaCodec` surface input.
5. Check `3840x2160 @ 30 fps` dropped frames, thermal rise, and file integrity.
6. Confirm exact EIS (`CONTROL_VIDEO_STABILIZATION_MODES` / gyro metadata) availability.
