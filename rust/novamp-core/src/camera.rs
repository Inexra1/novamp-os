// Copyright 2026 Novamp OS Contributors
// SPDX-License-Identifier: Apache-2.0

//! Verified camera sensor inventory and video encoder budget model for `tulip` (SDM636).
//!
//! This module encodes *static metadata* verified from upstream `sdm660-common`, `twolip`,
//! and Linux `4.19.325` kernel DTS (`tulip-camera-sensor-mtp.dtsi`). It intentionally NEVER
//! claims a recording mode works on physical hardware until confirmed via Camera2 probing
//! and measured MP4 frame timestamps (ADR-0008).
//!
//! Per Phase 3 scope, 4K (`2160p`) is explicitly excluded from Novamp Camera's planned
//! recording modes. Planned targets are `1080p30` (required baseline), `1080p60`
//! (enhancement target, unproven), `1440p30` (optional), and `720p30` (fallback).

/// Physical camera position on the Xiaomi Redmi Note 6 Pro (`tulip`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CameraPosition {
    /// Primary rear imaging sensor.
    RearMain,
    /// Secondary rear depth sensor.
    RearDepth,
    /// Primary front imaging sensor.
    FrontMain,
    /// Secondary front depth sensor.
    FrontDepth,
}

/// Verified sensor metadata entry from `twolip/proprietary-files.txt` and kernel DTS.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SensorSpec {
    /// Mounting position on the handset.
    pub position: CameraPosition,
    /// Sensor model identifier.
    pub model: &'static str,
    /// Nominal resolution in megapixels.
    pub megapixels: u8,
    /// Optional lens actuator module (only present on autofocus modules).
    pub actuator: Option<&'static str>,
}

/// Verified sensor entries listed for Xiaomi Redmi Note 6 Pro (`tulip`).
///
/// Matches `tulip-camera-sensor-mtp.dtsi` (`s5k2l7` ofilm/qtech, `s5k5e8` ofilm,
/// `s5k3T1` sunny, `ov02a10` ofilm/sunny). Upstream properties also reference `imx376`
/// tuning names; confirm populated hardware modules via `dumpsys media.camera` on device.
pub const TULIP_SENSORS: &[SensorSpec] = &[
    SensorSpec {
        position: CameraPosition::RearMain,
        model: "S5K2L7",
        megapixels: 12,
        actuator: Some("AK7374"),
    },
    SensorSpec {
        position: CameraPosition::RearDepth,
        model: "S5K5E8",
        megapixels: 5,
        actuator: None,
    },
    SensorSpec {
        position: CameraPosition::FrontMain,
        model: "S5K3T1",
        megapixels: 20,
        actuator: None,
    },
    SensorSpec {
        position: CameraPosition::FrontDepth,
        model: "OV02A10",
        megapixels: 2,
        actuator: None,
    },
];

/// Hardware video encoder family referenced in `media_codecs.xml`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VideoCodec {
    /// H.264 / AVC hardware encoder (`OMX.qcom.video.encoder.avc`).
    Avc,
    /// H.265 / HEVC hardware encoder (`OMX.qcom.video.encoder.hevc`).
    Hevc,
}

impl VideoCodec {
    /// Stable lowercase codec identifier.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Avc => "avc",
            Self::Hevc => "hevc",
        }
    }
}

/// Requested video capture resolution and frame rate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VideoMode {
    /// Short human-readable preset name.
    pub label: &'static str,
    /// Horizontal pixel count.
    pub width: u32,
    /// Vertical pixel count.
    pub height: u32,
    /// Target frames per second.
    pub fps: u32,
    /// Whether this mode appears as a standard profile in `media_profiles_V1_0.xml`.
    pub in_media_profiles: bool,
    /// Product priority tier under ADR-0008.
    pub priority: ModePriority,
}

/// Product priority tier assigned under ADR-0008 (updated in Phase 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModePriority {
    /// Safe fallback recording mode (`720p30`).
    Fallback,
    /// Required recording baseline (`1080p30`).
    Essential,
    /// Enhancement target; strictly gated on on-device proof (`1080p60`).
    PrimaryTarget,
    /// Optional mode enabled only if genuinely supported (`1440p30`).
    Optional,
    /// Explicitly excluded from Novamp Camera's planned modes (e.g. 4K / `2160p`).
    Excluded,
}

impl ModePriority {
    /// Stable lowercase priority label.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Fallback => "fallback",
            Self::Essential => "essential",
            Self::PrimaryTarget => "primary_target",
            Self::Optional => "optional",
            Self::Excluded => "excluded",
        }
    }
}

/// Static encoder budget ceiling outcome (never a claim of on-device recording success).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncoderBudgetStatus {
    /// Within declared macroblock ceiling and measured `media_codecs_performance.xml` range.
    WithinMeasuredLimit,
    /// Within theoretical macroblock math, but exceeds measured upper FPS or lacks profile data.
    UnprovenAboveMeasured,
    /// Exceeds the declared SDM636 hardware encoder limit or alignment constraints.
    ExceedsHardwareLimit,
}

impl EncoderBudgetStatus {
    /// Stable lowercase status string.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::WithinMeasuredLimit => "within_measured_limit",
            Self::UnprovenAboveMeasured => "unproven_above_measured",
            Self::ExceedsHardwareLimit => "exceeds_hardware_limit",
        }
    }
}

/// Evaluation result for a candidate video mode and codec on `tulip`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModeAssessment {
    /// Macroblocks per second required (16x16 blocks).
    pub macroblocks_per_sec: u64,
    /// Percentage of the SDM636 `972,000` MB/s hardware encoder ceiling (integer rounded down).
    pub ceiling_percent: u32,
    /// Budget classification derived from verified upstream XML metadata.
    pub status: EncoderBudgetStatus,
    /// Measured upper FPS from `media_codecs_performance.xml`, when directly listed.
    pub measured_max_fps: Option<u32>,
}

/// SDM636 hardware encoder maximum width in pixels (`media_codecs.xml`).
pub const SDM636_MAX_WIDTH: u32 = 3840;
/// SDM636 hardware encoder maximum height in pixels (`media_codecs.xml`).
pub const SDM636_MAX_HEIGHT: u32 = 2160;
/// SDM636 hardware encoder maximum macroblocks per second (`media_codecs.xml`).
pub const SDM636_MAX_MACROBLOCKS_PER_SEC: u64 = 972_000;
/// Maximum planned horizontal resolution for Novamp Camera (excludes 4K / `2160p`).
pub const NOVAMP_CAMERA_MAX_PLANNED_WIDTH: u32 = 2560;
/// Maximum planned vertical resolution for Novamp Camera (excludes 4K / `2160p`).
pub const NOVAMP_CAMERA_MAX_PLANNED_HEIGHT: u32 = 1440;

/// Planned candidate modes tracked for Novamp Camera on `tulip` (4K explicitly excluded).
pub const TULIP_VIDEO_MODES: &[VideoMode] = &[
    VideoMode {
        label: "720p30",
        width: 1280,
        height: 720,
        fps: 30,
        in_media_profiles: true,
        priority: ModePriority::Fallback,
    },
    VideoMode {
        label: "1080p30",
        width: 1920,
        height: 1080,
        fps: 30,
        in_media_profiles: true,
        priority: ModePriority::Essential,
    },
    VideoMode {
        label: "1080p60",
        width: 1920,
        height: 1080,
        fps: 60,
        in_media_profiles: false,
        priority: ModePriority::PrimaryTarget,
    },
    VideoMode {
        label: "1440p30",
        width: 2560,
        height: 1440,
        fps: 30,
        in_media_profiles: false,
        priority: ModePriority::Optional,
    },
];

/// Returns `true` if `mode` is within Novamp Camera's planned scope (excludes 4K / `2160p`).
pub fn is_planned_novamp_mode(mode: &VideoMode) -> bool {
    mode.priority != ModePriority::Excluded
        && mode.width <= NOVAMP_CAMERA_MAX_PLANNED_WIDTH
        && mode.height <= NOVAMP_CAMERA_MAX_PLANNED_HEIGHT
}

/// Computes required 16x16 macroblocks per second for a frame size and FPS.
pub fn macroblocks_per_second(width: u32, height: u32, fps: u32) -> u64 {
    let cols = u64::from(width.saturating_add(15) / 16);
    let rows = u64::from(height.saturating_add(15) / 16);
    cols.saturating_mul(rows).saturating_mul(u64::from(fps))
}

fn measured_upper_fps(codec: VideoCodec, width: u32, height: u32) -> Option<u32> {
    match (codec, width, height) {
        (VideoCodec::Avc, 1920, 1080) => Some(40),
        (VideoCodec::Avc, 1280, 720) => Some(37),
        (VideoCodec::Hevc, 1920, 1080) => Some(45),
        (VideoCodec::Hevc, 3840, 2160) => Some(26),
        _ => None,
    }
}

/// Evaluates whether a video recording mode fits SDM636's verified static encoder metadata.
///
/// Even `WithinMeasuredLimit` indicates only static metadata compatibility — never proof
/// that a build has successfully captured video on a physical device.
pub fn evaluate_video_mode(mode: &VideoMode, codec: VideoCodec) -> ModeAssessment {
    let mbps = macroblocks_per_second(mode.width, mode.height, mode.fps);
    let ceiling_percent = (mbps.saturating_mul(100) / SDM636_MAX_MACROBLOCKS_PER_SEC) as u32;
    let measured_max_fps = measured_upper_fps(codec, mode.width, mode.height);

    let invalid_dims = mode.width == 0
        || mode.height == 0
        || mode.fps == 0
        || mode.width % 2 != 0
        || mode.height % 2 != 0
        || mode.width > SDM636_MAX_WIDTH
        || mode.height > SDM636_MAX_HEIGHT;

    let status = if invalid_dims || mbps > SDM636_MAX_MACROBLOCKS_PER_SEC {
        EncoderBudgetStatus::ExceedsHardwareLimit
    } else if !mode.in_media_profiles {
        EncoderBudgetStatus::UnprovenAboveMeasured
    } else if let Some(max_fps) = measured_max_fps {
        if mode.fps <= max_fps {
            EncoderBudgetStatus::WithinMeasuredLimit
        } else {
            EncoderBudgetStatus::UnprovenAboveMeasured
        }
    } else {
        EncoderBudgetStatus::UnprovenAboveMeasured
    };

    ModeAssessment {
        macroblocks_per_sec: mbps,
        ceiling_percent,
        status,
        measured_max_fps,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sensor_inventory_contains_four_modules() {
        assert_eq!(TULIP_SENSORS.len(), 4);
        assert_eq!(TULIP_SENSORS[0].model, "S5K2L7");
        assert_eq!(TULIP_SENSORS[0].actuator, Some("AK7374"));
        assert_eq!(TULIP_SENSORS[3].model, "OV02A10");
    }

    #[test]
    fn planned_modes_match_phase_3_scope_and_exclude_4k() {
        let labels: Vec<&str> = TULIP_VIDEO_MODES.iter().map(|m| m.label).collect();
        assert_eq!(labels, vec!["720p30", "1080p30", "1080p60", "1440p30"]);
        for mode in TULIP_VIDEO_MODES {
            assert!(is_planned_novamp_mode(mode));
        }

        let excluded_4k = VideoMode {
            label: "2160p30",
            width: 3840,
            height: 2160,
            fps: 30,
            in_media_profiles: true,
            priority: ModePriority::Excluded,
        };
        assert!(!is_planned_novamp_mode(&excluded_4k));
        assert_eq!(
            evaluate_video_mode(&excluded_4k, VideoCodec::Hevc).status,
            EncoderBudgetStatus::UnprovenAboveMeasured
        );
    }

    #[test]
    fn macroblock_math_matches_sdm636_spec() {
        assert_eq!(macroblocks_per_second(1280, 720, 30), 108_000);
        assert_eq!(macroblocks_per_second(1920, 1080, 30), 244_800);
        assert_eq!(macroblocks_per_second(1920, 1080, 60), 489_600);
        assert_eq!(macroblocks_per_second(2560, 1440, 30), 432_000);
        assert_eq!(macroblocks_per_second(3840, 2160, 30), 972_000);
        assert_eq!(macroblocks_per_second(3840, 2160, 60), 1_944_000);
    }

    #[test]
    fn evaluates_720p30_fallback_and_1080p30_baseline() {
        let mode_720 = &TULIP_VIDEO_MODES[0];
        let res_720 = evaluate_video_mode(mode_720, VideoCodec::Avc);
        assert_eq!(mode_720.priority, ModePriority::Fallback);
        assert_eq!(res_720.status, EncoderBudgetStatus::WithinMeasuredLimit);
        assert_eq!(res_720.measured_max_fps, Some(37));

        let mode_1080 = &TULIP_VIDEO_MODES[1];
        let res_1080 = evaluate_video_mode(mode_1080, VideoCodec::Avc);
        assert_eq!(mode_1080.priority, ModePriority::Essential);
        assert_eq!(res_1080.status, EncoderBudgetStatus::WithinMeasuredLimit);
        assert_eq!(res_1080.measured_max_fps, Some(40));
        assert_eq!(res_1080.ceiling_percent, 25);
    }

    #[test]
    fn flags_1080p60_and_1440p30_as_unproven() {
        let mode_60 = &TULIP_VIDEO_MODES[2];
        let res_60 = evaluate_video_mode(mode_60, VideoCodec::Avc);
        assert_eq!(mode_60.priority, ModePriority::PrimaryTarget);
        assert_eq!(res_60.status, EncoderBudgetStatus::UnprovenAboveMeasured);
        assert_eq!(res_60.measured_max_fps, Some(40));

        let mode_2k = &TULIP_VIDEO_MODES[3];
        let res_2k = evaluate_video_mode(mode_2k, VideoCodec::Avc);
        assert_eq!(mode_2k.priority, ModePriority::Optional);
        assert_eq!(res_2k.status, EncoderBudgetStatus::UnprovenAboveMeasured);
        assert_eq!(res_2k.measured_max_fps, None);
    }

    #[test]
    fn rejects_over_ceiling_and_odd_dimensions() {
        let over_ceiling = VideoMode {
            label: "2160p60",
            width: 3840,
            height: 2160,
            fps: 60,
            in_media_profiles: false,
            priority: ModePriority::Excluded,
        };
        assert!(!is_planned_novamp_mode(&over_ceiling));
        assert_eq!(
            evaluate_video_mode(&over_ceiling, VideoCodec::Hevc).status,
            EncoderBudgetStatus::ExceedsHardwareLimit
        );

        let odd = VideoMode {
            label: "odd",
            width: 1921,
            height: 1080,
            fps: 30,
            in_media_profiles: false,
            priority: ModePriority::Excluded,
        };
        assert_eq!(
            evaluate_video_mode(&odd, VideoCodec::Avc).status,
            EncoderBudgetStatus::ExceedsHardwareLimit
        );
    }
}
