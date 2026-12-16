# `kernel/xiaomi/tulip/` — Kernel Source Policy & Verified Findings

Per [ADR-0003](../../../docs/decisions/0003-kernel-4.19-vs-4.4-strategy.md), Novamp OS does **not** fork or copy full Linux kernel source trees into this repository. The pinned external reference lives in [kernel-spec.env](kernel-spec.env) and in [build/manifests/novamp-aosp13-tulip.xml](../../../build/manifests/novamp-aosp13-tulip.xml).

## Pinned kernel target (verified 2026-12-16)

| Property | Value |
| --- | --- |
| Primary repository | `LineageOS/android_kernel_xiaomi_sdm660` (`lineage-20`) |
| Pinned commit SHA | `365e6cbdef02a80f31b5b0f9629b07a3701e98dc` |
| Kernel version | Linux **4.19.325** (community port; OEM stock was 4.4.153) |
| Architecture / image | `arm64` / `Image.gz-dtb` |
| Base defconfig | `vendor/sdm660-perf_defconfig` |
| Device fragments | `vendor/xiaomi/sdm660.config` + `vendor/xiaomi/tulip.config` |
| OEM reference only | `MiCode/Xiaomi_Kernel_OpenSource` (`tulip-p-oss`, Linux 4.4.153 — outdated, reference only) |

## Critical Phase 2 findings (do NOT overlook in Phase 3)

1. **Do NOT mix Linux 4.4 and 4.19:** A 4.19 ROM image requires a matching 4.19 recovery/DTB; never flash a 4.19 `boot.img` over a 4.4-era vendor/recovery assumption without validating `boot.img` header compatibility and DTBs.
2. **Storage node mismatch in upstream `init.qcom.power.rc`:** `LineageOS/android_device_xiaomi_sdm660-common` configures `/sys/block/sda/queue/scheduler cfq` (a UFS block path), whereas Redmi Note 6 Pro (`tulip`) uses **eMMC 5.1** (`/dev/block/mmcblk0`). Phase 3 must verify actual sysfs block scheduler nodes on device.
3. **Missing `zram` swap entry in `fstab.qcom`:** `init.target.rc` executes `swapon_all /vendor/etc/fstab.qcom`, while verified `twolip/rootdir/etc/fstab.qcom` contains no `zram` line. Confirm whether `zram` should be configured conservatively in Phase 3 (never aggressive RAM-cleaning or `lmkd` hacks).
4. **No kernel memory modifications:** Novamp OS policy prohibits custom kernel VM/OOM tweaks, aggressive process killing, or unsafe out-of-tree memory patches.
5. **CPU governor baseline:** Upstream `init.qcom.power.rc` uses `schedutil` (`up_rate_limit_us 500`, `down_rate_limit_us 20000`). Keep stock `schedutil` as the Phase 3 baseline until measured with real thermal/battery telemetry.

## Standalone config check (Phase 3 build host)

Once synced inside AOSP `kernel/xiaomi/sdm660` with AOSP's pinned Clang toolchain:

```sh
export ARCH=arm64
export SUBARCH=arm64
export CC=clang
export CLANG_TRIPLE=aarch64-linux-gnu-
make O=out vendor/sdm660-perf_defconfig \
  vendor/xiaomi/sdm660.config vendor/xiaomi/tulip.config
```

*(Untested in Phase 2 sandbox — no Clang/kernel tree present locally.)*
