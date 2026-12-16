# Phase 2 Roadmap, Missing Dependencies & Blockers

## 1. Current blockers before full AOSP integration

| Blocker | Severity | Description | Resolution path |
| --- | --- | --- | --- |
| **Build compute availability** | High | Full AOSP 13 compilation typically needs 32–64 GB RAM, 300–450+ GB free SSD space, and hours on multi-core x86_64 Linux. Free GitHub-hosted runners (`ubuntu-latest`) do **not** provide enough disk or RAM for a full AOSP build. | Provision a dedicated local Linux workstation, self-hosted runner, or funded build host before Phase 2 compilation. |
| **No physical `tulip` test unit verified** | High | Hardware compatibility (display panels, touch variants, camera, audio, fingerprint, `cust` byte size, boot header version, FBEv2) cannot be claimed without real device access. | Verify partition table (`blockdev --getsize64`), stock `boot.img` header (`unpack_bootimg`), and panel/fingerprint variants on a physical device. |
| **Proprietary vendor blobs** | High | Required to build a bootable ROM; cannot be committed to this repo (ADR-0006). | Extract locally using stock firmware (`V12.0.1.0.PEKMIXM` / `V10.3.6.0.PEKMIXM`) or an owned device via `extract-files.sh`, documenting provenance and legal basis. |
| **Pure AOSP vs. LineageOS dependency delta** | Medium | `twolip` and `sdm660-common` rely on `vendor/lineage`, `vendor.lineage.livedisplay`, `vendor.lineage.trust`, `hardware/xiaomi`, `hardware/lineage/compat`, `device/qcom/sepolicy-legacy-um`, `hardware/qcom-caf/sdm660/*`, `vendor/qcom/opensource/usb/etc`, and `hardware/google/pixel` (`libperfmgr`). | Audit each dependency; replace `vendor/lineage` with `novamp_tulip.mk`, drop or replace Lineage HALs, and pin only required CAF/shim repos. |
| **VINTF manifest target-level mismatch** | Medium | `twolip/configs/manifest.xml` uses `target-level="3"` while `sdm660-common/manifest.xml` uses `target-level="4"` with `<kernel target-level="5" />`. | Reconcile target-level and test `checkvintf` / `assemble_vintf` during AOSP 13 build. |
| **Android 13 EOL security status** | Medium | Official Android 13 security backports ended late 2025; `android-13.0.0_r75` is SPL `2023-09-01`. | Define security patch backport policy (or post-bringup upgrade plan) before any public release. |
| **Unverified `Android.bp` files** | Low (Phase 1) | `rust/*/Android.bp` follow AOSP 13 Soong syntax but have not yet been parsed by `soong_ui`. | Compile `libnovamp_core`, `libnovamp_core_test`, and `novamp-diag` inside synced `android-13.0.0_r75` tree. |

## 2. Recommended Phase 2 plan (in order)

1. **Provision build environment**
   - Linux x86_64 host (Ubuntu 22.04 LTS recommended; 32 GB+ RAM, 400 GB+ NVMe SSD, `ccache` 50–100 GB, Android `repo`, OpenJDK/Python 3 build deps per AOSP docs).
2. **Sync AOSP `android-13.0.0_r75` + draft local manifest**
   - Initialize `repo` against `https://android.googlesource.com/platform/manifest -b refs/tags/android-13.0.0_r75`.
   - Adapt and test `build/manifests/novamp-aosp13-tulip.xml`, confirming every required CAF/Xiaomi/USB/power-libperfmgr dependency is resolved.
3. **Validate Novamp Rust modules inside Soong (before device boot)**
   - Map `rust/` into the AOSP tree (e.g. `packages/modules/novamp` or `vendor/novamp/rust`).
   - Run `m libnovamp_core libnovamp_core_test novamp-diag` and run host tests via `atest libnovamp_core_test`.
   - Fix any Soong blueprint or `prebuilts/rust` `1.64.0` issues and commit a generated `rust/Cargo.lock` if desired.
4. **Create pure AOSP `novamp_tulip` product definition**
   - Replace `lineage_twolip.mk` with pure AOSP product inheritance (`core_64_bit.mk`, `full_base_telephony.mk`, `product_launched_with_o_mr1.mk`).
   - Reconcile `target-level`, `libcamera_sdm660_shim`, and drop `vendor.lineage.*` dependencies (or replace with minimal open-source equivalents).
5. **Inspect stock device metadata & extract blobs locally**
   - On an owned `tulip` unit (bootloader unlocked only on test hardware after full backup; check anti-rollback index): inspect `blockdev --getsize64`, stock `boot.img` header version, panel/touch/fingerprint hardware IDs, and extract required blobs locally.
6. **Attempt first minimal pure AOSP build (no GApps, `userdebug`)**
   - Build `boot`, `vendor`, `system` images; record exact partition sizes to decide ADR-0004 (static vs retrofitted dynamic).
   - Run `checkvintf` and boot-test on dedicated test hardware **only** after full backup and recovery verification; record real logs (`adb logcat`, `dmesg`, `audit2allow` denials) in `docs/`.
7. **Phase 3 preview (after boot baseline exists)**
   - Add `aidl_interface` (`novamp.core`) with Rust & Java backends, `novamp-cored` daemon with dedicated unprivileged SELinux domain, and RRO-based UI integration.
