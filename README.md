# novamp-os

**Novamp OS** is a lightweight custom Android operating system project based on **pure AOSP Android 13 (API 33)**, targeting the **Xiaomi Redmi Note 6 Pro (`tulip` / LineageOS `twolip`)**, **4 GB RAM / 64 GB storage**, ARM64, Qualcomm Snapdragon 636 (`SDM660` family), with selective **Rust** native components.

> **Project status — Phase 2 (Device Integration & Android 13 Preparation)**
>
> This repository contains a SHA-pinned pure AOSP 13 local manifest, pure-AOSP `novamp_tulip` product/board configuration drafts, kernel & vendor provenance documentation (1,141 entries, zero proprietary binaries), a safe blob extraction wrapper, deep SDM636 & camera hardware research, a draft read-only AIDL contract (`INovampDiagnostics`), architectural specs for the **6 scoped Novamp apps** (no Novamp Music), a host-testable Rust workspace (`novamp-core` incl. `camera` budget model, `novamp-diag`), and CI validation.
>
> **It does NOT yet contain a synced AOSP tree, extracted proprietary vendor blobs, a built/bootable ROM, or physical device test evidence.**

## Design principles

- **Pure AOSP Android 13:** Strictly `android-13.0.0_r75`; no Android 14+ components and no LineageOS product stack (`vendor/lineage`).
- **Selective safe Rust:** Do not rewrite Android in Rust; keep `novamp-core` (`#![forbid(unsafe_code)]`, std-only, MSRV `1.64.0`) and future `INovampDiagnostics` read-only and minimal.
- **No aggressive RAM killing:** Achieve smooth 4 GB RAM / low-battery operation by omission and lightweight apps — zero kernel VM hacks or process killers ([ADR-0007](docs/decisions/0007-4gb-ram-and-no-aggressive-ram-killer.md)).
- **No unauthorized proprietary binaries:** Never commit Qualcomm, Xiaomi, or OEM blobs ([ADR-0006](docs/decisions/0006-proprietary-vendor-blobs-policy.md)).
- **Hardware honesty:** Never claim unsupported camera modes or unexecuted builds work ([ADR-0008](docs/decisions/0008-camera-target-modes-and-validation-gate.md)).

## Verification boundaries (Phase 2)

| Check | Status |
| --- | --- |
| Pinned AOSP 13 local manifest (40-char SHAs verified `2026-12-16`) | Completed |
| SDM636 subsystem, VINTF, SELinux & camera hardware research | Completed |
| Pure-AOSP `novamp_tulip` config, kernel spec & blob wrapper | Drafted (unbuilt) |
| Rust fmt / Clippy / unit tests / MSRV `1.64.0` / CLI smoke tests | CI-enforced (`.github/workflows/ci.yml`) |
| Full AOSP 13 sync & Soong compilation | **Not performed** (Phase 3; host & blobs required) |
| Bootable ROM / physical device flashing & hardware test | **Not performed** |

## Repository layout

```text
novamp-os/
├── .github/workflows/   # Lightweight CI (repo/policy checks + Rust quality + MSRV 1.64)
├── apps/                # 6 Novamp app specs: Browser, Files, Camera, Settings, Monitor, Notes
├── build/               # Pinned AOSP 13 manifest, reproducible build guide & validator
├── device/xiaomi/tulip/ # Pure-AOSP novamp_tulip product & BoardConfig drafts
├── docs/                # Audit, SDM636/camera research, AIDL design, readiness & ADRs
├── kernel/xiaomi/tulip/ # Pinned Linux 4.19.325 spec & kernel caveats (no kernel source)
├── rust/                # Host-testable Rust workspace (novamp-core, novamp-diag) + Android.bp
├── system/              # novamp_system.mk, draft AIDL contract, init/sepolicy/RRO plans
└── vendor/xiaomi/tulip/ # 1,141-entry blob provenance & safe extract-blobs.sh wrapper
```

## Documentation index

- [Repository audit](docs/repository-audit.md)
- [Android 13 compatibility](docs/android-13-compatibility.md) & [build readiness assessment](docs/android-13-build-readiness.md)
- [Reproducible build guide](build/env/novamp-build-guide.md)
- [Redmi Note 6 Pro (`tulip`) overview](docs/device-compatibility-tulip.md) & [SDM636 deep dive](docs/sdm636-compatibility-deep-dive.md)
- [Camera hardware research](docs/camera-hardware-research.md)
- [Rust Binder & AIDL design](docs/rust-binder-aidl-design.md)
- [Architecture](docs/architecture.md) & [ADRs (0001–0008)](docs/decisions/README.md)
- [Phase 2 roadmap & blockers](docs/phase-2-roadmap.md)

## License

Original source code and documentation authored in this repository are licensed under the **Apache License, Version 2.0** (see [LICENSE](LICENSE)). External upstream projects referenced by documentation or manifests retain their own licenses. Proprietary vendor binaries are not distributed here.
