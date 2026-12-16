# Media Hardware Validation Plan — Redmi Note 6 Pro (`tulip` / SDM636)

> **Status: UNVERIFIED ON PHYSICAL HARDWARE.** No physical Redmi Note 6 Pro (`tulip`) device or booted AOSP 13 image is available in this environment. All decoder entries below are sourced from pinned upstream **`LineageOS/android_device_xiaomi_sdm660-common` (`f90dd88e6ed00c18bad5dd75454f6756685cc318`)** `configs/media_codecs.xml` and `configs/media_codecs_performance.xml`.

## 1. Declared decoders (`media_codecs.xml` @ `f90dd88e`)

| Codec / OMX component | MIME type | Max size | Performance point (4K) | Notes |
| --- | --- | :---: | :---: | --- |
| `OMX.qcom.video.decoder.avc` | `video/avc` | `3840x2160` | `30` | Primary HW H.264/AVC decoder (also `.secure`) |
| `OMX.qcom.video.decoder.hevc` | `video/hevc` | `3840x2160` | `30` | HW H.265/HEVC decoder (also `.secure`) |
| `OMX.qcom.video.decoder.vp9` | `video/x-vnd.on2.vp9` | `3840x2160` | `30` | HW VP9 decoder (key for YouTube 1080p) |
| `OMX.qcom.video.decoder.vp8` | `video/x-vnd.on2.vp8` | `3840x2160` | `30` | HW VP8 decoder |
| `OMX.qcom.video.decoder.mpeg2` | `video/mpeg2` | `1920x1088` | — | HW MPEG-2 (also `.secure`) |
| `OMX.qcom.video.decoder.mpeg4` | `video/mp4v-es` | `1920x1088` | — | HW MPEG-4 Part 2 |
| `OMX.qcom.video.decoder.h263` | `video/3gpp` | `864x480` | — | HW H.263 |
| `OMX.qcom.video.decoder.vc1` | `video/x-ms-wmv` | `1920x1088` | — | HW VC-1 (also `.secure`) |
| `OMX.qcom.video.decoder.divx*` | `video/divx*` | `1920x1088` (`311`: `720x480`) | — | Legacy DivX profiles |
| `OMX.google.opus.decoder` | `audio/opus` | — | — | Software audio override |

> **Critical audio observation:** `sdm660-common/configs/media_codecs.xml` declares **NO Qualcomm hardware OMX decoder for AAC or MP3**. Standard AOSP Codec2 / Google software audio decoders (`media_codecs_google_audio.xml`) handle MP3, AAC, FLAC, and WAV unless vendor audio DSP offload activates via `audio.offload`.

## 2. Upstream reference FPS (`media_codecs_performance.xml`)

Reported from upstream `sdm660-common` (NOT yet re-measured on Novamp OS / `tulip`):

| Decoder | Resolution | Measured FPS range | Type |
| --- | :---: | :---: | :---: |
| `OMX.qcom.video.decoder.avc` | `1920x1088` | `88–88` | Hardware |
| `OMX.qcom.video.decoder.avc` | `1280x720` | `197–197` | Hardware |
| `c2.android.avc.decoder` | `1920x1080` | `5–10` | Software fallback |
| `OMX.google.h264.decoder` | `1920x1080` | `20–30` | Software fallback |
| `OMX.qcom.video.decoder.hevc` | `1920x1088` | `90–100` | Hardware |
| `OMX.qcom.video.decoder.hevc` | `3840x2160` | `30–40` | Hardware |
| `c2.android.hevc.decoder` | `1920x1080` | `8–16` | Software fallback |
| `OMX.qcom.video.decoder.vp9` | `1920x1080` | `170–190` | Hardware |
| `OMX.qcom.video.decoder.vp9` | `3840x2160` | `48–48` | Hardware |
| `OMX.qcom.video.decoder.vp8` | `1920x1080` | `199–199` | Hardware |

**Implication for Novamp Media Player:** `DefaultRenderersFactory.setEnableDecoderFallback(true)` strongly matters on SDM636 — hardware `OMX.qcom.video.decoder.avc` easily handles `1080p` (`88 fps` headroom), whereas falling back to `c2.android.avc.decoder` (`5–10 fps`) will visibly stutter on `1080p` video.

## 3. Container vs codec disclaimer

- **MP4** is a container, **never** a codec guarantee. A `.mp4` carrying H.264/AVC + AAC is expected to use HW video decode; a `.mp4` carrying AV1 or unsupported HEVC 10-bit profiles will drop to SW or display the explicit error banner.
- **MKV** support depends on the elementary audio/video codecs inside the Matroska container and available platform/Media3 decoders.

## 4. Phase 5 on-device validation checklist (ALL UNVERIFIED)

Once AOSP 13 boots on a real `tulip` unit:

1. **HW AVC/H.264 playback** — 720p30, 1080p30, 1080p60 MP4 samples; confirm active codec via `adb shell dumpsys media.player` / `logcat` (`OMX.qcom.video.decoder.avc`, not SW).
2. **HW VP9 / YouTube web playback** — 720p/1080p inside Novamp Browser (`WebView`); check dropped frames (`dumpsys SurfaceFlinger`).
3. **Audio decoders** — MP3, AAC (`.m4a`/`.aac`), FLAC (16/24-bit), WAV; test screen-off background playback, lock-screen controls, headphone unplug pause, Bluetooth A2DP.
4. **AV sync & seek accuracy** — 30-minute local `1080p30` MP4; measure drift and seek recovery.
5. **HW vs SW fallback** — intentionally unsupported profile sample; confirm graceful error banner without ANR/crash.
6. **Thermals, RAM & battery** — run `novamp-diag --thermal-dir /sys/class/thermal --stat /proc/stat` and `dumpsys meminfo org.novamp.media` before/during/after 30 minutes of `1080p30` playback.
