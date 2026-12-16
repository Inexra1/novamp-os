// Copyright 2026 Novamp OS Contributors
// SPDX-License-Identifier: Apache-2.0

//! Read-only diagnostics CLI for Novamp OS.
//!
//! Reads Linux `/proc/meminfo` and `/proc/loadavg` (or explicit fixture files) and emits either
//! plain text or JSON without mutating system state.

#![forbid(unsafe_code)]

use std::env;
use std::path::PathBuf;
use std::process;

use novamp_core::camera::{
    evaluate_video_mode, is_planned_novamp_mode, VideoCodec, TULIP_SENSORS, TULIP_VIDEO_MODES,
};
use novamp_core::device::{DeviceProfile, REDMI_NOTE_6_PRO};
use novamp_core::diagnostics::{read_loadavg, read_meminfo, LoadAverage, MemInfo};
use novamp_core::policy::{MemoryAssessment, MemoryPolicy};
use novamp_core::system_info::{read_max_thermal_millicelsius, read_proc_stat_cpu};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OutputFormat {
    Text,
    Json,
}

#[derive(Debug)]
struct CliOptions {
    device_only: bool,
    camera_profiles: bool,
    meminfo_path: PathBuf,
    loadavg_path: PathBuf,
    stat_path: PathBuf,
    thermal_dir: PathBuf,
    format: OutputFormat,
}

impl Default for CliOptions {
    fn default() -> Self {
        Self {
            device_only: false,
            camera_profiles: false,
            meminfo_path: PathBuf::from("/proc/meminfo"),
            loadavg_path: PathBuf::from("/proc/loadavg"),
            stat_path: PathBuf::from("/proc/stat"),
            thermal_dir: PathBuf::from("/sys/class/thermal"),
            format: OutputFormat::Text,
        }
    }
}

fn print_usage() {
    println!(
        "\
novamp-diag — read-only diagnostics CLI for Novamp OS (Phase 4)

USAGE:
    novamp-diag [OPTIONS]

OPTIONS:
    --device           Print target device profile metadata only (does not read /proc)
    --camera-profiles  Print static SDM636/tulip camera sensor & encoder budget metadata
    --meminfo <PATH>   Read meminfo from PATH instead of /proc/meminfo
    --loadavg <PATH>   Read loadavg from PATH instead of /proc/loadavg
    --stat <PATH>      Read aggregate CPU ticks from PATH instead of /proc/stat
    --thermal-dir <P>  Scan thermal_zone*/temp under P instead of /sys/class/thermal
    --format <FORMAT>  Output format: text (default) or json
    -h, --help         Show this help text"
    );
}

fn parse_args<I>(args: I) -> Result<Option<CliOptions>, String>
where
    I: IntoIterator<Item = String>,
{
    let mut opts = CliOptions::default();
    let mut iter = args.into_iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "-h" | "--help" => return Ok(None),
            "--device" => opts.device_only = true,
            "--camera-profiles" => opts.camera_profiles = true,
            "--meminfo" => {
                let path = iter
                    .next()
                    .ok_or_else(|| "missing value for --meminfo".to_string())?;
                opts.meminfo_path = PathBuf::from(path);
            }
            "--loadavg" => {
                let path = iter
                    .next()
                    .ok_or_else(|| "missing value for --loadavg".to_string())?;
                opts.loadavg_path = PathBuf::from(path);
            }
            "--stat" => {
                let path = iter
                    .next()
                    .ok_or_else(|| "missing value for --stat".to_string())?;
                opts.stat_path = PathBuf::from(path);
            }
            "--thermal-dir" => {
                let path = iter
                    .next()
                    .ok_or_else(|| "missing value for --thermal-dir".to_string())?;
                opts.thermal_dir = PathBuf::from(path);
            }
            "--format" => {
                let value = iter
                    .next()
                    .ok_or_else(|| "missing value for --format".to_string())?;
                opts.format = match value.as_str() {
                    "text" => OutputFormat::Text,
                    "json" => OutputFormat::Json,
                    other => {
                        return Err(format!(
                            "unsupported --format value {other:?} (expected 'text' or 'json')"
                        ));
                    }
                };
            }
            other => return Err(format!("unknown argument: {other}")),
        }
    }
    Ok(Some(opts))
}

fn json_escape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

fn format_device_text(profile: &DeviceProfile) -> String {
    format!(
        "target_vendor={}\n\
target_model={}\n\
target_codename={}\n\
upstream_lineage_codename={}\n\
soc_family={}\n\
primary_abi={}\n\
secondary_abi={}\n\
aosp_tag={}\n\
kernel_line={}\n\
system_partition_bytes={}\n\
vendor_partition_bytes={}",
        profile.vendor,
        profile.model,
        profile.codename,
        profile.upstream_lineage_codename,
        profile.soc_family,
        profile.primary_abi,
        profile.secondary_abi,
        profile.aosp_tag,
        profile.kernel_line,
        profile.static_partitions.system_bytes,
        profile.static_partitions.vendor_bytes,
    )
}

fn format_report_text(
    profile: &DeviceProfile,
    mem: &MemInfo,
    assessment: &MemoryAssessment,
    load: &LoadAverage,
    cpu_total_ticks: Option<u64>,
    max_thermal_mc: Option<i32>,
) -> String {
    let swap_line = match assessment.swap_used_percent {
        Some(pct) => format!("{pct:.1}%"),
        None => "disabled".to_string(),
    };
    let cpu_line = match cpu_total_ticks {
        Some(ticks) => ticks.to_string(),
        None => "unavailable".to_string(),
    };
    let thermal_line = match max_thermal_mc {
        Some(mc) => format!("{mc}mC"),
        None => "unavailable".to_string(),
    };
    format!(
        "{}\n\
mem_total_kib={}\n\
mem_available_kib={}\n\
mem_available_pct={:.1}\n\
swap_used_pct={}\n\
memory_pressure={}\n\
memory_action={}\n\
load_1m={:.2}\n\
load_5m={:.2}\n\
load_15m={:.2}\n\
runnable_entities={}/{}\n\
last_pid={}\n\
cpu_total_ticks={}\n\
max_thermal={}",
        format_device_text(profile),
        mem.total_kib,
        mem.available_kib,
        assessment.available_percent,
        swap_line,
        assessment.level.as_str(),
        assessment.recommended_action.as_str(),
        load.one_min,
        load.five_min,
        load.fifteen_min,
        load.runnable_entities,
        load.total_entities,
        load.last_pid,
        cpu_line,
        thermal_line,
    )
}

fn format_device_json(profile: &DeviceProfile) -> String {
    format!(
        "{{\n  \"target\": {{\n    \"vendor\": \"{}\",\n    \"model\": \"{}\",\n    \"codename\": \"{}\",\n    \"upstream_lineage_codename\": \"{}\",\n    \"soc_family\": \"{}\",\n    \"primary_abi\": \"{}\",\n    \"secondary_abi\": \"{}\",\n    \"aosp_tag\": \"{}\",\n    \"kernel_line\": \"{}\",\n    \"system_partition_bytes\": {},\n    \"vendor_partition_bytes\": {}\n  }}\n}}",
        json_escape(profile.vendor),
        json_escape(profile.model),
        json_escape(profile.codename),
        json_escape(profile.upstream_lineage_codename),
        json_escape(profile.soc_family),
        json_escape(profile.primary_abi),
        json_escape(profile.secondary_abi),
        json_escape(profile.aosp_tag),
        json_escape(profile.kernel_line),
        profile.static_partitions.system_bytes,
        profile.static_partitions.vendor_bytes,
    )
}

fn format_report_json(
    profile: &DeviceProfile,
    mem: &MemInfo,
    assessment: &MemoryAssessment,
    load: &LoadAverage,
    cpu_total_ticks: Option<u64>,
    max_thermal_mc: Option<i32>,
) -> String {
    let swap_json = match assessment.swap_used_percent {
        Some(pct) => format!("{pct:.2}"),
        None => "null".to_string(),
    };
    let cpu_json = match cpu_total_ticks {
        Some(ticks) => ticks.to_string(),
        None => "null".to_string(),
    };
    let thermal_json = match max_thermal_mc {
        Some(mc) => mc.to_string(),
        None => "null".to_string(),
    };
    format!(
        "{{\n  \"target\": {{\n    \"vendor\": \"{}\",\n    \"model\": \"{}\",\n    \"codename\": \"{}\",\n    \"upstream_lineage_codename\": \"{}\",\n    \"aosp_tag\": \"{}\",\n    \"kernel_line\": \"{}\"\n  }},\n  \"memory\": {{\n    \"total_kib\": {},\n    \"available_kib\": {},\n    \"used_kib\": {},\n    \"available_percent\": {:.2},\n    \"swap_used_percent\": {},\n    \"pressure\": \"{}\",\n    \"recommended_action\": \"{}\"\n  }},\n  \"loadavg\": {{\n    \"one_min\": {:.2},\n    \"five_min\": {:.2},\n    \"fifteen_min\": {:.2},\n    \"runnable_entities\": {},\n    \"total_entities\": {},\n    \"last_pid\": {}\n  }},\n  \"system\": {{\n    \"cpu_total_ticks\": {},\n    \"max_thermal_millicelsius\": {}\n  }}\n}}",
        json_escape(profile.vendor),
        json_escape(profile.model),
        json_escape(profile.codename),
        json_escape(profile.upstream_lineage_codename),
        json_escape(profile.aosp_tag),
        json_escape(profile.kernel_line),
        mem.total_kib,
        mem.available_kib,
        mem.used_kib(),
        assessment.available_percent,
        swap_json,
        assessment.level.as_str(),
        assessment.recommended_action.as_str(),
        load.one_min,
        load.five_min,
        load.fifteen_min,
        load.runnable_entities,
        load.total_entities,
        load.last_pid,
        cpu_json,
        thermal_json,
    )
}

fn format_camera_text() -> String {
    let mut out = String::from("camera_verification=untested_on_device\n4k_policy=excluded\n");
    for sensor in TULIP_SENSORS {
        let actuator = sensor.actuator.unwrap_or("none");
        out.push_str(&format!(
            "sensor={} mp={} actuator={}\n",
            sensor.model, sensor.megapixels, actuator
        ));
    }
    for mode in TULIP_VIDEO_MODES {
        for codec in [VideoCodec::Avc, VideoCodec::Hevc] {
            let res = evaluate_video_mode(mode, codec);
            let measured = match res.measured_max_fps {
                Some(fps) => fps.to_string(),
                None => "none".to_string(),
            };
            out.push_str(&format!(
                "mode={} codec={} priority={} planned={} in_profiles={} ceiling_pct={} measured_fps={} status={}\n",
                mode.label,
                codec.as_str(),
                mode.priority.as_str(),
                is_planned_novamp_mode(mode),
                mode.in_media_profiles,
                res.ceiling_percent,
                measured,
                res.status.as_str()
            ));
        }
    }
    if out.ends_with('\n') {
        out.pop();
    }
    out
}

fn format_camera_json() -> String {
    let mut sensors = Vec::with_capacity(TULIP_SENSORS.len());
    for sensor in TULIP_SENSORS {
        let actuator = match sensor.actuator {
            Some(name) => format!("\"{}\"", json_escape(name)),
            None => "null".to_string(),
        };
        sensors.push(format!(
            "    {{\"model\": \"{}\", \"megapixels\": {}, \"actuator\": {}}}",
            json_escape(sensor.model),
            sensor.megapixels,
            actuator
        ));
    }
    let mut modes = Vec::with_capacity(TULIP_VIDEO_MODES.len() * 2);
    for mode in TULIP_VIDEO_MODES {
        for codec in [VideoCodec::Avc, VideoCodec::Hevc] {
            let res = evaluate_video_mode(mode, codec);
            let measured = match res.measured_max_fps {
                Some(fps) => fps.to_string(),
                None => "null".to_string(),
            };
            modes.push(format!(
                "    {{\"label\": \"{}\", \"codec\": \"{}\", \"priority\": \"{}\", \"planned\": {}, \"in_media_profiles\": {}, \"macroblocks_per_sec\": {}, \"ceiling_percent\": {}, \"measured_max_fps\": {}, \"status\": \"{}\"}}",
                json_escape(mode.label),
                codec.as_str(),
                mode.priority.as_str(),
                is_planned_novamp_mode(mode),
                mode.in_media_profiles,
                res.macroblocks_per_sec,
                res.ceiling_percent,
                measured,
                res.status.as_str()
            ));
        }
    }
    format!(
        "{{\n  \"verification\": \"untested_on_device\",\n  \"four_k_policy\": \"excluded\",\n  \"sensors\": [\n{}\n  ],\n  \"modes\": [\n{}\n  ]\n}}",
        sensors.join(",\n"),
        modes.join(",\n")
    )
}

fn run() -> Result<(), String> {
    let opts = match parse_args(env::args().skip(1))? {
        Some(opts) => opts,
        None => {
            print_usage();
            return Ok(());
        }
    };

    let profile = &REDMI_NOTE_6_PRO;
    if opts.camera_profiles {
        let output = match opts.format {
            OutputFormat::Text => format_camera_text(),
            OutputFormat::Json => format_camera_json(),
        };
        println!("{output}");
        return Ok(());
    }

    if opts.device_only {
        let output = match opts.format {
            OutputFormat::Text => format_device_text(profile),
            OutputFormat::Json => format_device_json(profile),
        };
        println!("{output}");
        return Ok(());
    }

    let mem = read_meminfo(&opts.meminfo_path)
        .map_err(|err| format!("{}: {err}", opts.meminfo_path.display()))?;
    let assessment = MemoryPolicy::default()
        .evaluate(&mem)
        .map_err(|err| err.to_string())?;
    let load = read_loadavg(&opts.loadavg_path)
        .map_err(|err| format!("{}: {err}", opts.loadavg_path.display()))?;
    let cpu_total = read_proc_stat_cpu(&opts.stat_path).map(|s| s.total_ticks);
    let max_thermal = read_max_thermal_millicelsius(&opts.thermal_dir);

    let output = match opts.format {
        OutputFormat::Text => {
            format_report_text(profile, &mem, &assessment, &load, cpu_total, max_thermal)
        }
        OutputFormat::Json => {
            format_report_json(profile, &mem, &assessment, &load, cpu_total, max_thermal)
        }
    };
    println!("{output}");
    Ok(())
}

fn main() {
    if let Err(err) = run() {
        eprintln!("novamp-diag error: {err}");
        process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use novamp_core::diagnostics::{parse_loadavg, parse_meminfo};

    #[test]
    fn parses_cli_flags() {
        let opts = parse_args(vec![
            "--format".to_string(),
            "json".to_string(),
            "--device".to_string(),
        ])
        .expect("args should parse")
        .expect("not help");
        assert!(opts.device_only);
        assert_eq!(opts.format, OutputFormat::Json);
    }

    #[test]
    fn rejects_unknown_format() {
        assert!(parse_args(vec!["--format".to_string(), "xml".to_string()]).is_err());
    }

    #[test]
    fn formats_valid_json_escaping() {
        assert_eq!(json_escape("a\"b\\c\n"), "a\\\"b\\\\c\\n");
        let mem = parse_meminfo("MemTotal: 4000000 kB\nMemAvailable: 2000000 kB\n")
            .expect("meminfo fixture");
        let load = parse_loadavg("0.50 0.25 0.10 1/200 42").expect("loadavg fixture");
        let assessment = MemoryPolicy::default().evaluate(&mem).expect("policy");
        let json = format_report_json(&REDMI_NOTE_6_PRO, &mem, &assessment, &load, Some(100), None);
        assert!(json.contains("\"codename\": \"tulip\""));
        assert!(json.contains("\"pressure\": \"normal\""));
        assert!(json.contains("\"swap_used_percent\": null"));
        assert!(json.contains("\"cpu_total_ticks\": 100"));
        assert!(json.contains("\"max_thermal_millicelsius\": null"));
    }

    #[test]
    fn formats_camera_profiles_text_and_json() {
        let opts = parse_args(vec!["--camera-profiles".to_string()])
            .expect("args should parse")
            .expect("not help");
        assert!(opts.camera_profiles);
        let text = format_camera_text();
        assert!(text.contains("camera_verification=untested_on_device"));
        assert!(text.contains("4k_policy=excluded"));
        assert!(text.contains("sensor=S5K2L7 mp=12 actuator=AK7374"));
        assert!(text.contains("mode=720p30 codec=avc priority=fallback"));
        assert!(text.contains("mode=1080p60 codec=avc"));
        assert!(!text.contains("mode=2160p"));
        let json = format_camera_json();
        assert!(json.contains("\"verification\": \"untested_on_device\""));
        assert!(json.contains("\"four_k_policy\": \"excluded\""));
        assert!(json.contains("\"label\": \"1080p30\""));
        assert!(json.contains("\"label\": \"1440p30\""));
        assert!(!json.contains("2160p"));
    }
}
