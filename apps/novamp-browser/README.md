# Novamp Browser (`apps/novamp-browser/`)

> **Status:** Phase 2 architecture specification (implementation begins in Phase 3/4).

## Architecture split

- **UI / Framework layer (Kotlin/Java):** Uses Android 13's system `WebView` (`android.webkit.WebView`) rather than maintaining a multi-gigabyte Chromium fork — preserving storage, build time, and 4 GB RAM headroom.
- **Native helper (Rust, optional):** Pure-std URL sanitization, bookmark parsing, and lightweight host-blocklist matching (no background proxy daemon).

## Performance & battery principles

- Single active WebView surface when possible; reclaim off-screen tabs smoothly without spawning extra background processes.
- Hardware decoding delegated to SDM636 media codecs where supported.
- No telemetry, ad-tech SDKs, or background push polling.
- Explicit security note: WebView security updates depend on keeping Android System WebView up to date (especially important given AOSP 13 EOL `2025-12-01`).
