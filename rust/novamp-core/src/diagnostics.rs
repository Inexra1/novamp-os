// Copyright 2026 Novamp OS Contributors
// SPDX-License-Identifier: Apache-2.0

//! Pure parsers and thin read-only Linux file readers for `/proc` and `/sys` diagnostics.

use std::fmt;
use std::fs;
use std::io;
use std::path::Path;

/// Minimum plausible thermal reading in millidegrees Celsius (-40.0 C).
const MIN_THERMAL_MILLICELSIUS: i32 = -40_000;
/// Maximum plausible thermal reading in millidegrees Celsius (150.0 C).
const MAX_THERMAL_MILLICELSIUS: i32 = 150_000;

/// Error returned when reading or parsing Linux diagnostic interfaces.
#[derive(Debug)]
pub enum DiagnosticsError {
    /// Underlying filesystem read failure.
    Io(io::Error),
    /// Malformed, incomplete, or out-of-range diagnostic content.
    Parse {
        /// Logical data source name (for example, `"/proc/meminfo"`).
        source: &'static str,
        /// Human-readable reason describing why parsing failed.
        detail: String,
    },
}

impl fmt::Display for DiagnosticsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DiagnosticsError::Io(err) => write!(f, "diagnostics I/O error: {err}"),
            DiagnosticsError::Parse { source, detail } => {
                write!(f, "failed to parse {source}: {detail}")
            }
        }
    }
}

impl std::error::Error for DiagnosticsError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            DiagnosticsError::Io(err) => Some(err),
            DiagnosticsError::Parse { .. } => None,
        }
    }
}

impl From<io::Error> for DiagnosticsError {
    fn from(err: io::Error) -> Self {
        DiagnosticsError::Io(err)
    }
}

/// Snapshot parsed from Linux `/proc/meminfo`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemInfo {
    /// Total usable RAM in KiB (`MemTotal`).
    pub total_kib: u64,
    /// Unused RAM in KiB (`MemFree`).
    pub free_kib: u64,
    /// Estimate of RAM available for starting new apps without swapping (`MemAvailable`).
    pub available_kib: u64,
    /// Block device buffer cache in KiB (`Buffers`).
    pub buffers_kib: u64,
    /// Page cache in KiB (`Cached`).
    pub cached_kib: u64,
    /// Total swap capacity in KiB (`SwapTotal`).
    pub swap_total_kib: u64,
    /// Unused swap space in KiB (`SwapFree`).
    pub swap_free_kib: u64,
}

impl MemInfo {
    /// Estimated used RAM in KiB (`total_kib - available_kib`, saturating at 0).
    pub fn used_kib(&self) -> u64 {
        self.total_kib.saturating_sub(self.available_kib)
    }

    /// Available memory as a percentage of total memory in `[0.0, 100.0]`.
    pub fn available_percent(&self) -> f64 {
        if self.total_kib == 0 {
            return 0.0;
        }
        let pct = (self.available_kib as f64 / self.total_kib as f64) * 100.0;
        pct.clamp(0.0, 100.0)
    }

    /// Used swap space in KiB (`swap_total_kib - swap_free_kib`, saturating at 0).
    pub fn swap_used_kib(&self) -> u64 {
        self.swap_total_kib.saturating_sub(self.swap_free_kib)
    }

    /// Used swap as a percentage of total swap, or `None` when swap is disabled (`swap_total_kib == 0`).
    pub fn swap_used_percent(&self) -> Option<f64> {
        if self.swap_total_kib == 0 {
            return None;
        }
        let pct = (self.swap_used_kib() as f64 / self.swap_total_kib as f64) * 100.0;
        Some(pct.clamp(0.0, 100.0))
    }
}

/// Parses Linux `/proc/meminfo` text into a [`MemInfo`] snapshot.
///
/// Requires `MemTotal` (non-zero) and `MemAvailable`. Optional counters default to `0` if absent.
pub fn parse_meminfo(input: &str) -> Result<MemInfo, DiagnosticsError> {
    let mut total_kib = None;
    let mut free_kib = None;
    let mut available_kib = None;
    let mut buffers_kib = 0_u64;
    let mut cached_kib = 0_u64;
    let mut swap_total_kib = 0_u64;
    let mut swap_free_kib = 0_u64;

    for raw_line in input.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        let (key, rest) = match line.split_once(':') {
            Some(pair) => pair,
            None => continue,
        };
        let value_token = match rest.split_whitespace().next() {
            Some(token) => token,
            None => continue,
        };
        match key {
            "MemTotal" | "MemFree" | "MemAvailable" | "Buffers" | "Cached" | "SwapTotal"
            | "SwapFree" => {
                let parsed = value_token
                    .parse::<u64>()
                    .map_err(|_| DiagnosticsError::Parse {
                        source: "/proc/meminfo",
                        detail: format!("invalid integer for {key}: {value_token:?}"),
                    })?;
                match key {
                    "MemTotal" => total_kib = Some(parsed),
                    "MemFree" => free_kib = Some(parsed),
                    "MemAvailable" => available_kib = Some(parsed),
                    "Buffers" => buffers_kib = parsed,
                    "Cached" => cached_kib = parsed,
                    "SwapTotal" => swap_total_kib = parsed,
                    "SwapFree" => swap_free_kib = parsed,
                    _ => {}
                }
            }
            _ => continue,
        }
    }

    let total_kib = total_kib.ok_or_else(|| DiagnosticsError::Parse {
        source: "/proc/meminfo",
        detail: "missing MemTotal field".to_string(),
    })?;
    if total_kib == 0 {
        return Err(DiagnosticsError::Parse {
            source: "/proc/meminfo",
            detail: "MemTotal must be greater than zero".to_string(),
        });
    }

    let available_kib = available_kib.ok_or_else(|| DiagnosticsError::Parse {
        source: "/proc/meminfo",
        detail: "missing MemAvailable field".to_string(),
    })?;
    let free_kib = free_kib.unwrap_or(0);

    Ok(MemInfo {
        total_kib,
        free_kib,
        available_kib,
        buffers_kib,
        cached_kib,
        swap_total_kib,
        swap_free_kib,
    })
}

/// Reads and parses a `/proc/meminfo`-formatted file.
pub fn read_meminfo(path: &Path) -> Result<MemInfo, DiagnosticsError> {
    let contents = fs::read_to_string(path)?;
    parse_meminfo(&contents)
}

/// Snapshot parsed from Linux `/proc/loadavg`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LoadAverage {
    /// 1-minute load average.
    pub one_min: f64,
    /// 5-minute load average.
    pub five_min: f64,
    /// 15-minute load average.
    pub fifteen_min: f64,
    /// Currently runnable kernel scheduling entities.
    pub runnable_entities: u32,
    /// Total existing kernel scheduling entities.
    pub total_entities: u32,
    /// PID of the most recently created process.
    pub last_pid: u32,
}

/// Parses a Linux `/proc/loadavg` line into a [`LoadAverage`] snapshot.
pub fn parse_loadavg(input: &str) -> Result<LoadAverage, DiagnosticsError> {
    let mut parts = input.split_whitespace();
    let one_s = parts.next().ok_or_else(|| DiagnosticsError::Parse {
        source: "/proc/loadavg",
        detail: "missing 1-minute load average".to_string(),
    })?;
    let five_s = parts.next().ok_or_else(|| DiagnosticsError::Parse {
        source: "/proc/loadavg",
        detail: "missing 5-minute load average".to_string(),
    })?;
    let fifteen_s = parts.next().ok_or_else(|| DiagnosticsError::Parse {
        source: "/proc/loadavg",
        detail: "missing 15-minute load average".to_string(),
    })?;
    let entities_s = parts.next().ok_or_else(|| DiagnosticsError::Parse {
        source: "/proc/loadavg",
        detail: "missing runnable/total entities field".to_string(),
    })?;
    let last_pid_s = parts.next().ok_or_else(|| DiagnosticsError::Parse {
        source: "/proc/loadavg",
        detail: "missing last PID field".to_string(),
    })?;

    let parse_load = |token: &str| -> Result<f64, DiagnosticsError> {
        let val = token.parse::<f64>().map_err(|_| DiagnosticsError::Parse {
            source: "/proc/loadavg",
            detail: format!("invalid load average: {token:?}"),
        })?;
        if !val.is_finite() || val < 0.0 {
            return Err(DiagnosticsError::Parse {
                source: "/proc/loadavg",
                detail: format!("load average must be finite and non-negative: {token:?}"),
            });
        }
        Ok(val)
    };

    let parse_u32 = |token: &str, label: &str| -> Result<u32, DiagnosticsError> {
        token.parse::<u32>().map_err(|_| DiagnosticsError::Parse {
            source: "/proc/loadavg",
            detail: format!("invalid {label}: {token:?}"),
        })
    };

    let (runnable_s, total_s) = match entities_s.split_once('/') {
        Some(pair) => pair,
        None => {
            return Err(DiagnosticsError::Parse {
                source: "/proc/loadavg",
                detail: format!("expected runnable/total format, got {entities_s:?}"),
            });
        }
    };

    let runnable_entities = parse_u32(runnable_s, "runnable entities count")?;
    let total_entities = parse_u32(total_s, "total entities count")?;
    let last_pid = parse_u32(last_pid_s, "last PID")?;

    Ok(LoadAverage {
        one_min: parse_load(one_s)?,
        five_min: parse_load(five_s)?,
        fifteen_min: parse_load(fifteen_s)?,
        runnable_entities,
        total_entities,
        last_pid,
    })
}

/// Reads and parses a `/proc/loadavg`-formatted file.
pub fn read_loadavg(path: &Path) -> Result<LoadAverage, DiagnosticsError> {
    let contents = fs::read_to_string(path)?;
    parse_loadavg(&contents)
}

/// Broad classification for a Linux sysfs thermal zone type string.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThermalKind {
    /// CPU cluster / core sensor.
    Cpu,
    /// GPU sensor.
    Gpu,
    /// Battery / charger sensor.
    Battery,
    /// Device skin / chassis sensor.
    Skin,
    /// Generic SoC / package sensor.
    Soc,
    /// Unrecognized or device-specific zone type.
    Other,
}

impl ThermalKind {
    /// Classifies a sysfs thermal zone `type` name heuristically without assuming fixed paths.
    pub fn classify(zone_type: &str) -> Self {
        let lower = zone_type.trim().to_ascii_lowercase();
        if lower.contains("cpu") || lower.contains("tsens") || lower.contains("kryo") {
            ThermalKind::Cpu
        } else if lower.contains("gpu") || lower.contains("adreno") {
            ThermalKind::Gpu
        } else if lower.contains("batt") || lower.contains("charger") || lower.contains("chg") {
            ThermalKind::Battery
        } else if lower.contains("skin") || lower.contains("xo-therm") || lower.contains("case") {
            ThermalKind::Skin
        } else if lower.contains("soc") || lower.contains("pkg") || lower.contains("pmic") {
            ThermalKind::Soc
        } else {
            ThermalKind::Other
        }
    }
}

/// Parsed temperature sample from a Linux sysfs thermal zone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThermalReading {
    /// Raw zone `type` identifier trimmed of surrounding whitespace.
    pub zone_type: String,
    /// Heuristic thermal category.
    pub kind: ThermalKind,
    /// Temperature reading in millidegrees Celsius.
    pub millicelsius: i32,
}

impl ThermalReading {
    /// Converts the reading to degrees Celsius.
    pub fn celsius(&self) -> f64 {
        self.millicelsius as f64 / 1000.0
    }
}

/// Parses a thermal zone `type` and `temp` (millidegrees Celsius) pair.
pub fn parse_thermal_temp(
    zone_type: &str,
    raw_temp: &str,
) -> Result<ThermalReading, DiagnosticsError> {
    let clean_type = zone_type.trim();
    if clean_type.is_empty() {
        return Err(DiagnosticsError::Parse {
            source: "sysfs thermal zone",
            detail: "zone type must not be empty".to_string(),
        });
    }
    let clean_temp = raw_temp.trim();
    let millicelsius = clean_temp
        .parse::<i32>()
        .map_err(|_| DiagnosticsError::Parse {
            source: "sysfs thermal zone",
            detail: format!("invalid millicelsius reading: {clean_temp:?}"),
        })?;

    if !(MIN_THERMAL_MILLICELSIUS..=MAX_THERMAL_MILLICELSIUS).contains(&millicelsius) {
        return Err(DiagnosticsError::Parse {
            source: "sysfs thermal zone",
            detail: format!("temperature out of plausible range: {millicelsius} mC"),
        });
    }

    Ok(ThermalReading {
        zone_type: clean_type.to_string(),
        kind: ThermalKind::classify(clean_type),
        millicelsius,
    })
}

/// Reads `type` and `temp` files from a single sysfs thermal zone directory.
pub fn read_thermal_zone(zone_dir: &Path) -> Result<ThermalReading, DiagnosticsError> {
    let zone_type = fs::read_to_string(zone_dir.join("type"))?;
    let raw_temp = fs::read_to_string(zone_dir.join("temp"))?;
    parse_thermal_temp(&zone_type, &raw_temp)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_MEMINFO: &str = "\
MemTotal:        3870000 kB
MemFree:          412000 kB
MemAvailable:    1935000 kB
Buffers:           98000 kB
Cached:          1420000 kB
SwapTotal:       2097152 kB
SwapFree:        1572864 kB
";

    #[test]
    fn parses_valid_meminfo_snapshot() {
        let info = parse_meminfo(SAMPLE_MEMINFO).expect("valid meminfo must parse");
        assert_eq!(info.total_kib, 3_870_000);
        assert_eq!(info.free_kib, 412_000);
        assert_eq!(info.available_kib, 1_935_000);
        assert_eq!(info.used_kib(), 1_935_000);
        assert!((info.available_percent() - 50.0).abs() < 1e-6);
        assert_eq!(info.swap_used_kib(), 524_288);
        assert!((info.swap_used_percent().expect("swap enabled") - 25.0).abs() < 1e-6);
    }

    #[test]
    fn handles_meminfo_without_swap_or_optional_fields() {
        let input = "MemTotal: 4000000 kB\nMemAvailable: 1000000 kB\n";
        let info = parse_meminfo(input).expect("minimal meminfo must parse");
        assert_eq!(info.free_kib, 0);
        assert_eq!(info.buffers_kib, 0);
        assert_eq!(info.cached_kib, 0);
        assert_eq!(info.swap_used_percent(), None);
        assert!((info.available_percent() - 25.0).abs() < 1e-6);
    }

    #[test]
    fn rejects_invalid_meminfo() {
        assert!(parse_meminfo("").is_err());
        assert!(parse_meminfo("MemTotal: 0 kB\nMemAvailable: 0 kB\n").is_err());
        assert!(parse_meminfo("MemTotal: 1000 kB\n").is_err());
        assert!(parse_meminfo("MemTotal: nope kB\nMemAvailable: 500 kB\n").is_err());
    }

    #[test]
    fn parses_valid_loadavg() {
        let avg = parse_loadavg("1.25 0.85 0.42 2/418 12345\n").expect("valid loadavg");
        assert!((avg.one_min - 1.25).abs() < 1e-6);
        assert!((avg.five_min - 0.85).abs() < 1e-6);
        assert!((avg.fifteen_min - 0.42).abs() < 1e-6);
        assert_eq!(avg.runnable_entities, 2);
        assert_eq!(avg.total_entities, 418);
        assert_eq!(avg.last_pid, 12_345);
    }

    #[test]
    fn rejects_invalid_loadavg() {
        assert!(parse_loadavg("1.0 0.5").is_err());
        assert!(parse_loadavg("-0.1 0.5 0.2 1/100 10").is_err());
        assert!(parse_loadavg("NaN 0.5 0.2 1/100 10").is_err());
        assert!(parse_loadavg("1.0 0.5 0.2 bad 10").is_err());
    }

    #[test]
    fn parses_and_classifies_thermal_readings() {
        let cpu = parse_thermal_temp("cpu-1-0-usr\n", "48500\n").expect("cpu thermal");
        assert_eq!(cpu.kind, ThermalKind::Cpu);
        assert!((cpu.celsius() - 48.5).abs() < 1e-6);

        let batt = parse_thermal_temp("battery", "32100").expect("battery thermal");
        assert_eq!(batt.kind, ThermalKind::Battery);

        let gpu = parse_thermal_temp("gpu-usr", "51000").expect("gpu thermal");
        assert_eq!(gpu.kind, ThermalKind::Gpu);

        let unknown = parse_thermal_temp("modem-adc", "30000").expect("other thermal");
        assert_eq!(unknown.kind, ThermalKind::Other);

        assert!(parse_thermal_temp("", "40000").is_err());
        assert!(parse_thermal_temp("cpu", "250000").is_err());
        assert!(parse_thermal_temp("cpu", "invalid").is_err());
    }
}
