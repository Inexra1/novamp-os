# Camera Hardware Research — Xiaomi Redmi Note 6 Pro (`tulip`)

> **Core honesty rule:** No camera recording mode is claimed to work on Novamp OS until tested on a physical Redmi Note 6 Pro running an Android 13 build. Every claim below separates **verified upstream XML/DTS/blob metadata**, **published specs/community reports**, and **unproven targets**.

## 1. Novamp Camera Phase 3 scope (ADR-0008 updated)

| Mode | Novamp priority | Planned? | Macroblock math | `media_profiles` | Measured encoder perf (`media_codecs_performance.xml`) | Status |
| --- | --- | :---: | ---: | --- | --- | --- |
| **1080p @ 30 fps** | **Required baseline** | Yes | 25.2% (`244,800`) | Declared (`cam0/1/2/3`) | AVC `40–40 fps`; HEVC `16–45 fps` | **Target baseline** (untested on device) |
| **1080p @ 60 fps** | **Enhancement target** | Yes (gated) | 50.4% (`489,600`) | **Absent** | **Exceeds** measured AVC `40` & HEVC `45` fps | **Unproven** (likely HAL/encoder-limited; do NOT promise!) |
| **1440p (2K) @ 30 fps** | **Optional** | Yes (gated) | 44.4% (`432,000`) | **Absent** | Not directly listed | **Unproven** (enable only if genuinely supported) |
| **720p @ 30 fps** | **Fallback** | Yes | 11.1% (`108,000`) | Declared (`cam0/1/2/3`, 14 Mbps) | AVC `32–37 fps` | **Target fallback** (untested on device) |
| **4K (`2160p`)** | **Explicitly excluded** | **NO** | 100% (`@30`) / 200% (`@60`) | `2160p@30` declared in XML only | HEVC `13–26 fps` | **Excluded from Novamp Camera planned modes** |

**Strict prohibition:** Never fake frame rates, duplicate frames, or upscale lower-resolution video while labeling it native `1080p60` or `1440p30`.

## 2. Verified sensor hardware (cross-checked in kernel DTS & blob lists)

Confirmed directly in `LineageOS/android_kernel_xiaomi_sdm660 @ 365e6cb` (`tulip-camera-sensor-mtp.dtsi`) and `twolip/proprietary-files.txt @ 5b0a7602` (570 of 646 device blobs are camera-related):

| Position | Sensor module(s) | Kernel DTS EEPROM node(s) | Notes |
| --- | --- | --- | --- |
| Rear main | **Samsung `S5K2L7`** (12 MP, f/1.9, DP-PDAF) + **`AK7374`** actuator | `tulip_s5k2l7_ofilm_i`, `tulip_s5k2l7_qtech_ii` | Multi-source Ofilm/QTech |
| Rear depth | **Samsung `S5K5E8`** (5 MP) | `tulip_s5k5e8_ofilm_i` | Secondary rear |
| Front main | **Samsung `S5K3T1`** (20 MP, f/2.0) | `tulip_s5k3T1_sunny_i` | `twolip/properties.mk` also uses `imx376_{ofilm,sunny}` tuning property names — verify on device |
| Front depth | **OmniVision `OV02A10`** (2 MP) | `tulip_ov02a10_ofilm_ii`, `tulip_ov02a10_sunny_i` | Multi-source Ofilm/Sunny |

- **HAL shim:** `twolip/extract-files.sh` adds `libcamera_sdm660_shim.so` (`sdm660-common/libshims/camera_sdm660_shim.cpp`) to `vendor/lib/hw/camera.sdm660.so`.
- **Vendor flags (`twolip/properties.mk` / `init.device.rc`):** `persist.vendor.camera.HAL3.enabled=1`, `persist.vendor.camera.preview.ubwc=0`, `persist.vendor.camera.expose.aux=1`, `persist.camera.gyro.disable=0`.
- **Encoder flags (`sdm660-common/vendor.prop`):** `vendor.vidc.enc.disable_bframes=1`, `vendor.vidc.enc.disable.pq=true`.
- **High-speed profiles noted for reference:** `media_profiles_V1_0.xml` includes `cam0` `highspeed720p` (`240 fps`) and `highspeed1080p` (`120 fps`, 42 Mbps); those use `ConstrainedHighSpeedCaptureSession`, separate from standard `1080p60` video recording.

## 3. Hardware encoder ceiling (factual reference)

- `media_codecs.xml` hardware AVC and HEVC encoders declare max `3840x2160` and `blocks-per-second` max **`972,000`**.
- `media_codecs_performance.xml` measured rates: AVC `720p` `32–37 fps`, AVC `1080p` `40–40 fps`, HEVC `1080p` `16–45 fps` (HEVC `2160p` `13–26 fps` — noted factually as why 4K is poor headroom, even though 4K is excluded from Novamp Camera).
- GSMArena stock review reports stock camera caps at `1080p@30` (AVC ~16 Mbps, gyro EIS); XDA `tulip` GCam thread reports `60 fps` mode did not work.

## 4. Required physical-device validation tests (Phase 4+)

1. Run `dumpsys media.camera` on booted Android 13 build; record `INFO_SUPPORTED_HARDWARE_LEVEL`, `SCALER_STREAM_CONFIGURATION_MAP`, `CONTROL_AE_AVAILABLE_TARGET_FPS_RANGES`, and `CONTROL_VIDEO_STABILIZATION_MODES`.
2. **Baseline (`1080p30`) & fallback (`720p30`):** Record 10-minute sustained clips on rear and front cameras; verify audio/video sync, actual MP4 frame count & timestamps (`ffprobe`), thermal rise, and dropped-frame count.
3. **Enhancement target (`1080p60`):** Only enable if Camera2 advertises a native `60 fps` range on `1920x1080` **and** `ffprobe` confirms genuine ~60 unique frames/s without duplication, stutter, or encoder fallback.
4. **Optional (`1440p30`):** Only enable if `2560x1440` appears in `StreamConfigurationMap` and hardware `MediaCodec` accepts `2560x1440 @ 30 fps` cleanly with sustained frame delivery.
5. Verify EIS/gyro metadata behavior (`persist.camera.gyro.disable=0`) and rear/front sensor switching.
6. Keep `4K` (`2160p`) hidden/disabled regardless of `media_profiles` entries per ADR-0008.
