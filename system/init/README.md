# `system/init/` — Init Service Plan (Phase 3)

No background Novamp daemon exists in Phase 2 (`novamp-diag` runs on demand as a CLI).

When a Binder service backing `INovampDiagnostics` is introduced in Phase 3, its `.rc` file must follow these invariants:

- Run under `user system` and `group system readproc` (never `root`).
- Avoid boot-time loops or polling timers; respond on demand to Binder calls.
- Never write to `/proc/sys/vm/*`, `/sys/module/lowmemorykiller/*`, or CPU governor tunables.
- Stay disabled or `oneshot`/lazy if unused so idle RAM footprint on 4 GB `tulip` stays minimal.
