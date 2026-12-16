# Novamp Files (`apps/novamp-files/`)

> **Status:** Phase 2 architecture specification (implementation begins in Phase 3/4).

## Architecture split

- **UI / Framework layer (Kotlin/Java):** Built on Android 13 Storage Access Framework (`SAF`) / scoped storage permissions — no unnecessary `MANAGE_EXTERNAL_STORAGE` default unless explicitly chosen by the user.
- **Native helper (Rust, optional):** Streaming SHA-256/checksum verification, safe archive inspection, and bounded-memory directory sorting for large folders on 64 GB eMMC 5.1 storage.

## Performance & battery principles

- On-demand directory listing only — zero background indexing daemon or periodic wake locks.
- Stream file copies using bounded buffers to avoid heap spikes on 4 GB RAM.
