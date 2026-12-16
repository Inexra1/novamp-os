# Novamp OS Architecture

## 1. Architectural goal

Build a maintainable, reproducible custom Android OS on **pure AOSP Android 13 (`android-13.0.0_r75`)** for the **Xiaomi Redmi Note 6 Pro (`tulip`)** without rewriting Android itself.

- **Keep AOSP intact:** ART, framework services, Binder, HALs, Treble, SELinux, and existing C/C++/Java subsystems remain upstream AOSP.
- **Target Rust where it excels:** New native daemons, telemetry/diagnostics libraries, and advisory power/memory policy logic live in Rust and integrate through Soong (`Android.bp`) and stable AIDL (`libbinder_rs`).
- **Isolate device bringup:** Keep SDM660/`tulip` device configuration, kernel references, shims, and vendor extraction strictly separated from Novamp OS core services.

## 2. Layered system architecture

```text
┌──────────────────────────────────────────────────────────────────────┐
│  Novamp OS Experience & System Apps (Java / Kotlin, RRO overlays)    │
│  - Custom SystemUI overlays, settings pages, diagnostics viewer      │
│  - Talks to Novamp Core via stable AIDL (Java backend)               │
├──────────────────────────────────────────────────────────────────────┤
│  Novamp OS Custom Native Layer (Rust, system_ext / system)           │
│  ┌─────────────────────┐  ┌─────────────────────┐  ┌──────────────┐  │
│  │ novamp-cored        │  │ novamp-diag         │  │ Future policy│  │
│  │ (Binder/AIDL daemon)│  │ (CLI / collector)   │  │ extensions   │  │
│  └──────────┬──────────┘  └──────────┬──────────┘  └──────┬───────┘  │
│             └────────────────────────┼────────────────────┘          │
│                           ┌──────────▼──────────┐                    │
│                           │ libnovamp_core      │ (Phase 1 exists!)  │
│                           │ pure std, no unsafe │                    │
│                           └──────────┬──────────┘                    │
├──────────────────────────────────────┼───────────────────────────────┤
│  AOSP Android 13 Core (`android-13.0.0_r75`, API 33)                 │
│  - init (two-stage), ServiceManager, Binder/libbinder_ndk, Keystore2 │
│  - Zygote, SystemServer, ActivityManager, lmkd, SELinux, Treble VNDK │
├──────────────────────────────────────────────────────────────────────┤
│  Device & Legacy Vendor Integration (tulip / SDM660)                 │
│  - CAF SDM660 HALs (audio@5.0, display/hwc2, media/omx, wifi)        │
│  - Legacy camera@2.4 + libcamera_sdm660_shim, Keymaster@3.0, Goodix  │
│  - Extracted proprietary blobs (NOT stored in this repository)       │
├──────────────────────────────────────────────────────────────────────┤
│  Linux Kernel (`4.19.325` recommended, `android_kernel_xiaomi_sdm660`)│
│  - /proc/meminfo, /proc/loadavg, /sys/class/thermal, /sys/devices/...│
│  - eMMC 5.1, Adreno 509, Kryo 260, panel/touch/camera drivers        │
├──────────────────────────────────────────────────────────────────────┤
│  Hardware: Xiaomi Redmi Note 6 Pro (SDM636, ARM64, non-A/B)          │
└──────────────────────────────────────────────────────────────────────┘
```

## 3. Component plan

### 3.1 AOSP Android 13 base (Phase 2+)

- Manifest base: `refs/tags/android-13.0.0_r75` (`TQ3A.230901.001`).
- Custom product definition (planned under `device/xiaomi/tulip/` or `system/`): `novamp_tulip` inheriting pure AOSP `core_64_bit.mk` / `full_base_telephony.mk` / `product_launched_with_o_mr1.mk` — **no** `vendor/lineage` dependency.
- Partition placement: Novamp custom services target `system_ext` or `system` to respect Treble vendor separation and avoid coupling to proprietary vendor binaries.

### 3.2 Redmi Note 6 Pro device integration (Phase 2+)

- Reuse verified concepts/configuration from `LineageOS/android_device_xiaomi_twolip` and `sdm660-common` (`lineage-20`), tracking licensing headers cleanly and reconciling:
  - `manifest.xml` target-level alignment (`3` vs `4`) and `<kernel target-level="5" />`.
  - Pure AOSP replacements for `vendor.lineage.livedisplay` / `vendor.lineage.trust` (or dropping them).
  - `BoardConfig` static non-A/B partition sizes vs. whether `novamp_tulip` fits inside the 3.0 GiB `system` partition.
- Keep kernel source outside this repo via `repo` local manifest pointing to `LineageOS/android_kernel_xiaomi_sdm660` (`lineage-20`, Linux 4.19.325).

### 3.3 Rust-based Novamp Core (`rust/novamp-core` — started in Phase 1)

- **Zero external crate dependencies** in Phase 1 so the exact same source compiles in both host `cargo` (CI) and AOSP Soong (`rust_library` `libnovamp_core`, `rustc 1.64.0`).
- `#![forbid(unsafe_code)]` enforced crate-wide.
- Modules implemented in Phase 1:
  - `device`: canonical codename resolution (`tulip` / `twolip`), immutable SDM636 spec metadata, partition layout descriptors (`StaticNonAb` vs `RetrofittedDynamic`).
  - `diagnostics`: pure parsers (and thin read-only Linux file readers) for `/proc/meminfo`, `/proc/loadavg`, and sysfs thermal zone millicelsius files.
  - `policy`: deterministic advisory memory pressure classifier and recommendation primitive (`Normal`, `Moderate`, `Critical`).
- Planned Phase 2/3 extension:
  - `aidl/android.os.novamp/` (or `vendor.novamp.*` / `org.novamp.*`): versioned `aidl_interface` with `java` and `rust` backends enabled (`rust: { enabled: true }` is required in Android 13).
  - `novamp-cored` daemon hosting the Binder service under its own minimal-privilege SELinux domain (`novamp_cored`), registered via `init` `.rc` file in `system_ext/etc/init/`.

### 3.4 Rust diagnostics & monitoring services

- **Phase 1 (implemented):** `rust/novamp-diag` — lightweight read-only CLI reporting device identity, memory snapshot, pressure level, and load average in plain text or JSON (also testable with fixture files via `--meminfo` / `--loadavg`).
- **Phase 3 (planned):** periodic collector service exposing snapshots over Binder/AIDL and `dumpsys`/diagnostic logs with strict rate limits, ring buffers, and opt-in telemetry only (no network egress by default).

### 3.5 Power and memory management extensions (feasible scope)

Where technically feasible *without* destabilizing Qualcomm's `powerhint_636.json` / `libperfmgr` or AOSP's `lmkd`:

- **Read-only observability first:** Monitor PSI (`/proc/pressure/memory` if kernel 4.19 config enables `CONFIG_PSI`), `/proc/meminfo`, swap/zram stats, thermal zones, and CPU scaling governors.
- **Advisory policy integration:** Emit structured pressure advisories (`policy::memory`) before introducing any active tuning.
- **Opt-in active controls (Phase 4+, only after hardware baselines):** Coordinate with AOSP `PowerHAL` (`libperfmgr` profiles) and `lmkd` properties rather than bypassing kernel or framework daemons. Direct sysfs writes from Rust require explicit SELinux allow rules and device validation on thermal/battery safety.

### 3.6 Custom Novamp OS UI & system features (Phase 3+)

- Prefer **Runtime Resource Overlays (RROs)** under `system/overlays/` for theming/branding instead of invasive `frameworks/base` or `packages/apps/Settings` forks.
- Keep any SystemUI or Settings extensions in modular packages calling `novamp-cored` via Java AIDL bindings.

## 4. Dual build strategy: Cargo + Soong

| Concern | Host CI (GitHub Actions) | AOSP Android 13 Build |
| --- | --- | --- |
| Build tool | `cargo` (`rust/Cargo.toml`) | Soong (`rust/*/Android.bp`) |
| Compiler version | `stable` (fmt/clippy/test) + `1.64.0` (MSRV check) | `prebuilts/rust` (`rustc 1.64.0`) |
| Dependencies | Rust `std` only (Phase 1) | `libnovamp_core`, later `libbinder_rs` / AIDL `-rust` |
| Tests | `cargo test --workspace` | `rust_test_host` (and later on-device `rust_test` + `atest`) |
| Validation gap | Does **not** evaluate `Android.bp` or link against `libbinder_ndk` | Requires full synced AOSP tree |

## 5. Security & isolation model (planned for Phase 2+)

- Custom Rust daemons run unprivileged (dedicated UID/GID, not `root`), with `#![forbid(unsafe_code)]` wherever FFI is absent.
- Minimal SELinux policy: read-only access to required `/proc` and `/sys` labels; never disable SELinux enforcing globally to hide denials.
- No telemetry leaves the device by default.
- Proprietary vendor binaries remain strictly isolated from this repository and from `system_ext`.
