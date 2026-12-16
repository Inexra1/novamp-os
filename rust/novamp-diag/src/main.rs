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

use novamp_core::device::{DeviceProfile, REDMI_NOTE_6_PRO};
use novamp_core::diagnostics::{read_loadavg, read_meminfo, LoadAverage, MemInfo};
use novamp_core::policy::{MemoryAssessment, MemoryPolicy};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OutputFormat {
    Text,
    Json,
}

#[derive(Debug)]
struct CliOptions {
    device_only: bool,
    meminfo_path: PathBuf,
    loadavg_path: PathBuf,
    format: OutputFormat,
}

impl Default for CliOptions {
    fn default() -> Self {
        Self {
            device_only: false,
            meminfo_path: PathBuf::from("/proc/meminfo"),
            loadavg_path: PathBuf::from("/proc/loadavg"),
            format: OutputFormat::Text,
        }
    }
}

fn print_usage() {
    println!(
        "\
novamp-diag — read-only diagnostics CLI for Novamp OS (Phase 1)

USAGE:
    novamp-diag [OPTIONS]

OPTIONS:
    --device           Print target device profile metadata only (does not read /proc)
    --meminfo <PATH>   Read meminfo from PATH instead of /proc/meminfo
    --loadavg <PATH>   Read loadavg from PATH instead of /proc/loadavg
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
) -> String {
    let swap_line = match assessment.swap_used_percent {
        Some(pct) => format!("{pct:.1}%"),
        None => "disabled".to_string(),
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
last_pid={}",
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
) -> String {
    let swap_json = match assessment.swap_used_percent {
        Some(pct) => format!("{pct:.2}"),
        None => "null".to_string(),
    };
    format!(
        "{{\n  \"target\": {{\n    \"vendor\": \"{}\",\n    \"model\": \"{}\",\n    \"codename\": \"{}\",\n    \"upstream_lineage_codename\": \"{}\",\n    \"aosp_tag\": \"{}\",\n    \"kernel_line\": \"{}\"\n  }},\n  \"memory\": {{\n    \"total_kib\": {},\n    \"available_kib\": {},\n    \"used_kib\": {},\n    \"available_percent\": {:.2},\n    \"swap_used_percent\": {},\n    \"pressure\": \"{}\",\n    \"recommended_action\": \"{}\"\n  }},\n  \"loadavg\": {{\n    \"one_min\": {:.2},\n    \"five_min\": {:.2},\n    \"fifteen_min\": {:.2},\n    \"runnable_entities\": {},\n    \"total_entities\": {},\n    \"last_pid\": {}\n  }}\n}}",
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

    let output = match opts.format {
        OutputFormat::Text => format_report_text(profile, &mem, &assessment, &load),
        OutputFormat::Json => format_report_json(profile, &mem, &assessment, &load),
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
        let json = format_report_json(&REDMI_NOTE_6_PRO, &mem, &assessment, &load);
        assert!(json.contains("\"codename\": \"tulip\""));
        assert!(json.contains("\"pressure\": \"normal\""));
        assert!(json.contains("\"swap_used_percent\": null"));
    }
}
