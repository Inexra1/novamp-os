# Android 13 Build Readiness Assessment (End of Phase 2)

> **Honest status: NOT YET BUILD-READY (Preparation Complete, Host & Blobs Pending).** No full AOSP 13 compilation, kernel build, vendor extraction, or device boot test has occurred.

## 1. Readiness scorecard

| Workstream | Phase 2 status | Evidence / Gap |
| --- | --- | --- |
| AOSP 13 base tag pinned | **Ready** | `android-13.0.0_r75` (Android 13 only; EOL `2025-12-01` documented) |
| Local manifest (`novamp-aosp13-tulip.xml`) | **Ready (draft pinned)** | All active entries pinned to full 40-char SHAs verified `2026-12-16`; `TheMuppets` commented out |
| Pure AOSP product config (`novamp_tulip`) | **Draft complete** | Zero `vendor/lineage` inheritance; needs Phase 3 decoupling of LineageOS extras in `sdm660.mk` |
| Kernel spec (`4.19.325`) | **Ready (pinned)** | Full SHA + config fragments documented; `sda` vs `mmcblk0` & `zram` caveats documented |
| Proprietary vendor blobs (1,141 entries) | **Blocked (missing input)** | Provenance & safe wrapper `extract-blobs.sh` ready; **no authorized stock dump or physical phone available** |
| VINTF & Keymaster compatibility | **Blocked (needs check)** | `keymaster@4.0` vs `@3.0` mismatch unresolved until vendor blobs + `check-vintf-all` run |
| SELinux enforcing policy | **Design ready** | Upstream `sepolicy-legacy-um` pinned; requires live `avc` audit post-boot |
| Rust core & CLI (`novamp-core`, `novamp-diag`) | **Ready (CI-verified)** | Pure std, `#![forbid(unsafe_code)]`, MSRV `1.64.0`, `Android.bp` ready; untested inside Soong `m` |
| Rust Binder/AIDL (`INovampDiagnostics`) | **Draft interface** | `.aidl` + `Android.bp` + design doc complete; needs Soong build check |
| 6 Novamp apps structure | **Scaffolded (design)** | Browser, Files, Camera, Settings, Monitor, Notes (no Music); no Kotlin/Java app code yet |
| Build host / cloud runner | **Blocked (no host)** | Free GitHub runners (~14 GB free disk, 16 GB RAM) cannot compile AOSP 13 |
| Physical Redmi Note 6 Pro (`tulip`) | **Blocked (no device)** | Required for `blockdev`, sensor probe, Camera2 probe, extraction, and boot testing |

## 2. Cloud & local build compute reality (free vs. paid)

| Option | Cost | Feasibility for pure AOSP 13 |
| --- | --- | --- |
| GitHub Actions free runners | Free | **Impossible** for full AOSP 13 (~300+ GB sync+out); excellent for `repo-checks` + `rust-quality` + `rust-msrv` |
| Owned local Linux x86_64 PC/workstation | Hardware only | **Best value** (32–64 GB RAM, 500 GB NVMe, `ccache`) |
| Temporary on-demand cloud x86_64 VM | Paid (hourly) | Feasible only if explicitly budgeted for Phase 3 compile sprints (stop immediately after build!) |
| Oracle Cloud Free Tier ARM64 | Free | **Poor fit** — AOSP 13 `prebuilts/` host toolchain assumes `linux-x86_64` |

## 3. Critical blockers before first image build

1. **Provision an x86_64 build host** (32+ GB RAM, 350–500 GB SSD) and run `repo sync`.
2. **Audit `sdm660-common/sdm660.mk` + `hardware/google/pixel` override** in pure AOSP `r75` (strip Lineage-only modules).
3. **Supply an authorized `tulip` stock dump (or connected unit)** and run `vendor/xiaomi/tulip/extract-blobs.sh`.
4. **Resolve `keymaster@3.0` vs `@4.0`** and pass `m check-vintf-all`.
5. **Verify exact physical hardware details** (`blockdev --getsize64`, panel variant, fingerprint sensor, populated camera modules, `boot.img` header).
