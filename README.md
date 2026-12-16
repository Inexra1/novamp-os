# novamp-os

**Novamp OS** is a lightweight custom Android operating system project based on **pure AOSP Android 13 (API 33)**, targeting the **Xiaomi Redmi Note 6 Pro (`tulip` / LineageOS `twolip`)**, **4 GB RAM / 64 GB eMMC 5.1 storage**, ARM64, Qualcomm Snapdragon 636 (`SDM660` family), with selective **Rust** native components.

> **Project status — Phase 3 (Build System Integration & Pre-Build Validation)**
>
> All source-level pre-build integration checks are aligned with pure AOSP `android-13.0.0_r75`: SHA-pinned local manifest, `sdm660_pure_aosp.mk`, stripped pure-AOSP VINTF manifest, DTS-verified `TARGET_SCREEN_HEIGHT := 2280`, pre-build patches (`0001`/`0002`), blob provenance + `--verify-only` extraction wrapper, `rust/novamp-core` + `novamp-diag` (`--stat`, `--thermal-dir`) + Soong-only `novamp-diagd` draft, enforcing SELinux draft, camera scope excluding 4K (`720p30` fallback, `1080p30` baseline, gated `1080p60`/`1440p30`), **`Novamp Media Player` Kotlin MVP (`apps/novamp-media/`, Media3 `1.1.1`, API 33, zero GMS)**, GMS policy doc, media HW validation plan, `check_aosp_tree.py`, and CI validation.
>
> **It does NOT yet contain a synced AOSP tree, extracted proprietary vendor blobs, a built/bootable ROM, or physical device test evidence.**

## Design principles

- **Pure AOSP Android 13:** Strictly `android-13.0.0_r75`; no Android 14+ components and no LineageOS product stack (`vendor/lineage`).
- **Selective safe Rust:** Do not rewrite Android in Rust; keep `novamp-core` (`#![forbid(unsafe_code)]`, std-only, MSRV `1.64.0`) and future `INovampDiagnostics` read-only and minimal.
- **No aggressive RAM killing:** Achieve smooth 4 GB RAM / low-battery operation by omission and lightweight apps — zero kernel VM hacks or process killers ([ADR-0007](docs/decisions/0007-4gb-ram-and-no-aggressive-ram-killer.md)).
- **No unauthorized proprietary binaries:** Never commit Qualcomm, Xiaomi, or OEM blobs ([ADR-0006](docs/decisions/0006-proprietary-vendor-blobs-policy.md)).
- **Honest camera scope:** `1080p30` required baseline, `1080p60` enhancement target (unproven), `1440p30` optional, `720p30` fallback; **4K explicitly excluded** ([ADR-0008](docs/decisions/0008-camera-target-modes-and-validation-gate.md)).

## Verification boundaries (Phase 3)

| Check | Status |
| --- | --- |
| Pinned AOSP 13 local manifest (40-char SHAs verified `2026-12-16`) | Completed |
| Pure-AOSP `novamp_tulip` config, `2280` DTS proof, `mmcblk0`/`tulip` patches | Source-audited (unbuilt) |
| Blob provenance & `extract-blobs.sh --verify-only` | Script-ready (no dump/phone) |
| Pre-build tree validator (`build/scripts/check_aosp_tree.py`) | Self-test passing |
| Rust fmt / Clippy / unit tests / MSRV `1.64.0` / CLI smoke tests | CI-enforced (`.github/workflows/ci.yml`) |
| Soong (`Android.bp`), `aidl`, Kati (`*.mk`), VINTF (`check-vintf-all`) | **Not run** (no AOSP host) |
| Bootable ROM / physical device flashing & hardware test | **Not performed** |

## Repository layout

```text
novamp-os/
├── .github/workflows/   # Lightweight CI (policy/validator + Rust quality + MSRV 1.64)
├── apps/                # 6 scoped apps: Browser, Camera, Settings, Monitor, Notes, Media Player (MVP)
│                        # (Novamp Files and Novamp Music are EXCLUDED)
├── build/               # Pinned AOSP 13 manifest, build guide, validate_repo & check_aosp_tree
├── device/xiaomi/tulip/ # Pure-AOSP novamp_tulip config & pre-build upstream patches
├── docs/                # Research, AIDL design, build readiness & ADRs (0001–0008)
├── kernel/xiaomi/tulip/ # Pinned Linux 4.19.325 spec & defconfig/DTS findings
├── rust/                # Shared Android.bp namespace + novamp-core & novamp-diag
├── system/              # novamp_system.mk, draft AIDL contract, init/sepolicy/RRO plans
└── vendor/xiaomi/tulip/ # Corrected 1,141-entry provenance & extract-blobs.sh wrapper
```

## Documentation index

- [Build readiness assessment (incl. corrected Phase 2 counts)](docs/android-13-build-readiness.md)
- [Reproducible build guide](build/env/novamp-build-guide.md)
- [SDM636 compatibility deep dive](docs/sdm636-compatibility-deep-dive.md) & [device overview](docs/device-compatibility-tulip.md)
- [Camera hardware research](docs/camera-hardware-research.md)
- [Rust Binder & AIDL design](docs/rust-binder-aidl-design.md)
- [Architecture](docs/architecture.md) & [ADRs (0001–0008)](docs/decisions/README.md)
- [Pre-build upstream patches](device/xiaomi/tulip/patches/README.md)

## License

Original source code and documentation authored in this repository are licensed under the **Apache License, Version 2.0** (see [LICENSE](LICENSE)). External upstream projects referenced by documentation or manifests retain their own licenses. Proprietary vendor binaries are not distributed here.
