# Google Play Services (GMS) & Proprietary Google Apps Policy

Novamp OS is built as a **pure, GMS-independent AOSP Android 13 (`android-13.0.0_r75`)** ROM.

## Why Google apps are NOT bundled

The four proprietary Google apps of user interest — **Google Play Store**, **YouTube**, **Google Drive**, and **Files by Google** — are closed-source, trademarked, and licensed exclusively through Google Mobile Services (**GMS**) agreements and **CTS/GTS device certification**.

Novamp OS strictly enforces:
1. **No unauthorized APKs** committed to this repository or bundled into ROM images.
2. **No proprietary Google or OEM blobs** redistributed in Git.
3. **No Play Protect, SafetyNet, or Play Integrity bypasses**, spoofing, or fake build fingerprints.
4. **No hard dependency on Google Play Services** in any Novamp OS core component or in the **6 Novamp apps** (including **`Novamp Media Player`**, `org.novamp.media`).

## Per-app breakdown & independent alternatives

| Proprietary Google app | Redistribution status | GMS / Integrity note | Recommended GMS-free approach on Novamp OS |
| --- | --- | --- | --- |
| **Google Play Store** (`com.android.vending`) | Prohibited without Google OEM license | Requires GMS (`com.google.android.gms`) & CTS certification for normal operation | User-installed **F-Droid** or **direct vendor/developer APKs**; Novamp does not spoof Play Integrity. |
| **YouTube** (`com.google.android.youtube`) | Prohibited without Google OEM license | Official app requires Play Services for sign-in, push, and casting | Web playback inside **Novamp Browser** (`m.youtube.com` via System `WebView`) or user-chosen open-source clients. Requires **zero Play Services**. |
| **Google Drive** (`com.google.android.apps.docs`) | Prohibited without Google OEM license | Official app requires GMS account auth | Access via **Novamp Browser** (`drive.google.com`) or WebDAV/Nextcloud sync chosen by the user. |
| **Files by Google** (`com.google.android.apps.nbu.files`) | Prohibited without Google OEM license | Closed-source Google app (separate from Novamp scope) | Built-in AOSP **DocumentsUI / Files** (`com.android.documentsui`) + **SAF** integration inside Novamp Media Player. |

## Offline media & YouTube independence

- **Offline audio/video** (MP3, AAC, FLAC, WAV, H.264/AVC MP4, supported MKV) plays directly inside **`Novamp Media Player`** (`org.novamp.media`) using pinned Apache-2.0 **Media3 `1.1.1`** + platform `MediaCodec` — **zero Play Services, zero `INTERNET` permission**.
- **YouTube streaming** in the browser relies purely on Android System `WebView` + platform `MediaCodec` hardware decoders (`OMX.qcom.video.decoder.avc` / `vp9` / `hevc`). **No GMS needed.**

## Optional user-side GMS packages (external, unsupported)

Users who legally source an Android 13-compatible third-party GApps package or microG independently must understand:
- Novamp OS does **not** ship, link, or recommend bypassing Google Play Protect device certification.
- Uncertified custom ROMs may display an "Uncertified device" notice on Play Store unless the end user manually registers their own device ID through Google's official uncertified-device registration portal.
