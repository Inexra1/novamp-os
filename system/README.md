# `system/` — Pure AOSP System Layer

Houses Novamp OS's lightweight Android 13 system-side integration (strictly `system` / `system_ext`, never breaking Treble vendor boundaries or modifying kernel memory / `lmkd`):

- `novamp_system.mk` — Minimal pure-AOSP product snippet setting `ro.novamp.*` identifiers and registering Soong namespaces.
- `aidl/` — Draft read-only Binder/AIDL contract (`INovampDiagnostics`) designed for future Rust (`libbinder_rs`) + Kotlin/Java IPC.
- `init/README.md` — Planned `init` `.rc` contract for unprivileged, on-demand services (`user system`, zero root daemons).
- `sepolicy/README.md` — Enforcing-mode SELinux plan for future Novamp domains.
- `overlays/README.md` — Non-invasive Runtime Resource Overlay (RRO) strategy instead of deep AOSP forks.
