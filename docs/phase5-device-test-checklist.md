# Phase 5 Physical Device Test Checklist — Redmi Note 6 Pro (`tulip`)

> **Status: ALL ITEMS UNVERIFIED.** No physical Redmi Note 6 Pro (`tulip`), extracted vendor blob set, or booted Novamp OS ROM image is available. Never flash images onto an unverified device.

## Pre-flash safety gate

1. Confirm device codename via `fastboot getvar product` (`tulip`).
2. Confirm full backup of `boot`, `recovery`, `persist`, `modem`, `efs`/`modemst1`/`modemst2`, and user data.
3. Verify partition sizes on device via `adb shell blockdev --getsize64 /dev/block/by-name/{boot,recovery,system,vendor,cache}` match `device/xiaomi/tulip/BoardConfig.mk`.
4. Verify SHA-256 checksums of `boot.img`, `system.img`, and `vendor.img` against build output log.
5. Keep a known-working recovery image (`twrp` / stock backup) ready for rollback.

## 10-point hardware verification (all UNVERIFIED)

1. **Initial boot:** Reaches Android 13 launcher without bootloop; `getprop ro.product.device` == `tulip`.
2. **Display & touchscreen:** Native `1080x2280`, panel identification (`boe`/`shenchao`/`tianma` `e7t`), touch responsiveness (`NVT` / `FT8719`).
3. **Wi-Fi & Bluetooth:** Verify `qca_cld3` module loaded (`lsmod`), connect 2.4/5 GHz Wi-Fi, pair BT A2DP headphones.
4. **Storage mounting:** Verify `fstab.qcom` mounts `/system`, `/vendor`, `/data` (`f2fs`/`ext4` + ICE encryption), `/cache`, `/vendor/firmware_mnt`, `/vendor/bt_firmware`, `/vendor/dsp`, SD card (`c084000.sdhci`).
5. **RAM & zRAM:** Capture `cat /proc/meminfo`, `cat /proc/swaps`, `dumpsys meminfo` at idle (target low background overhead; no aggressive killer).
6. **Thermal reporting:** Run `novamp-diag --thermal-dir /sys/class/thermal --stat /proc/stat --format json`.
7. **SELinux enforcement:** Verify `getenforce` == `Enforcing`; inspect `dmesg | grep 'avc: denied'` for `novamp_diagd` and vendor HALs.
8. **Rust diagnostics service:** Confirm `novamp_diagd` starts under `uid=1000(system)` (never root), responds cleanly to `INovampDiagnostics`, and stops cleanly without polling.
9. **Novamp Media Player (`org.novamp.media`):**
   - Audio: MP3, AAC (`.m4a`/`.aac`), FLAC, WAV; background screen-off playback, notification/lock-screen controls, headphone-unplug pause.
   - Video (sustained 30-min `1080p30` H.264/AVC MP4): record active decoder (`dumpsys media.player` expecting `OMX.qcom.video.decoder.avc`), dropped frames (`dumpsys SurfaceFlinger`), AV sync, resume position persistence, `dumpsys meminfo org.novamp.media`, and peak thermals (`novamp-diag`).
   - Also test YouTube web playback via System `WebView` (`VP9`/`AVC`, zero Play Services) and unsupported-profile MP4/MKV graceful error banner.
10. **Camera functionality:** `720p30` fallback, `1080p30` baseline, gated `1080p60`/`1440p30` only if sensor/encoder budgets pass (`4K` remains excluded).
