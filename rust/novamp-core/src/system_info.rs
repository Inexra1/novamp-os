// Copyright 2026 Novamp OS Contributors
// SPDX-License-Identifier: Apache-2.0

//! On-demand, read-only CPU and thermal snapshot parsers for Novamp OS.
//!
//! Designed strictly for on-demand diagnostics (zero background polling, zero process killing,
//! zero writes to `/proc` or `/sys`). Compatible with Rust MSRV `1.64.0` and zero external crates.

use std::fs;
use std::path::Path;

/// Aggregate CPU jiffies parsed from the first `cpu ` line of `/proc/stat`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CpuStatSnapshot {
    /// Total ticks across all reported CPU states.
    pub total_ticks: u64,
    /// Idle + iowait ticks.
    pub idle_ticks: u64,
}

/// Parses the aggregate `cpu ` line from `/proc/stat` text.
///
/// Returns `None` when no valid aggregate `cpu ` line with at least 4 numeric fields is present.
pub fn parse_proc_stat_cpu(contents: &str) -> Option<CpuStatSnapshot> {
    for line in contents.lines() {
        if !line.starts_with("cpu ") {
            continue;
        }
        let mut fields = line.split_whitespace().skip(1);
        let user = fields.next()?.parse::<u64>().ok()?;
        let nice = fields.next()?.parse::<u64>().ok()?;
        let system = fields.next()?.parse::<u64>().ok()?;
        let idle = fields.next()?.parse::<u64>().ok()?;
        let iowait = fields
            .next()
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(0);
        let mut total = user
            .saturating_add(nice)
            .saturating_add(system)
            .saturating_add(idle)
            .saturating_add(iowait);
        for extra in fields {
            if let Ok(val) = extra.parse::<u64>() {
                total = total.saturating_add(val);
            }
        }
        return Some(CpuStatSnapshot {
            total_ticks: total,
            idle_ticks: idle.saturating_add(iowait),
        });
    }
    None
}

/// Computes whole-percent CPU utilization (`0..=100`) between two snapshots.
///
/// Returns `None` if counters did not advance or moved backwards.
pub fn cpu_utilization_percent(prev: &CpuStatSnapshot, curr: &CpuStatSnapshot) -> Option<u32> {
    let total_delta = curr.total_ticks.checked_sub(prev.total_ticks)?;
    let idle_delta = curr.idle_ticks.checked_sub(prev.idle_ticks)?;
    if total_delta == 0 {
        return None;
    }
    let busy_delta = total_delta.saturating_sub(idle_delta);
    let pct = busy_delta.saturating_mul(100) / total_delta;
    Some(pct.min(100) as u32)
}

/// Reads `/proc/stat` (or a test fixture path) and parses the aggregate CPU snapshot.
pub fn read_proc_stat_cpu(path: &Path) -> Option<CpuStatSnapshot> {
    let raw = fs::read_to_string(path).ok()?;
    parse_proc_stat_cpu(&raw)
}

/// Parses a single thermal zone temperature reading in millidegrees Celsius.
///
/// Rejects empty, non-numeric, or clearly invalid sentinel values (`<= -40_000` or `>= 150_000`).
pub fn parse_thermal_temp_millicelsius(raw: &str) -> Option<i32> {
    let val = raw.trim().parse::<i32>().ok()?;
    if val <= -40_000 || val >= 150_000 {
        return None;
    }
    Some(val)
}

/// Scans `thermal_dir` (normally `/sys/class/thermal`) once and returns the highest valid
/// `thermal_zone*/temp` reading in millidegrees Celsius.
///
/// Returns `None` when the directory cannot be read or contains no valid zone readings.
pub fn read_max_thermal_millicelsius(thermal_dir: &Path) -> Option<i32> {
    let entries = fs::read_dir(thermal_dir).ok()?;
    let mut max_temp: Option<i32> = None;
    for entry in entries.flatten() {
        let name = entry.file_name();
        let name_str = match name.to_str() {
            Some(s) => s,
            None => continue,
        };
        if !name_str.starts_with("thermal_zone") {
            continue;
        }
        let temp_path = entry.path().join("temp");
        let raw = match fs::read_to_string(temp_path) {
            Ok(text) => text,
            Err(_) => continue,
        };
        if let Some(temp) = parse_thermal_temp_millicelsius(&raw) {
            max_temp = match max_temp {
                Some(cur) if cur >= temp => Some(cur),
                _ => Some(temp),
            };
        }
    }
    max_temp
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn parses_proc_stat_aggregate_line() {
        let fixture = "\
cpu  100 20 30 400 50 10 5 0 0 0
cpu0 50 10 15 200 25 5 2 0 0 0
";
        let snap = parse_proc_stat_cpu(fixture).expect("valid stat line");
        assert_eq!(snap.total_ticks, 615);
        assert_eq!(snap.idle_ticks, 450);
    }

    #[test]
    fn rejects_missing_or_short_proc_stat() {
        assert_eq!(parse_proc_stat_cpu("cpu0 1 2 3 4\n"), None);
        assert_eq!(parse_proc_stat_cpu("cpu  1 2 3\n"), None);
        assert_eq!(parse_proc_stat_cpu("intr 0\n"), None);
    }

    #[test]
    fn computes_cpu_utilization_delta() {
        let prev = CpuStatSnapshot {
            total_ticks: 1000,
            idle_ticks: 700,
        };
        let curr = CpuStatSnapshot {
            total_ticks: 1200,
            idle_ticks: 800,
        };
        assert_eq!(cpu_utilization_percent(&prev, &curr), Some(50));
        assert_eq!(cpu_utilization_percent(&curr, &prev), None);
        assert_eq!(cpu_utilization_percent(&prev, &prev), None);
    }

    #[test]
    fn parses_thermal_readings_and_rejects_sentinels() {
        assert_eq!(parse_thermal_temp_millicelsius("38500\n"), Some(38_500));
        assert_eq!(parse_thermal_temp_millicelsius("-273000"), None);
        assert_eq!(parse_thermal_temp_millicelsius("200000"), None);
        assert_eq!(parse_thermal_temp_millicelsius("bad"), None);
    }

    #[test]
    fn reads_max_thermal_from_fixture_dir() {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("novamp_thermal_test_{unique}"));
        let z0 = dir.join("thermal_zone0");
        let z1 = dir.join("thermal_zone1");
        let other = dir.join("cooling_device0");
        fs::create_dir_all(&z0).expect("mkdir z0");
        fs::create_dir_all(&z1).expect("mkdir z1");
        fs::create_dir_all(&other).expect("mkdir other");
        fs::write(z0.join("temp"), "36200\n").expect("write z0");
        fs::write(z1.join("temp"), "41800\n").expect("write z1");
        fs::write(other.join("temp"), "99000\n").expect("write other");

        let max = read_max_thermal_millicelsius(&dir);
        let _ = fs::remove_dir_all(&dir);
        assert_eq!(max, Some(41_800));
    }
}
