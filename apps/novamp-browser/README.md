# Novamp Browser (`apps/novamp-browser/`)

- **Package / Soong target:** `org.novamp.browser` / `NovampBrowser` (`product_specific: true`, API 33)
- **Status:** Phase 3 integration contract (no empty stubs created)

## Implementation boundary

- **Kotlin/Java UI layer:** Uses Android System `WebView` (`android.webkit.WebView`) — no Chromium fork.
- **Native Rust helper (optional, Phase 5):** Pure-std URL sanitizer and static host-blocklist matcher exposed via thin JNI (no background proxy service).
- **Permissions:** `INTERNET` only (storage downloads delegated to SAF / `DownloadManager`).
- **MVP scope:** Tab list with inactive tab teardown, history/bookmarks in app-private storage, private/no-persist tab mode, hardware media decode delegated to SDM636 codecs.
- **Deferred / out of scope:** Sync cloud, extensions engine, built-in VPN, background push workers.
- **Security caveat:** Depends on keeping Android System WebView updated (AOSP 13 EOL `2025-12-01`).
