# novamp-os

**Novamp OS** is a lightweight custom Android operating system project based on **pure AOSP Android 13 (API 33)**, targeting the **Xiaomi Redmi Note 6 Pro (`tulip` / LineageOS `twolip`)**, **4 GB RAM / 64 GB storage**, ARM64, Qualcomm Snapdragon 636 (`SDM660` family), with selective **Rust** native components.

> **Project status — Phase 2 baseline; Phase 3 preparation ongoing on development branches**
>
> This repository contains a SHA-pinned pure AOSP 13 local manifest, pure-AOSP `novamp_tulip` product/board configuration drafts, kernel & vendor provenance documentation (1,141 entries, zero proprietary binaries), a safe blob extraction wrapper, deep SDM636 & camera hardware research, a draft read-only AIDL contract (`INovampDiagnostics`), architecture for **five Novamp-maintained apps**, a host-testable Rust workspace (`novamp-core`, `novamp-diag`), and CI validation.
>
> The intended user experience also includes Google Play Store, Drive, YouTube and Files by Google. These proprietary apps are tracked as a separate integration target and are not bundled in this public repository. See [Google app integration](docs/google-app-integration.md).
>
> **This repository does NOT yet contain a synced AOSP tree, extracted proprietary vendor blobs, a built/bootable ROM, or physical device test evidence.**

## Design principles

- **Pure AOSP Android 13:** Strictly `android-13.0.0_r75`; no Android 14+ components and no LineageOS product stack (`vendor/lineage`).
- **Selective safe Rust:** Do not rewrite Android in Rust; keep `novamp-core` (`#![forbid(unsafe_code)]`, std-only, MSRV `1.64.0`) and future `INovampDiagnostics` read-only and minimal.
- **No aggressive RAM killing:** Achieve smooth 4 GB RAM / low-battery operation by omission and lightweight apps — zero kernel VM hacks or process killers ([ADR-0007](docs/decisions/0007-4gb-ram-and-no-aggressive-ram-killer.md)).
- **No unauthorized proprietary binaries:** Never commit Qualcomm, Xiaomi, OEM or Google proprietary packages ([ADR-0006](docs/decisions/0006-proprietary-vendor-blobs-policy.md), [Google app integration](docs/google-app-integration.md)).
- **Hardware honesty:** Never claim unsupported camera modes or unexecuted builds work ([ADR-0008](docs/decisions/0008-camera-target-modes-and-validation-gate.md)).

## Verification boundaries

| Check | Status |
| --- | --- |
| Pinned AOSP 13 local manifest and device research | Phase 2 completed |
| Pure-AOSP `novamp_tulip` config, kernel spec & blob wrapper | Drafted (unbuilt) |
| Rust fmt / Clippy / unit tests / MSRV `1.64.0` / CLI smoke tests | CI-enforced on Phase 2 baseline |
| Full AOSP 13 sync & Soong compilation | **Not performed** |
| Bootable ROM / physical device flashing & hardware test | **Not performed** |
| Google app licensing, GMS integration and Play Protect certification | **Not obtained or verified** |

## Repository layout

```text
novamp-os/
├── .github/workflows/   # Lightweight repository and Rust CI
├── apps/                # Five Novamp app specs; Google apps documented separately
├── build/               # Pinned AOSP 13 manifest, build guide & validator
├── device/xiaomi/tulip/ # Pure-AOSP novamp_tulip product & BoardConfig drafts
├── docs/                # Compatibility, camera, Google-app and build documentation
├── kernel/xiaomi/tulip/ # Linux 4.19.325 spec & kernel caveats (no kernel source)
├── rust/                # Host-testable Rust workspace + Android.bp
├── system/              # novamp_system.mk, draft AIDL, init/sepolicy/RRO plans
└── vendor/xiaomi/tulip/ # Blob provenance & safe extraction wrapper
```

## Documentation index

- [Repository audit](docs/repository-audit.md)
- [Android 13 compatibility](docs/android-13-compatibility.md) & [build readiness](docs/android-13-build-readiness.md)
- [Reproducible build guide](build/env/novamp-build-guide.md)
- [Redmi Note 6 Pro overview](docs/device-compatibility-tulip.md) & [SDM636 deep dive](docs/sdm636-compatibility-deep-dive.md)
- [Camera hardware research](docs/camera-hardware-research.md)
- [Google app integration and licensing constraints](docs/google-app-integration.md)
- [Rust Binder & AIDL design](docs/rust-binder-aidl-design.md)
- [Architecture](docs/architecture.md) & [ADRs (0001–0008)](docs/decisions/README.md)
- [Phase 2 roadmap & blockers](docs/phase-2-roadmap.md)

## License

Original source code and documentation authored in this repository are licensed under the **Apache License, Version 2.0** (see [LICENSE](LICENSE)). External upstream projects referenced by documentation or manifests retain their own licenses. Proprietary vendor and Google binaries are not distributed here.
