# Proprietary Vendor Blob Provenance — Xiaomi Redmi Note 6 Pro (`tulip`)

> **Policy ([ADR-0006](../../../docs/decisions/0006-proprietary-vendor-blobs-policy.md)):** ZERO proprietary binaries, firmware images, libraries, or extracted vendor makefiles may be committed to `Inexra1/novamp-os`. Every path, version, and fixup below was verified directly from pinned upstream `lineage-20` files (`twolip @ 5b0a7602`, `sdm660-common @ f90dd88e`) on `2026-12-16`.

## 1. Entry count summary (**1,141 total entries**)

| List (upstream `lineage-20`) | Entries | Contents |
| --- | ---: | --- |
| `device/xiaomi/twolip/proprietary-files.txt` | **646** | **570 camera** (135 camera libs + 16 `libmmcamera` + 26 configs + 2 actuators + 376 chromatix + 11 fw + 2 OIS + 2 watermark); 30 fingerprint; 11 sensors; 9 ACDB audio; 8 GPU fw; 6 thermal; 10 gatekeeper/keymaster/keystore; 1 audio amp; 1 Wi-Fi |
| `device/xiaomi/sdm660-common/proprietary-files.txt` | **489** | Core SDM660 userspace HALs, RIL, IMS, QMI, Adreno, DSP, DRM, media, BT/Wi-Fi, power, sensors |
| `device/xiaomi/sdm660-common/proprietary-files-fm.txt` | **4** | Optional Qualcomm FM radio (`fm_helium.so`, `libfm-hci.so`, `vendor.qti.hardware.fm@1.0{,-impl}.so`) |
| `device/xiaomi/sdm660-common/proprietary-files-ir.txt` | **2** | Consumer IR (`consumerir.lirc.sdm660.so`, `consumerir.spi.sdm660.so`) |
| **Total** | **1,141** | **Do NOT commit any of these binaries to Git** |

## 2. Exact upstream OEM firmware provenance (corrected in Phase 3)

| Target list / section | Verified pinned OEM firmware string |
| --- | --- |
| `twolip` — Camera & `libmmcamera` | `tulip V10.3.6.0.PEKMIXM` |
| `twolip` — Camera watermark & Wi-Fi | `jasmine V11.0.8.0.QDIMIXM` |
| `twolip` — Sensors | `PL2_sprout-user 10 QKQ1.190828.002 00WW_4_150` |
| `sdm660-common` — default core | `jasmine V11.0.28.0.QDIMIXM` |
| `sdm660-common` — ANT+, BT, CNE, DPM, DRM, FM, Graphics, Postproc | `Cat S62Pro sdm660_64-user 11 RKQ1.210406.002 1.015.00` |
| `sdm660-common` — Mlipay | `wayne V11.0.3.0.PDCCNXM` |
| `sdm660-common` — ConsumerIR (`lirc` / `spi`) | `jason V12.0.1.0.PCHCNXM` / `jasmine V11.0.28.0.QDIMIXM` |

**Legal caveat:** Redistribution rights for cross-device OEM firmware blobs are **not** established. Extract locally from an authorized user-owned firmware dump or phone dump; public binary redistribution requires independent legal review.

## 3. Exact `blob_fixup()` patches (corrected in Phase 3)

Verified line-by-line against BOTH upstream `extract-files.sh` scripts:

| Script | Blob path | Exact patch performed |
| --- | --- | --- |
| `device/xiaomi/twolip/extract-files.sh` | `vendor/lib/hw/camera.sdm660.so` | `patchelf --add-needed libcamera_sdm660_shim.so` (if missing via `grep -L`). Shim builds from `sdm660-common/libshims/camera_sdm660_shim.cpp` (`vendor: true`). |
| `device/xiaomi/sdm660-common/extract-files.sh` | `vendor/bin/mlipayd@1.1` *(NOT `vendor/bin/hw/`)* | `patchelf --remove-needed vendor.xiaomi.hardware.mtdservice@1.0.so` |
| `device/xiaomi/sdm660-common/extract-files.sh` | `vendor/lib64/libmlipay.so` and `vendor/lib64/libmlipay@1.1.so` | `patchelf --remove-needed vendor.xiaomi.hardware.mtdservice@1.0.so` **and** `sed -i "s|/system/etc/firmware|/vendor/firmware\x0\x0\x0\x0|g"` |

**Extraction side-effect warning:** Running `device/xiaomi/twolip/extract-files.sh` delegates to `sdm660-common/extract-files.sh`, which **unconditionally** extracts `proprietary-files-fm.txt` (even when `BOARD_HAVE_QCOM_FM := false`), `proprietary-files-ir.txt`, and `twolip/proprietary-files.txt`, then calls `setup-makefiles.sh`.

## 4. Keymaster `@3.0` service vs `@4.0.vendor` library & VINTF status

Direct inspection of `proprietary-files.txt`, `manifest.xml`, and `sdm660.mk` clarifies the Phase 2 Keymaster finding:

- **Device HAL service (`twolip/proprietary-files.txt`):** ships **`android.hardware.keymaster@3.0-service-qti`**, its `.rc`, and `android.hardware.keymaster@3.0-impl-qti.so` (`lib` + `lib64`).
- **Device VINTF manifest (`twolip/configs/manifest.xml`, `target-level="3"`):** declares **`android.hardware.keymaster@3.0::IKeymasterDevice/default`**.
- **Common helper libs (`sdm660-common/proprietary-files.txt`):** ships `libkeymasterdeviceutils.so`, `libkeymasterprovision.so`, and `libkeymasterutils.so` (`lib` + `lib64`, from `jasmine`).
- **`sdm660.mk`:** installs **`android.hardware.keymaster@4.0.vendor`** (HIDL interface library, **NOT** a `@4.0` service binary).
- **Phase 4 verification required:** Run `readelf -d` on extracted `vendor/` binaries to confirm whether anything actually links `@4.0.so`, and pass `m check-vintf-all` against pure AOSP `android-13.0.0_r75` compatibility matrices.

## 5. Legitimate stock dump directory requirements

Before running `extract-blobs.sh --src <dump_dir>`, obtain a legitimate firmware dump (for example, extracted locally from an officially downloaded Xiaomi recovery ROM for Redmi Note 6 Pro `tulip` or pulled via `adb` from a device you own) containing unpacked ext4/payload trees:

```text
<dump_dir>/
├── system/          (or system/system/)
│   ├── bin/
│   ├── etc/
│   ├── lib/
│   └── lib64/
├── vendor/
│   ├── bin/
│   ├── etc/
│   ├── firmware/
│   ├── lib/
│   └── lib64/
└── product/         (if extracting cross-device system_ext/product libs)
```

- Verify source package checksums (`sha256sum`) against official download records before unpacking.
- Cross-device files listed in `sdm660-common` (`jasmine`, `S62Pro`, `wayne`, `jason`, `PL2_sprout`) will report missing hashes unless extracted from matching dumps or verified against your device's ABI.
- **Note on `IMX376` / `ov13855` strings:** `twolip/properties.mk` references `persist.vendor.imx376_{ofilm,sunny}.*` alongside `S5K3T1` in `tulip-camera-sensor-mtp.dtsi`. Verify actual populated sensors on real hardware via `dumpsys media.camera` and kernel boot logs.
