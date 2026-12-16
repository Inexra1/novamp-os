# Novamp Files (`apps/novamp-files/`)

- **Package / Soong target:** `org.novamp.files` / `NovampFiles` (`product_specific: true`, API 33)
- **Status:** Phase 3 integration contract (no empty stubs created)

## Implementation boundary

- **Kotlin/Java UI layer:** Built on Android 13 Storage Access Framework (`ACTION_OPEN_DOCUMENT_TREE`) / scoped storage — no default `MANAGE_EXTERNAL_STORAGE`.
- **Native Rust helper (optional):** Streaming SHA-256 checksums, bounded-buffer copies, and safe archive listing for 64 GB eMMC 5.1 storage.
- **MVP scope:** Local browse/search-on-demand, copy/move/rename/delete, checksum viewer, simple media/text intent handoff.
- **Deferred / out of scope:** Background file indexing daemon, cloud storage SDKs, root file-manager mode.
