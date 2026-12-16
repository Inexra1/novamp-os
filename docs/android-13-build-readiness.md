# Android 13 Build Readiness Assessment (End of Phase 3)

> **Honest status: PRE-BUILD SOURCE PREP COMPLETE — NOT YET COMPILED OR BOOT-TESTED.** No `repo sync`, `soong_ui`/`m` compilation, vendor blob extraction, kernel build, or physical device test has occurred.

## 1. Correction of Phase 2 Git file counts (verified via `git diff --name-status a671dff..232ea6e`)

The Phase 2 written report listed `31 created, 13 modified`. The verified Git diff between Phase 1 (`a671dff`) and Phase 2 (`232ea6e`) is:

- **Created (`A`):** **29** files
- **Modified (`M`):** **15** files
- **Removed (`D`):** **0** files
- **Total:** **44 files changed** (`+1,924 / −237` lines)

## 2. Phase 3 readiness scorecard

| Workstream | Status | Evidence / remaining gap |
| --- | --- | --- |
| AOSP 13 base tag (`android-13.0.0_r75`) | **Ready** | Strictly Android 13; EOL `2025-12-01` documented |
| Local manifest (`novamp-aosp13-tulip.xml`) | **Ready (SHA-pinned)** | All active repos pinned to 40-char SHAs; `TheMuppets` commented out |
| Pure-AOSP `novamp_tulip` config | **Source-audited** | Decoupled from `twolip/device.mk`; `TARGET_SCREEN_HEIGHT := 2280` DTS-proven; `BoardConfig.mk` include order fixed; pre-build patches ready for `mmcblk0` & `TARGET_DEVICE=tulip` |
| LineageOS stripping (`sdm660_pure_aosp.mk`) | **Pending sync** | Checklist in `device/xiaomi/tulip/patches/README.md` (`XiaomiDoze`, `IFAAService`, `livedisplay`, `trust`, `overlay-lineage`, `ANT+`, `FM2`) |
| Rust workspace + `rust/Android.bp` | **CI-verified (Cargo)** | Shared `soong_namespace {}` added; `#![forbid(unsafe_code)]`; MSRV `1.64.0`; **NOT** tested under `soong_ui` |
| AIDL (`INovampDiagnostics`) | **Syntax-checked draft** | `org.novamp.diagnostics-rust` (`unstable: true`) corrected; **NOT** compiled with `aidl` / Soong |
| Camera policy (`720p30`/`1080p30`/`1080p60`/`1440p30`, **no 4K**) | **Aligned & unit-tested** | Updated across `camera.rs`, `novamp-diag`, `apps/novamp-camera`, docs & ADR-0008 |
| Proprietary blobs (1,141 entries) | **Blocked (no dump/phone)** | Provenance & `blob_fixup()` paths corrected; `--verify-only` added; zero blobs committed |
| VINTF & Keymaster (`@3.0` service vs `@4.0.vendor` lib) | **Blocked (needs check)** | Root-level `manifest.xml` paths fixed; requires `readelf` + `m check-vintf-all` |
| Pre-build tree validator (`check_aosp_tree.py`) | **Ready (`--self-test` OK)** | Validates synced tree for `tulip` filter, `sda`, Lineage leftovers, blobs, Keymaster |
| Build host & physical `tulip` device | **Blocked (unavailable)** | Free GitHub runners (~14 GB free SSD) cannot build AOSP 13 |

## 3. What CANNOT be tested in the Phase 3 sandbox

The sandbox lacks `repo`, `soong_ui`, `bpfmt`, `aidl`, `javac`, `kotlinc`, `gradle`, `rustc`, `cargo`, `clang`, `adb`, and any AOSP checkout or proprietary dump. Consequently:

- `Android.bp` files are **NOT** Soong-build-tested (only structural delimiter/module/name checks).
- `INovampDiagnostics.aidl` is **NOT** `aidl`-compiler-tested.
- Rust crates are verified by **GitHub Actions** (`cargo fmt`, `clippy`, `test`, `doc`, `rustc 1.64.0`), **NOT** by AOSP Soong.
- Product makefiles (`*.mk`) are **NOT** Kati-evaluated.
- No ROM, boot image, or camera mode is verified on hardware.
