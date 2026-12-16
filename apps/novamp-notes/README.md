# Novamp Notes (`apps/novamp-notes/`)

> **Status:** Phase 2 architecture specification (implementation begins in Phase 3/4).

## Architecture split

- **UI / Framework layer (Kotlin/Java):** Fast, offline-first plain-text / Markdown editor using app-private storage + explicit user-triggered export via Storage Access Framework.
- **Native helper (Rust, optional):** Deterministic Markdown AST/parser, safe atomic file writes, and optional local encryption helper (no custom crypto primitives — only audited libraries approved before implementation).

## Performance & battery principles

- Instant cold start target; zero background sync daemon, zero cloud lock-in, zero analytics.
- Minimal memory overhead suitable for rapid app switching on 4 GB RAM.
