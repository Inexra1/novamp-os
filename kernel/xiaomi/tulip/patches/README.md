# `kernel/xiaomi/tulip/patches/` — Upstream Kernel Compatibility Patches

Applies only to `LineageOS/android_kernel_xiaomi_sdm660` (`lineage-20` @ `365e6cbdef02a80f31b5b0f9629b07a3701e98dc`, Linux `4.19.325`).

## Approach A (preferred): AOSP 13 pinned Clang (`clang-r450784d` / 14.0.6)

Per `build/soong/cc/config/global.go` (`LineageOS/android_build_soong` `lineage-20.0`), AOSP 13 defaults to **`clang-r450784d`** (`14.0.6`). CI and `build/scripts/novamp_build_rom.sh` prefer this exact toolchain **without** patching `msm_isp.c` or `msm_isp40.c` and **without** passing `-Wno-error`.

## Out-of-tree `O=` Makefile include fix (required for `tulip` `CONFIG_MSMB_CAMERA_LEGACY=y`)

All 25 `Makefile`s under `drivers/media/platform/msm/camera_v2-legacy/` omit `$(srctree)/` on `-Idrivers/...` (and omit `-legacy` on `camera_v2`), unlike `camera_v2/`. That breaks out-of-tree `O=` builds (`camera.c:33: 'msm.h'` and `msm_camera_tz_util.c:19: 'qseecom_kernel.h'`). Both `build/scripts/novamp_build_rom.sh` and `.github/workflows/ci.yml` normalize those flags via `sed -E` before running `make`.

## Upstream-parity indentation fix: `0002-camera-v2-legacy-msm-isp40-indentation.patch`

`sdm660-perf_defconfig:741` enables **`CONFIG_CC_WERROR=y`**. Under AOSP 13's exact `clang-r450784d` (`14.0.6`), `camera_v2-legacy/isp/msm_isp40.c:238-243` triggers `-Werror,-Wmisleading-indentation` because `}` `else` and `kfree()` are mis-indented. Patch `0002` restores exact indentation parity with `camera_v2/isp/msm_isp40.c:234-240` (zero behavioral change, keeps `-Werror` strict).

## Approach B (REQUIRED & APPLIED): `0001-camera-v2-legacy-vm-fault-t.patch`

- **Finding (CI run `49830230480`):** Even with AOSP 13's exact **`clang-r450784d` (`14.0.6`)**, Approach A alone still fails at `camera_v2-legacy/isp/msm_isp.c:492:11` with `[-Werror,-Wincompatible-function-pointer-types]` because `sdm660-perf_defconfig:741` enables `CONFIG_CC_WERROR=y`!
- **Why it is safe:** `include/linux/mm_types.h:641` defines `typedef __bitwise unsigned int vm_fault_t;`, `include/linux/mm.h:487` declares `vm_fault_t (*fault)(struct vm_fault *vmf);`, and `camera_v2/isp/msm_isp.c:455` (non-legacy) already uses `static vm_fault_t isp_vma_fault(struct vm_fault *vmf)` returning `0`.
- **Preserves return semantics:** `return 0;` is valid for `vm_fault_t` (no fault error flags); no pointer cast and no global diagnostic suppression.
- **Applied** in both `.github/workflows/ci.yml` and `build/scripts/novamp_build_rom.sh` alongside `0002-camera-v2-legacy-msm-isp40-indentation.patch`.
