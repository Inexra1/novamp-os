# novamp-os

**Novamp OS** is a custom Android operating system project based on **pure AOSP Android 13 (API 33)**, targeting the **Xiaomi Redmi Note 6 Pro (`tulip` / LineageOS `twolip`)**, ARM64, Qualcomm Snapdragon 636 (`SDM660` family), with **Rust** used for custom native services and diagnostics components.

> **Project status — Phase 1 (Foundation & Audit)**
>
> This repository currently provides verified compatibility research, architecture documentation, architecture decision records (ADRs), a draft AOSP local manifest template, a host-testable Rust foundation workspace (`novamp-core`, `novamp-diag`), and lightweight CI validation.
>
> **It does NOT yet contain a synced AOSP tree, vendor blobs, a buildable/bootable ROM, or hardware test evidence.**

## Design principles

- **Preserve AOSP compatibility:** Do not rewrite Android in Rust; build custom native components in Rust where memory safety and clean boundaries add value, using Soong (`Android.bp`) and AIDL Rust bindings.
- **No unauthorized proprietary binaries:** Do not commit copyrighted Qualcomm, Xiaomi, or OEM vendor blobs to this repository.
- **Verified facts over assumptions:** Clearly separate verified upstream state, community reports, and untested assumptions.
- **Reproducible, free tooling:** Prefer open-source tools, pinned manifests/tags, and GitHub Actions for lightweight CI.

## Target hardware summary

| Property | Value |
| --- | --- |
| Device | Xiaomi Redmi Note 6 Pro |
| Codename | `tulip` (upstream LineageOS uses `twolip` to avoid colliding with ZTE Axon 7 Mini) |
| Architecture | ARM64 (`arm64-v8a` with `armeabi-v7a` secondary ABI) |
| SoC | Qualcomm Snapdragon 636 (`SDM660` platform family) |
| Base OS target | Pure AOSP Android 13 (`android-13.0.0_r75` / `TQ3A.230901.001` recommended; see ADR-0001) |
| Primary custom language | Rust (edition 2021, MSRV `1.64.0` to match AOSP 13 `prebuilts/rust`) |

## Phase 1 verification boundaries

| Check | Status |
| --- | --- |
| Repository audit & compatibility research | Completed — see `docs/` |
| Rust formatting / Clippy / unit tests / MSRV 1.64 | Configured in `.github/workflows/ci.yml` |
| Docs / structure / XML / blob-guard validation | Configured in `build/scripts/validate_repo.py` |
| Full AOSP Android 13 compilation | **Not performed** (Phase 2+) |
| Soong (`Android.bp`) evaluation inside AOSP | **Not performed** (Phase 2+) |
| Bootable ROM / recovery image | **Not produced** |
| Physical device flashing & hardware testing | **Not performed** |

## Repository layout

```text
novamp-os/
├── .github/workflows/   # Lightweight CI (Rust checks + repo/docs/blob-guard validation)
├── build/               # Draft AOSP local manifest template & validation scripts
├── device/xiaomi/tulip/ # Device integration notes & porting checklist (no vendored tree yet)
├── docs/                # Audit, Android 13 & device research, architecture, ADRs, roadmap
├── kernel/xiaomi/tulip/ # Kernel provenance & selection notes (no vendored kernel source yet)
├── rust/                # Host-testable Rust workspace (novamp-core, novamp-diag) + Android.bp
├── system/              # Planned system_ext/product integration notes (init, SELinux, RRO)
└── vendor/xiaomi/tulip/ # Vendor blob policy & provenance notes (no proprietary blobs stored)
```

## Documentation index

- [Repository audit](docs/repository-audit.md)
- [Android 13 compatibility research](docs/android-13-compatibility.md)
- [Redmi Note 6 Pro (`tulip`/`twolip`) compatibility](docs/device-compatibility-tulip.md)
- [Architecture](docs/architecture.md)
- [Architecture Decision Records (ADRs)](docs/decisions/README.md)
- [Phase 2 roadmap & blockers](docs/phase-2-roadmap.md)

## License

Original source code and documentation authored in this repository are licensed under the **Apache License, Version 2.0** (see [LICENSE](LICENSE)), matching AOSP conventions. External upstream projects referenced by documentation or manifests retain their own licenses. Proprietary vendor binaries are not distributed here.
