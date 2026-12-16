# Dependencies & Licenses — Novamp Media Player

All dependencies are pinned explicitly to API 33-compatible releases verified against `androidx/media` tag **`1.1.1`** (`compileSdkVersion = 33`). **Media3 `1.2.1+` is intentionally excluded** because it bumps `compileSdkVersion` to `34` (Android 14+).

| Dependency | Version | Scope | License | Purpose |
| --- | :---: | :---: | --- | --- |
| `androidx.media3:media3-common` | `1.1.1` | runtime | Apache-2.0 | Media items, playback state, metadata |
| `androidx.media3:media3-exoplayer` | `1.1.1` | runtime | Apache-2.0 | Playback engine + `DefaultRenderersFactory` |
| `androidx.media3:media3-session` | `1.1.1` | runtime | Apache-2.0 | `MediaSessionService`, notification/lock-screen controls |
| `androidx.media3:media3-ui` | `1.1.1` | runtime | Apache-2.0 | `PlayerView` video surface & controls |
| `androidx.core:core-ktx` | `1.8.0` | runtime | Apache-2.0 | AndroidX core Kotlin extensions (API 33-safe) |
| `androidx.appcompat:appcompat` | `1.6.1` | runtime | Apache-2.0 | `AppCompatActivity`, compatibility helpers |
| `androidx.constraintlayout:constraintlayout` | `2.1.4` | runtime | Apache-2.0 | Flat XML layouts |
| `androidx.recyclerview:recyclerview` | `1.3.0` | runtime | Apache-2.0 | Library, playlist, and queue lists |
| `com.google.android.material:material` | `1.8.0` | runtime | Apache-2.0 | Dark Material tabs, buttons, dialogs |
| `junit:junit` | `4.13.2` | test | EPL-1.0 | JVM unit tests (not shipped in APK) |

## Explicit exclusions

- **Zero** `com.google.android.gms:*` (Google Play Services) dependencies.
- **Zero** `com.google.firebase:*`, crash reporters, analytics, or ad SDKs.
- **Zero** proprietary codecs, FFmpeg GPL binaries, or bundled APKs.
- **Zero** Android 14 / API 34+ dependencies.
- **Zero** `INTERNET` permission in `AndroidManifest.xml`.
