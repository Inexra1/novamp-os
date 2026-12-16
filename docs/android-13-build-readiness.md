# Android 13 Build Readiness Assessment (End of Phase 4)

> **Honest status: PRE-BUILD SOURCE PREP & STANDALONE MEDIA PLAYER MVP COMPLETE — NOT YET AOSP-COMPILED OR BOOT-TESTED.** No `repo sync`, `soong_ui`/`m` compilation, vendor blob extraction, kernel build, ROM image creation, or physical `tulip` test has occurred.

## Phase 4 manifest conflict audit (`hardware/google/pixel` & `external/json-c`)

| Path | Conflict risk | Status & resolution rule |
| --- | --- | --- |
| `hardware/google/pixel` | `android-13.0.0_r75` includes `platform/hardware/google/pixel`; `hardware/xiaomi/aidl/power-libperfmgr/Android.mk` requires `hardware/google/{interfaces,pixel}` in `PRODUCT_SOONG_NAMESPACES` and links `libperfmgr` + `pixel-power-ext-V1-ndk`. | **Unverified without `repo sync`** (`android.googlesource.com` unreachable here). Default keeps AOSP `r75` copy; only add `<remove-project name="platform/hardware/google/pixel" />` + pinned LineageOS fork if Soong fails on missing symbols. |
| `external/json-c` | `build/manifests/novamp-aosp13-tulip.xml` pins `LineageOS/android_external_json-c` (`b6704a11c8ec`). Check whether `platform/external/json-c` exists in AOSP `r75` (`repo sync` rejects duplicate paths!). | **Unverified without `repo sync`.** Run `build/scripts/check_aosp_tree.py` post-sync; remove duplicate or add `<remove-project name="platform/external/json-c" />` if present. |
| `vendor.xiaomi.hardware.mlipay@1.1` & `keymaster@4.0.vendor` | Retained in `device/xiaomi/tulip/sdm660_pure_aosp.mk` (`mlipay@1.1` also in `vintf/manifest_pure_aosp.xml`) pending real blob `readelf -d` checks. | **Do not strip blindly.** Audit post-extraction with `vendor/xiaomi/tulip/extract-blobs.sh --verify-only` + `m check-vintf-all`. |

## Explicit verification layers (Phase 4 honesty matrix)

1. **Static validation** — `build/scripts/validate_repo.py` (CI `repo-checks`).
2. **Unit tests** — Rust `cargo test` (`stable` + MSRV `1.64.0`) + JVM JUnit 4 tests for `novamp-media`.
3. **Standalone Android Gradle build** — `gradle -p apps/novamp-media --no-daemon testDebugUnitTest assembleDebug` (CI `novamp-media-android`, JDK 17 + API 33 + Gradle 8.2).
4. **AOSP Soong / AIDL / SELinux / Kati compilation** — **NOT RUN** (no AOSP 13 build host available).
5. **Full ROM compilation (`boot.img`, `system.img`, `vendor.img`) & physical `tulip` testing** — **NOT RUN** (requires x86_64 host + real device).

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
