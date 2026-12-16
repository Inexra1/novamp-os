# Reproducible Pure AOSP Android 13 Build Guide (Phase 3)

> **Status:** This build guide has **not yet been executed end-to-end** because no x86_64 AOSP build host, authorized proprietary vendor dump, or physical `tulip` test unit was available during Phase 3. Free GitHub-hosted runners **cannot** compile full AOSP 13 (~14 GB usable SSD).

## 1. Realistic x86_64 Linux build host requirements

| Stage / resource | Minimum | Recommended | Notes |
| --- | --- | --- | --- |
| CPU / architecture | 8 cores x86_64 | 16+ cores x86_64 | AOSP 13 `prebuilts/` (Clang, `rustc 1.64.0`, `soong_ui`) require `linux-x86_64` |
| Memory (RAM) | 32 GB (+ 16–32 GB swap) | 64 GB | Soong/Java/Metalava/Kati peak high during clean builds |
| Synced source tree | ~140–170 GB | ~180 GB | `--depth=1 -c --no-clone-bundle --no-tags` |
| `out/` build artifacts | ~130–200 GB | ~220 GB | Grows quickly with `userdebug` intermediates |
| `ccache` cache | 50 GB | 75–100 GB | Optional but saves hours on incremental builds |
| **Total disk (SSD/NVMe)** | **350 GB SSD** | **500 GB NVMe** | Avoid HDDs (extremely slow link/dex stages) |
| GitHub-hosted `ubuntu-latest` | 4 vCPU / 16 GB / ~14 GB free | — | **NOT viable** for AOSP 13; used solely for lightweight CI |

## 2. Host packages (Ubuntu 22.04 LTS x86_64)

```sh
sudo apt-get update && sudo apt-get install -y \
  bc bison build-essential ccache curl flex g++-multilib gcc-multilib \
  git git-lfs gnupg gperf lib32ncurses5-dev lib32readline-dev \
  lib32z1-dev libelf-dev liblz4-tool libncurses5 libncurses5-dev \
  libsdl1.2-dev libssl-dev libxml2 libxml2-utils lzop pngcrush \
  python3 python-is-python3 rsync schedtool squashfs-tools xsltproc zip zlib1g-dev \
  binutils patch
```

Configure `repo` and `ccache`:

```sh
mkdir -p ~/.local/bin
curl -sSf https://storage.googleapis.com/git-repo-downloads/repo -o ~/.local/bin/repo
chmod +x ~/.local/bin/repo
export PATH="$HOME/.local/bin:$PATH"

export USE_CCACHE=1
export CCACHE_EXEC=/usr/bin/ccache
ccache -M 50G
```

## 3. Initialize & sync pure AOSP Android 13 (`android-13.0.0_r75`)

```sh
export NOVAMP_REPO=/path/to/novamp-os
export AOSP_ROOT=~/novamp-aosp13

mkdir -p "$AOSP_ROOT" && cd "$AOSP_ROOT"
repo init -u https://android.googlesource.com/platform/manifest \
  -b refs/tags/android-13.0.0_r75 \
  --depth=1

mkdir -p .repo/local_manifests
cp "$NOVAMP_REPO/build/manifests/novamp-aosp13-tulip.xml" \
  .repo/local_manifests/novamp-aosp13-tulip.xml

repo sync -c --no-clone-bundle --no-tags -j"$(nproc)"
```

*(If `repo sync` reports duplicate paths for `external/json-c` or `hardware/google/pixel`, follow the `<remove-project>` notes inside `build/manifests/novamp-aosp13-tulip.xml`.)*

## 4. Link Novamp OS layers & apply Phase 3 pre-build patches

```sh
mkdir -p "$AOSP_ROOT/vendor/novamp"
ln -s "$NOVAMP_REPO/rust"                "$AOSP_ROOT/vendor/novamp/rust"
ln -s "$NOVAMP_REPO/system"              "$AOSP_ROOT/vendor/novamp/system"
ln -s "$NOVAMP_REPO/device/xiaomi/tulip" "$AOSP_ROOT/device/xiaomi/tulip"

# Apply source-proven eMMC mmcblk0 & TARGET_DEVICE=tulip patches:
git -C "$AOSP_ROOT/device/xiaomi/sdm660-common" apply \
  "$NOVAMP_REPO/device/xiaomi/tulip/patches/0001-sdm660-common-emmc-mmcblk0.patch"
git -C "$AOSP_ROOT/device/xiaomi/sdm660-common" apply \
  <(sed -n '1,20p' "$NOVAMP_REPO/device/xiaomi/tulip/patches/0002-tulip-target-device-filter.patch")
git -C "$AOSP_ROOT/device/xiaomi/twolip" apply \
  <(sed -n '1,10p;21,30p' "$NOVAMP_REPO/device/xiaomi/tulip/patches/0002-tulip-target-device-filter.patch")
```

Also follow the pure-AOSP decoupling checklist in [device/xiaomi/tulip/patches/README.md](../../device/xiaomi/tulip/patches/README.md) (`sdm660_pure_aosp.mk`, strip `vendor.lineage.livedisplay` / `com.dsi.ant` / `vendor.qti.hardware.fm` from `sdm660-common/manifest.xml`).

## 5. Extract & verify proprietary vendor blobs locally (NO blobs in Git)

```sh
"$NOVAMP_REPO/vendor/xiaomi/tulip/extract-blobs.sh" \
  --aosp-root "$AOSP_ROOT" \
  --src /path/to/authorized-stock-dump \
  --dry-run

"$NOVAMP_REPO/vendor/xiaomi/tulip/extract-blobs.sh" \
  --aosp-root "$AOSP_ROOT" \
  --src /path/to/authorized-stock-dump

"$NOVAMP_REPO/vendor/xiaomi/tulip/extract-blobs.sh" \
  --aosp-root "$AOSP_ROOT" \
  --verify-only
```

## 6. Run pre-build workspace verification

```sh
python3 "$NOVAMP_REPO/build/scripts/check_aosp_tree.py" --aosp-root "$AOSP_ROOT"
```

## 7. Build environment setup, product selection & incremental build commands

```sh
cd "$AOSP_ROOT"
source build/envsetup.sh
lunch novamp_tulip-userdebug

# Stage 1: Verify Novamp Rust workspace & AIDL interface under Soong (rustc 1.64.0)
m libnovamp_core libnovamp_core_test novamp-diag org.novamp.diagnostics-rust
atest libnovamp_core_test

# Stage 2: Verify VINTF manifests & Keymaster @3.0 vs @4.0.vendor compatibility
m check-vintf-all

# Stage 3: Build first images (record exact sizes!)
m bootimage systemimage vendorimage
```

*(Note: `device/xiaomi/tulip/device.mk` requires Stage 1's pure-AOSP `sdm660_pure_aosp.mk` hardware package list to be populated before a bootable image is complete.)*

## 8. Expected output locations, partition limits & checksums

Outputs appear under `$AOSP_ROOT/out/target/product/tulip/`:

| Artifact | Expected path | Partition ceiling (static non-A/B) |
| --- | --- | --- |
| Boot image | `out/target/product/tulip/boot.img` | `67,108,864` bytes (64 MiB) |
| System image | `out/target/product/tulip/system.img` | `3,221,225,472` bytes (3.0 GiB) |
| Vendor image | `out/target/product/tulip/vendor.img` | `2,147,483,648` bytes (2.0 GiB) |
| Recovery image (if built) | `out/target/product/tulip/recovery.img` | `67,108,864` bytes (64 MiB) |

Verify sizes and record reproducible checksums before archiving or any future test flash:

```sh
cd "$AOSP_ROOT/out/target/product/tulip"
stat -c '%n: %s bytes' boot.img system.img vendor.img
sha256sum boot.img system.img vendor.img > novamp-tulip-aosp13.sha256
sha256sum -c novamp-tulip-aosp13.sha256
```

Do **not** flash a physical device until `blockdev --getsize64`, stock partition backups (`persist`/EFS/`boot`), 4.19 recovery compatibility, and `check-vintf-all` are verified.
