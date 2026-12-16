// Copyright 2026 Novamp OS Contributors
// SPDX-License-Identifier: Apache-2.0

//! Read-only Android 13 Binder diagnostics service (`org.novamp.diagnostics.INovampDiagnostics`).
//!
//! Safety invariants (ADR-0005 / ADR-0007):
//! - `#![forbid(unsafe_code)]`
//! - On-demand reads only (zero background polling threads or wake locks).
//! - Zero process killing, cache clearing, or `/proc/sys` writes.
//! - Runs under unprivileged `user system` / `group system readproc` with enforcing SELinux.
//!
//! STATUS: Phase 4 Soong-only implementation — NOT yet compiled against AOSP 13 `libbinder_rs`
//! (no AOSP build host available). Business logic lives in `novamp_core` and is unit-tested via
//! Cargo CI.

#![forbid(unsafe_code)]

use std::path::Path;
use std::sync::Mutex;

use binder::{BinderFeatures, Interface, Result as BinderResult, Status, StatusCode};
use novamp_core::device::REDMI_NOTE_6_PRO;
use novamp_core::diagnostics::{read_loadavg, read_meminfo};
use novamp_core::policy::{MemoryPolicy, MemoryPressure};
use novamp_core::system_info::{
    cpu_utilization_percent, read_max_thermal_millicelsius, read_proc_stat_cpu, CpuStatSnapshot,
};
use org_novamp_diagnostics::aidl::org::novamp::diagnostics::INovampDiagnostics::{
    BnNovampDiagnostics, INovampDiagnostics,
};

const SERVICE_NAME: &str = "org.novamp.diagnostics.INovampDiagnostics/default";
const MEMINFO_PATH: &str = "/proc/meminfo";
const LOADAVG_PATH: &str = "/proc/loadavg";
const STAT_PATH: &str = "/proc/stat";
const THERMAL_DIR: &str = "/sys/class/thermal";

struct NovampDiagnosticsService {
    prev_cpu: Mutex<Option<CpuStatSnapshot>>,
}

impl NovampDiagnosticsService {
    fn new() -> Self {
        Self {
            prev_cpu: Mutex::new(None),
        }
    }
}

impl Interface for NovampDiagnosticsService {}

impl INovampDiagnostics for NovampDiagnosticsService {
    fn getTargetCodename(&self) -> BinderResult<String> {
        Ok(REDMI_NOTE_6_PRO.codename.to_string())
    }

    fn getAvailableMemoryPercent(&self) -> BinderResult<i32> {
        let mem = read_meminfo(Path::new(MEMINFO_PATH))
            .map_err(|_| Status::new_service_specific_error(1, None))?;
        let pct = MemoryPolicy::default()
            .evaluate(&mem)
            .map_err(|_| Status::new_service_specific_error(2, None))?
            .available_percent;
        Ok(pct.round().clamp(0.0, 100.0) as i32)
    }

    fn getMemoryPressureLevel(&self) -> BinderResult<i32> {
        let mem = read_meminfo(Path::new(MEMINFO_PATH))
            .map_err(|_| Status::new_service_specific_error(1, None))?;
        let level = MemoryPolicy::default()
            .evaluate(&mem)
            .map_err(|_| Status::new_service_specific_error(2, None))?
            .level;
        let code = match level {
            MemoryPressure::Normal => 0,
            MemoryPressure::Elevated => 1,
            MemoryPressure::Critical => 2,
        };
        Ok(code)
    }

    fn getLoadAverageSummary(&self) -> BinderResult<String> {
        let load = read_loadavg(Path::new(LOADAVG_PATH))
            .map_err(|_| Status::new_service_specific_error(3, None))?;
        Ok(format!(
            "{:.2} {:.2} {:.2} {}/{}",
            load.one_min,
            load.five_min,
            load.fifteen_min,
            load.runnable_entities,
            load.total_entities
        ))
    }

    fn getMaxThermalMillicelsius(&self) -> BinderResult<i32> {
        Ok(read_max_thermal_millicelsius(Path::new(THERMAL_DIR)).unwrap_or(-1))
    }

    fn getCpuUtilizationPercent(&self) -> BinderResult<i32> {
        let curr = match read_proc_stat_cpu(Path::new(STAT_PATH)) {
            Some(snap) => snap,
            None => return Ok(-1),
        };
        let mut guard = self
            .prev_cpu
            .lock()
            .map_err(|_| Status::from(StatusCode::FAILED_TRANSACTION))?;
        let pct = guard
            .as_ref()
            .and_then(|prev| cpu_utilization_percent(prev, &curr))
            .map(|v| v as i32)
            .unwrap_or(-1);
        *guard = Some(curr);
        Ok(pct)
    }
}

fn main() {
    binder::ProcessState::start_thread_pool();
    let service = BnNovampDiagnostics::new_binder(
        NovampDiagnosticsService::new(),
        BinderFeatures::default(),
    );
    binder::add_service(SERVICE_NAME, service.as_binder())
        .expect("failed to register INovampDiagnostics binder service");
    binder::ProcessState::join_thread_pool();
}
