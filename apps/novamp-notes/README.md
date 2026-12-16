# Novamp Notes (`apps/novamp-notes/`)

- **Package / Soong target:** `org.novamp.notes` / `NovampNotes` (`product_specific: true`, API 33)
- **Status:** Phase 3 integration contract (no empty stubs created)

## Implementation boundary

- **Kotlin/Java UI layer:** Offline-first plain-text / Markdown editor using app-private files + user-initiated SAF import/export.
- **Native Rust helper (optional):** Deterministic Markdown parser and atomic write-rename helper (no custom crypto; audited library required before adding encryption).
- **Permissions:** Zero runtime permissions by default (no `INTERNET` needed in offline MVP!).
- **MVP scope:** Fast cold start, folder/tag list, full-text search on demand, export `.md`/`.txt`.
- **Deferred / out of scope:** Cloud sync, rich collaborative editing, background reminder daemon.
