# Reproducible Pure AOSP Android 13 Build Guide (Draft — Phase 2)

> **Status:** This build guide has **not yet been executed end-to-end** because no AOSP build host, proprietary vendor blobs, or physical `tulip` test unit were available during Phase 2. Treat every build command below as a reproducible Phase 3 procedure to verify and refine once a host is provisioned.

## 1. Realistic build host & cloud requirements

Full pure AOSP Android 13 (`android-13.0.0_r75`) compilation cannot run on free GitHub-hosted runners:

| Environment | CPU | RAM | Free Disk | Verdict for full AOSP 13 |
| --- | --- | --- | --- | --- |
| GitHub-hosted `ubuntu-latest` (free public) | 4 vCPU (typical) | 16 GB | ~14 GB usable | **Not viable** (sync alone exceeds disk) |
| Free cloud shells / Colab / low-tier VPS | 1–4 vCPU | 4–16 GB | 20–100 GB | **Not viable** |
| Minimum local / dedicated workstation | 8+ cores x86_64 | 32 GB (+ swap) | 350 GB SSD | **Viable** (slow: multi-hour clean build) |
| Recommended build host | 16+ cores x86_64 | 64 GB | 500 GB NVMe (+ `ccache` 50–100 GB) | **Recommended** |

- **Architecture note:** Use **x86_64 Linux** (Ubuntu 22.04 LTS recommended). AOSP 13 `prebuilts/` host binaries (including `prebuilts/rust` `rustc 1.64.0`, Clang, and `soong_ui`) target `linux-x86`.
- **Cloud cost reality:** There is no reliable free cloud tier for full AOSP 13 compilation; prefer an owned local workstation/SSD or an explicitly budgeted temporary x86_64 build VM. Keep GitHub Actions strictly for lightweight CI (`repo-checks`, `rust-quality`, `rust-msrv`).

## 2. Host prerequisites (Ubuntu 22.04 LTS)

Install standard AOSP build packages (per AOSP build documentation):

```sh
sudo apt-get update && sudo apt-get install -y \
  bc bison build-essential ccache curl flex g++-multilib gcc-multilib \
  git git-lfs gnupg gperf lib32ncurses5-dev lib32readline-dev \
  lib32z1-dev libelf-dev liblz4-tool libncurses5 libncurses5-dev \
  libsdl1.2-dev libssl-dev libxml2 libxml2-utils lzop pngcrush \
  python3 python-is-python3 rsync schedtool squashfs-tools xsltproc zip zlib1g-dev
```

Configure `ccache`:

```sh
export USE_CCACHE=1
export CCACHE_EXEC=/usr/bin/ccache
ccache -M 50G
```

## 3. Sync pure AOSP Android 13 (`android-13.0.0_r75`)

```sh
mkdir -p ~/novamp-aosp13 && cd ~/novamp-aosp13
repo init -u https://android.googlesource.com/platform/manifest \
  -b refs/tags/android-13.0.0_r75 \
  --depth=1

mkdir -p .repo/local_manifests
cp /path/to/novamp-os/build/manifests/novamp-aosp13-tulip.xml \
  .repo/local_manifests/novamp-aosp13-tulip.xml

repo sync -c --no-clone-bundle --no-tags -j$(nproc)
```

*(Note: verify that `repo sync` does not report duplicate-path errors with AOSP's `hardware/google/pixel` or `external/json-c`; if `external/json-c` already exists on `r75`, add `<remove-project>` or drop the entry during Phase 3.)*

## 4. Link Novamp OS layers into the AOSP tree

Keep `novamp-os` checked out cleanly and expose its components inside the AOSP workspace (adjust symlinks/paths once Soong integration is validated):

```sh
ln -s /path/to/novamp-os/rust       vendor/novamp/rust
ln -s /path/to/novamp-os/system     vendor/novamp/system
ln -s /path/to/novamp-os/device/xiaomi/tulip device/xiaomi/tulip
```

## 5. Extract proprietary vendor blobs locally (NO blobs in Git)

See [vendor/xiaomi/tulip/README.md](../../vendor/xiaomi/tulip/README.md) and [provenance.md](../../vendor/xiaomi/tulip/provenance.md):

```sh
/path/to/novamp-os/vendor/xiaomi/tulip/extract-blobs.sh \
  --aosp-root ~/novamp-aosp13 \
  --src /path/to/authorized-stock-dump-or-adb
```

Use `--dry-run` first to verify all required directories and tools exist without executing extraction.

## 6. First incremental validation order (recommended for Phase 3)

Do **not** jump straight to flashing a full image. Validate in layers:

```sh
source build/envsetup.sh
lunch novamp_tulip-userdebug

# 1. Verify Novamp Rust foundation compiles under AOSP 13 Soong (rustc 1.64.0)
m libnovamp_core libnovamp_core_test novamp-diag
atest libnovamp_core_test

# 2. Verify VINTF manifests & compatibility matrices
m check-vintf-all

# 3. Attempt kernel + boot/vendor/system image build (record exact sizes for ADR-0004!)
m bootimage systemimage vendorimage
ls -lh out/target/product/tulip/{boot,system,vendor}.img
```

## 7. Known Phase 3 checks required before any device flash

- Verify `system.img` <= `3,221,225,472` bytes (3.0 GiB) and `vendor.img` <= `2,147,483,648` bytes (2.0 GiB).
- Verify `boot.img` header version and kernel DTB/ramdisk limits against a stock `tulip` dump (`unpack_bootimg`).
- Verify `blockdev --getsize64` on physical hardware before ever enabling retrofitted dynamic partitions.
- Verify recovery compatibility (never mix Linux 4.4 recovery with Linux 4.19 ROM).
- Back up EFS/`persist`/stock partitions before flashing any dedicated test unit.
