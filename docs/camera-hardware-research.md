# Camera Hardware Research — Xiaomi Redmi Note 6 Pro (`tulip`)

> **Core honesty rule:** No camera recording mode is claimed to work on Novamp OS until tested on a physical Redmi Note 6 Pro running an Android 13 build. Upstream metadata is not proof of Novamp runtime support.

## 1. Verified hardware & ISP baseline

- **ISP / SoC:** Qualcomm Spectra 160 ISP on Snapdragon 636.
- **Sensor entries in upstream `LineageOS/android_device_xiaomi_twolip/proprietary-files.txt`:**

| Position | Sensor module(s) in vendor list | Notes / ambiguity |
| --- | --- | --- |
| Rear main | Samsung `S5K2L7` (12 MP) + `AK7374` actuator | Multiple supplier variants |
| Rear depth | Samsung `S5K5E8` (5 MP) | Secondary depth camera |
| Front main | Samsung `S5K3T1` (20 MP) | Multiple supplier variants; additional RMSC library entries need hardware confirmation |
| Front depth | OmniVision `OV02A10` (2 MP) | Exact populated module must be verified |

The upstream blob list also references `IMX376` RMSC and `ov13855_eeprom`; these entries do not prove that those modules are populated in every handset.

- **Android 13 HAL shim:** Upstream research identifies a required `libcamera_sdm660_shim.so` compatibility fixup for the legacy camera HAL. This must be verified against the actual extracted vendor library before use.
- **Vendor encoder flags:** Upstream configuration disables B-frames and encoder picture-quality features; preserve these only after confirming their relevance to the extracted vendor stack.

## 2. Encoder and profile evidence

The upstream `sdm660-common` codec configuration declares an encoder macroblock ceiling of `972,000` blocks per second. This is a static codec limit, not a promise that a particular camera stream can sustain that rate.

Reported upstream performance metadata includes:

- AVC at `1920x1080`: approximately `40 fps`.
- AVC at `1280x720`: approximately `32–37 fps`.
- HEVC at `1920x1080`: approximately `16–45 fps`.

The upstream standard camcorder profile evidence includes `1080p@30`; no standard `1080p@60` or `2560x1440@30` profile is listed in the inspected configuration.

## 3. Novamp Camera mode policy

| Mode | Priority | Current evidence | Product status |
| --- | --- | --- | --- |
| **1080p @ 30 fps** | Essential baseline | Standard upstream profile listed | Must validate on device |
| **1080p @ 60 fps** | Primary enhancement target | No standard profile; encoder metadata alone is insufficient | Unproven; investigate only |
| **1440p @ 30 fps** | Optional investigation | No standard profile | Unproven; investigate only |
| **720p @ 30 fps** | Fallback | Runtime stream and encoder support not yet confirmed | Unproven; validate before enabling |

**4K recording is excluded from Novamp Camera's product scope.** It is not a planned preset, development target or acceptance criterion.

## 4. Required physical-device validation

Before enabling any mode in Novamp Camera:

1. Inspect `dumpsys media.camera` and Camera2 characteristics, including supported stream sizes and AE target FPS ranges.
2. Validate sustained `1080p@30` recording, including frame drops, thermal behaviour, battery use and audio synchronisation.
3. Investigate `1080p@60` only if the HAL exposes a suitable FPS range; measure actual MP4 frame timestamps rather than trusting the requested rate.
4. Investigate `1440p@30` only if Camera2 stream negotiation and the selected encoder both support it.
5. Validate the `720p@30` fallback using actual stream negotiation and output files.
6. Confirm video stabilisation metadata and behaviour separately.

No profile should be enabled solely because a codec XML file declares a theoretical maximum.
