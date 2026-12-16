# Android 13 Build Readiness Assessment (End of Phase 5)

> **Honest status: AOSP `r75` MANIFEST CONFLICT AUDIT, PATCH DRY-RUN, KERNEL CONFIG AUDIT, SELINUX/INIT FIXES, API 33 `aidl` & `NovampMedia` GRADLE BUILD VERIFIED — FULL AOSP SYNC/SOONG/ROM IMAGES & PHYSICAL `tulip` TESTING STILL BLOCKED ON BUILD HOST & HARDWARE.**

## Phase 5 verified results (against real upstream sources)

| Check | Ground-truth source | Result |
| --- | --- | --- |
| **AOSP `r75` manifest conflict audit** (`audit_aosp_manifest_conflicts.py`) | `aosp-mirror/platform_manifest` tag `android-13.0.0_r75` (`default.xml`, 1,153 projects, SHA `d64d8385...`) | **0 collisions** (direct, linkfile, or nested). **`external/json-c` is ABSENT** in `r75` (no overlap!). `hardware/google/{pixel,pixel-sepolicy,interfaces}` are all **present** in `r75`. |
| **Upstream patches `0001`/`0002`/`0003`** | Real pinned `sdm660-common` (`f90dd88e`) & `twolip` (`5b0a7602`) files | **ALL 3 `git apply --check` CLEAN** after splitting concatenated `0002` into `0002` (`sdm660-common`) + `0003` (`twolip`). |
| **Kernel config & toolchain audit** (`verify_kernel_config.py`) | Real pinned `kernel_xiaomi_sdm660` (`365e6cbd`, Linux `4.19.325`) | **15/15 required options matched.** **`CONFIG_LTO_CLANG=y`** (requires Clang — AOSP `r75` ships `prebuilts/clang/host/linux-x86`, **NO `gcc-4.9`**); **`CONFIG_QCA_CLD_WLAN=m`** (loadable module). Pure AOSP has no `vendor/lineage/build/tasks/kernel.mk`, so `Image.gz-dtb` builds first via `clang` and passes `TARGET_PREBUILT_KERNEL`. |
| **SELinux labels & `file_contexts`** | `LineageOS/android_system_sepolicy` (`lineage-20.0`, A13) `public/file.te` & `attributes` | `proc_meminfo`, `proc_loadavg`, `proc_stat`, `sysfs_thermal` confirmed. Added missing **`system/sepolicy/private/file_contexts`**, **`coredomain`** on `novamp_diagd`, **`SYSTEM_EXT_PRIVATE_SEPOLICY_DIRS`** in `BoardConfig.mk`, and **`system/init/Android.bp`**. |
| **Keymaster & `mlipay@1.1` evidence** | `twolip/configs/manifest.xml`, `twolip/proprietary-files.txt`, `sdm660-common/proprietary-files.txt` | `twolip` ships & declares `keymaster@3.0-service-qti` (`target-level="3"`); `sdm660-common` ships `libkeymaster{deviceutils,provision,utils}.so` + `mlipayd@1.1` + `keymaster@4.0.vendor` HIDL lib. **Cannot strip until real blob `readelf -d` + `m check-vintf-all` run.** |
| **`BoardConfigVendor.mk` hard includes** | `sdm660-common/BoardConfigCommon.mk:159` & `twolip/BoardConfig.mk:56` | Both hard-include `BoardConfigVendor.mk` (not `-include`). Extract blobs before running Kati / `lunch`. |
| **`INovampDiagnostics.aidl` API 33 `aidl` catch** | Real SDK `build-tools/33.0.1/aidl --lang=java` | Caught premature `*/` inside `thermal_zone*/temp` doc comment (fixed to `thermal_zoneN/temp`); generated `11,560`-byte Java stub cleanly. |
| **Upstream `camera_v2-legacy` kernel bugs** | Real ARM64 Clang 21.1.8 compile of `kernel_xiaomi_sdm660` (`365e6cbd`) | All 25 Makefiles under `camera_v2-legacy/` omit `$(srctree)/` on `-Idrivers/...` (and omit `-legacy` on `camera_v2`), breaking out-of-tree `O=` builds when `CONFIG_MSMB_CAMERA_LEGACY=y` (caught `camera.c:33` `'msm.h'` and `msm_camera_tz_util.c:19` `'qseecom_kernel.h'`); fixed via `sed -E` in `novamp_build_rom.sh` and CI. Additionally, `isp/msm_isp40.c:242` hits Clang 21's `-Werror,-Wmisleading-indentation` (CI uses `KCFLAGS="-Wno-error"` for Clang 21 warning promotions), and **`isp/msm_isp.c:492` fails hard** with `-Wincompatible-function-pointer-types` (`int (*)(struct vm_fault *)` vs `vm_fault_t (*)(struct vm_fault *)`, default error in Clang 16+/21; requires upstream patch or AOSP 13's Clang 14 `clang-r450784d`). |
| **`NovampMedia` debug APK audit (CI)** | Gradle `8.2` / AGP `8.1.1` / Kotlin `1.8.20` / API 33 / Media3 `1.1.1` | Build & JVM unit tests PASS; `aapt2 dump permissions` confirms `READ_MEDIA_AUDIO`, `READ_MEDIA_VIDEO`, `FOREGROUND_SERVICE`, `POST_NOTIFICATIONS`, `WAKE_LOCK`, `ACCESS_NETWORK_STATE`, `DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION` — **zero `INTERNET` permission**. Size `17,877,883` bytes (~17.05 MiB); debug APK SHA-256 varies across runs due to non-deterministic debug packaging/signing (run `49801819778`: `e98a4664cba5de800515f62bb8f074b88aef3335b5251ba9aa172ddf2fab2b95`). |

## Build-host evaluation (no paid infrastructure provisioned)

Per [AOSP official requirements](https://source.android.com/docs/setup/start/requirements): x86_64 Linux, **>=64 GiB RAM** (32 GiB practical minimum with swap), **>=400 GiB free SSD**.

| Host option | Specs / status | Suitable for full AOSP 13? |
| --- | --- | :---: |
| **Arena sandbox (local)** | 2 vCPU, 3.8 GiB RAM, 20 GiB free disk, no `android.googlesource.com` | **NO** |
| **GitHub-hosted `ubuntu-latest`** | Ephemeral runner, ~16 GiB RAM, limited free SSD | **NO for full AOSP**; **YES** for Rust, Gradle, API 33 `aidl`, kernel `clang` compile check |
| **Self-hosted Linux x86_64 runner** | User-owned/rented Ubuntu 22.04, 32–64 GiB RAM, 400–500+ GiB SSD ([AOSPbuild pattern](https://github.com/satyamsinha/AOSPbuild)) | **YES** — run `./build/scripts/novamp_build_rom.sh --aosp-dir /data/aosp13` |
| **Oracle Cloud Free Ampere A1** | ARM64 CPU | **NO** (AOSP prebuilt host tools require x86_64) |

## Explicit verification layers (Phase 5 honesty matrix)

1. **Static repository validation** — `build/scripts/validate_repo.py` (CI `repo-checks`).
2. **Rust unit tests & lint** — `cargo test` (`stable` + `rustc 1.64.0`), `rustfmt`, `clippy -D warnings`, `novamp-diag` smoke test.
3. **Standalone Android Gradle build & API 33 `aidl`** — `gradle assembleDebug testDebugUnitTest`, `aapt2 dump permissions`, APK SHA-256, and SDK `build-tools/33.0.1/aidl` check on `INovampDiagnostics.aidl` (**NOT Soong `--lang=rust`**).
4. **ARM64 kernel compilation check** — GitHub Actions `kernel-arm64-clang` job (see CI run results; separate from ROM image build).
5. **AOSP Soong / Kati / `sepolicy` / `check-vintf-all` & full ROM images** — **NOT RUN** (requires x86_64 host + authorized extracted blobs).
6. **Physical `tulip` testing** — **NOT RUN** (see [phase5-device-test-checklist.md](phase5-device-test-checklist.md)).

## Phase 4 manifest conflict audit (`hardware/google/pixel` & `external/json-c`)

| Path | Conflict risk | Status & resolution rule |
| --- | --- | --- |
| `hardware/google/pixel` | `android-13.0.0_r75` includes `platform/hardware/google/pixel`; `hardware/xiaomi/aidl/power-libperfmgr/Android.mk` requires `hardware/google/{interfaces,pixel}` in `PRODUCT_SOONG_NAMESPACES` and links `libperfmgr` + `pixel-power-ext-V1-ndk`. | **Phase 5 confirmed present in `r75` `default.xml` (SHA `d64d8385`).** Default keeps AOSP `r75` copy; only add `<remove-project name="platform/hardware/google/pixel" />` + pinned LineageOS fork if Soong fails on missing symbols. |
| `external/json-c` | `build/manifests/novamp-aosp13-tulip.xml` pins `LineageOS/android_external_json-c` (`b6704a11c8ec`). Check whether `platform/external/json-c` exists in AOSP `r75` (`repo sync` rejects duplicate paths!). | **Phase 5 confirmed ABSENT in `r75` `default.xml` (0 collisions).** Still run `build/scripts/check_aosp_tree.py` post-sync on the build host. |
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
