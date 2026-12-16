# Novamp Media Player (`org.novamp.media`)

Native Kotlin Android 13 (**API 33**) offline media player for Novamp OS, built on pinned **AndroidX Media3 `1.1.1`** (Apache-2.0) and platform `MediaCodec`. Replaces the earlier Phase 1–3 `Novamp Files` slot; **both `Novamp Files` and `Novamp Music` remain excluded**.

> **Honesty / Status:** Implemented as a working Kotlin MVP with Gradle KTS build files and JUnit 4 unit tests (compiled on GitHub Actions `ubuntu-latest` with JDK 17 + Android API 33 + Gradle 8.2). **NOT** yet compiled by AOSP Soong (`Android.bp` requires Media3 1.1.1 prebuilts in the AOSP tree) and **NOT** yet tested on physical Redmi Note 6 Pro (`tulip`) hardware.

## Format support (container ≠ codec)

- **Audio:** MP3, AAC (`.m4a`/`.aac`), FLAC, WAV (via platform / Media3 decoders).
- **Video:** MP4 (**container only — H.264/AVC recommended**; actual playback depends on the video/audio codecs inside the file and never guarantees universal MP4 compatibility), MKV (where supported by platform/Media3 decoders).
- Playback configures `DefaultRenderersFactory.setEnableDecoderFallback(true)` so **hardware decoding is preferred** with safe software fallback if a hardware codec rejects a stream.

## MVP features

- On-demand `MediaStore` scan (**no background polling crawler**, **no file duplication**).
- Separate **Home** (Recently Played + Playlists), **Music**, **Videos**, **Playlists**, and **Queue** tabs.
- Play / pause / seek / stop / previous / next, background audio via `MediaSessionService`, notification & lock-screen controls, headphone-unplug auto-pause.
- Resume position persistence (`SharedPreferences`), recently played history (bounded), basic user playlists (create, add, remove, rename, delete).
- Full-screen landscape video playback with playback speed controls (`0.5x`–`2.0x`), vertical brightness/volume drag gestures **plus accessible +/- buttons**, and clear error banners.
- Storage Access Framework (`OpenDocument`) playback without broad storage access.
- **Zero** `INTERNET` permission, **zero** Google Play Services / GMS, **zero** analytics, **zero** bundled APKs.

## Build & test (standalone Gradle)

```bash
gradle -p apps/novamp-media --no-daemon testDebugUnitTest assembleDebug
```

See [DEPENDENCIES.md](DEPENDENCIES.md) for every pinned library and license.

## Alternative AOSP integration (if Media3 `1.1.1` Soong prebuilts are absent)

Build the signed APK independently via Gradle on the build host (**never** commit APKs to Git), then replace `Android.bp` locally with an `android_app_import` module (`name: "NovampMedia"`, `apk: "prebuilt/NovampMedia.apk"`, `presigned: true`, `product_specific: true`).
