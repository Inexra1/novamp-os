# Android 13 Compatibility Research

**Research date:** 2026-12-16 (UTC)

This document records verified AOSP Android 13 (codename *Tiramisu*, API level 33) source tag details, Rust toolchain facts, lifecycle status, and the integration gap between **pure AOSP** and **LineageOS-based** device trees.

## 1. Evidence legend

- **Verified:** Directly observed via official AOSP documentation/tags, GitHub API inspection of upstream repositories, or Google Security Blog publications on 2026-12-16.
- **Community-reported:** Observed in community forums, trackers, or unofficial repositories; not independently reproduced.
- **Untested / Pending:** Not yet validated in a synced AOSP build or on physical hardware.

## 2. Recommended AOSP Android 13 source tag

| Tag | Build ID | Security Patch Level | Devices / Scope | Verification |
| --- | --- | --- | --- | --- |
| **`android-13.0.0_r75`** | `TQ3A.230901.001` | `2023-09-01` | Pixel 4a (5G), 5, 5a (5G), 6, 6a, 6 Pro, 7, 7a, 7 Pro; **also tracked by `LineageOS/android` `lineage-20.0` `default.xml`** | Verified (`android-building` release announcement & `LineageOS/android` `default.xml`) |
| `android-13.0.0_r78` | `TQ3A.230901.001.C2` | `2023-09-01` | Pixel 4a (5G)–7 Pro | Verified (`source.android.com` build-numbers table) |
| `android-13.0.0_r79` | `TQ3A.230901.001.C3` | `2023-09-01` | Pixel 7a | Verified (`source.android.com` build-numbers table) |
| `android-13.0.0_r80`–`r82` | `TQ3C.230901.001.A1`–`B1` | `2023-09-01` | Pixel Fold | Verified (`source.android.com` build-numbers table) |
| `android-13.0.0_r83`–`r84` | `TQ3A.230805.001.S1`–`S2` | `2023-08-05` | Pixel 4a | Verified (`source.android.com` build-numbers table) |

### Recommendation

Pin Novamp OS to **`refs/tags/android-13.0.0_r75`** (`TQ3A.230901.001`, Android 13 QPR3, SPL `2023-09-01`) as the initial base tag.

**Rationale:**
1. It is the exact AOSP superproject tag pinned in `LineageOS/android`'s `lineage-20.0` `default.xml` (verified directly via GitHub API). Aligning to `r75` minimizes patch conflicts when adapting CAF SDM660 HALs, `sepolicy-legacy-um`, and `twolip`/`sdm660-common` bringup work.
2. Higher numbered tags (`r80`–`r84`) are device-specific Pixel Fold or Pixel 4a branches rather than newer universal platform releases; notably `r83`–`r84` carry an *earlier* security patch level (`2023-08-05`) than `r75` (`2023-09-01`).

### Important security lifecycle caveat

- **Verified / Community-reported:** Android 13's final QPR3 release (`TQ3A.230901.001`) shipped in September 2023. Official security bulletin backport support for Android 13 ended in late 2025 (BetaWiki cites `2025-12-01` / SPL `2025-12-05`; AOSP continues publishing quarterly/monthly bulletins for newer versions, and in 2026 AOSP moved to Q2/Q4 trunk-stable releases under `android-latest-release`).
- **Implication for Novamp OS:** `android-13.0.0_r75` provides a stable, reproducible integration baseline, **not** a current security-patched OS. If Novamp OS is ever distributed to end users, a dedicated plan to evaluate Android Security Bulletin backports (or evaluate upgrading to a newer Android branch once hardware bringup works) is mandatory.

## 3. Rust support in AOSP Android 13

| Capability | Status in Android 13 | Verification |
| --- | --- | --- |
| First-class Soong modules (`rust_library`, `rust_binary`, `rust_test`, `rust_test_host`, `rust_defaults`) | Supported | Verified (`source.android.com` Rust docs) |
| Platform Rust toolchain (`prebuilts/rust`) | `rustc 1.64.0` (tag `refs/tags/rustc-1.64.0`, Sep 2022) | Verified (`android.googlesource.com/platform/prebuilts/rust`) |
| AIDL Rust backend (`libbinder_rs` on top of `libbinder_ndk`) | Supported; disabled by default in `aidl_interface` (must set `backend: { rust: { enabled: true } }`) | Verified (`source.android.com` Stable AIDL & AIDL backends docs) |
| Stable NDK backend name | Use `ndk` (in Android 13 and later, `ndk_platform` is replaced by `ndk`) | Verified (`source.android.com` Stable AIDL docs) |
| Rust adoption context | ~21% of new native code in Android 13 (~1.5M lines total, incl. Keystore2, UWB, DoH3, AVF) | Verified (`security.googleblog.com`, Dec 2022) |
| Linux kernel Rust (`CONFIG_RUST`) | Not applicable to Redmi Note 6 Pro's Linux 4.4 / 4.19 kernels (upstream Rust-for-Linux merged in Linux 6.1) | Verified (ACM TOCS / upstream Linux 6.1) |

### Key implication for Novamp OS Rust modules

- Target **Rust edition 2021** and keep **MSRV `1.64.0`** for all crates intended to build inside AOSP 13 Soong without upgrading `prebuilts/rust`.
- Keep custom Rust services in **userspace** (`system_ext` or `system`), communicating with Android framework/HAL layers through `aidl_interface` (Rust backend), Binder (`libbinder_rs`), `/proc`/`/sys`, or Unix sockets.
- Do **not** assume Cargo `build.rs` or arbitrary crates.io packages exist in AOSP 13. Prefer zero-dependency stdlib crates or crates already present in `external/rust/crates/`.

## 4. Pure AOSP vs. LineageOS dependency gap

Although the project goal is **pure AOSP Android 13**, the actively maintained community device trees for Redmi Note 6 Pro (`tulip`/`twolip`) target **LineageOS 20.0**. Inspected directly via GitHub API, `LineageOS/android_device_xiaomi_twolip` and `sdm660-common` pull in the following non-AOSP repositories:

| Dependency | Repository / Branch (verified) | Why it is needed | Pure AOSP porting option |
| --- | --- | --- | --- |
| Legacy QCOM SEPolicy | `LineageOS/android_device_qcom_sepolicy` (`lineage-20.0-legacy-um`) | Legacy SDM660 vendor sepolicy rules | Required reference or port into device sepolicy |
| QCOM CAF HALs (audio, display, media) | `LineageOS/android_hardware_qcom_{audio,display,media}` (`lineage-20.0-caf-sdm660`) | Legacy SDM660 `gralloc`/`hwc2`/`audio@5.0`/`omx` | Required unless replaced with compatible AOSP/CAF trees |
| CAF common guards | `LineageOS/android_hardware_qcom-caf_common` (`lineage-20.0`) | `os_pickup` Soong/Make guards | Required with CAF HALs |
| Xiaomi hardware helpers | `LineageOS/android_hardware_xiaomi` (`lineage-20`) | Xiaomi power-libperfmgr/AIDL/sensor/IR helpers | Adapt needed subsets or include repo |
| Lineage compat shims | `LineageOS/android_hardware_lineage_compat` (`lineage-20.0`) | Legacy blob ABI shims (e.g. `libcamera_sdm660_shim`) | Keep minimal shim source only |
| Lineage product config | `vendor/lineage/config/common_full_phone.mk` | Product inheritance in `lineage_twolip.mk` | **Remove/replace** with pure AOSP `novamp_tulip.mk` |
| Lineage HALs (optional) | `vendor.lineage.livedisplay@2.0`, `vendor.lineage.trust@1.0-service` | LiveDisplay & Trust HAL services | **Drop or replace** for pure AOSP bringup |
| Extract tooling | `LineageOS/android_tools_extract-utils` (`lineage-20.0`) | Running `extract-files.sh` on stock images/device | Useful free build-time tool |

**Verified insight:** Building on *pure AOSP* is feasible without adopting LineageOS UI/apps/ROM branding, but hardware bringup on Qualcomm SDM660 still requires compatible CAF HALs, legacy QCOM SEPolicy, Xiaomi shims, and proprietary vendor blobs. This must be treated as an explicit porting task in Phase 2.

## 5. Sources

- AOSP Codenames, tags, and build numbers: `https://source.android.com/docs/setup/reference/build-numbers`
- Android 13 QPR3 release announcement (`android-building`): `https://groups.google.com/g/android-building/c/OcBZdzrP_Ps`
- AOSP `prebuilts/rust` `rustc-1.64.0` tag: `https://android.googlesource.com/platform/prebuilts/rust/+/refs/tags/rustc-1.64.0`
- Google Security Blog — Memory Safe Languages in Android 13 (Dec 2022): `https://security.googleblog.com/2022/12/memory-safe-languages-in-android-13.html`
- AOSP Stable AIDL & Rust Docs: `https://source.android.com/docs/core/architecture/aidl/stable-aidl` and `https://source.android.com/docs/setup/build/rust/building-rust-modules/test-modules`
- LineageOS `lineage-20.0` manifest (`default.xml`, `snippets/lineage.xml`): `https://github.com/LineageOS/android/tree/lineage-20.0`
