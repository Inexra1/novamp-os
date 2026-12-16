// Copyright 2026 Novamp OS Contributors
// SPDX-License-Identifier: Apache-2.0

//! Advisory memory pressure evaluation primitives.
//!
//! This module does **not** terminate processes, write sysfs knobs, or replace Android's `lmkd`.
//! It computes deterministic pressure classifications and advisory recommendations for future
//! Binder/AIDL reporting and telemetry services.

use crate::diagnostics::MemInfo;

/// Classified system memory pressure level.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PressureLevel {
    /// Available memory is comfortably above thresholds.
    Normal,
    /// Available memory is tightening or swap utilization is elevated.
    Moderate,
    /// Available memory is below the critical threshold.
    Critical,
}

impl PressureLevel {
    /// Stable lowercase identifier for text and JSON reports.
    pub fn as_str(self) -> &'static str {
        match self {
            PressureLevel::Normal => "normal",
            PressureLevel::Moderate => "moderate",
            PressureLevel::Critical => "critical",
        }
    }
}

/// Non-invasive recommendation produced by [`MemoryPolicy::evaluate`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoryAction {
    /// No advisory action needed.
    None,
    /// Record diagnostic telemetry and surface a low-headroom notice.
    AdvisoryLog,
    /// Advise cooperative reclaim / cache trimming via framework APIs (`lmkd` stays authoritative).
    AdvisoryReclaim,
}

impl MemoryAction {
    /// Stable lowercase identifier for text and JSON reports.
    pub fn as_str(self) -> &'static str {
        match self {
            MemoryAction::None => "none",
            MemoryAction::AdvisoryLog => "advisory_log",
            MemoryAction::AdvisoryReclaim => "advisory_reclaim",
        }
    }
}

/// Configurable percentage thresholds for advisory memory pressure classification.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MemoryPolicy {
    /// Available memory percentage at or below which pressure becomes [`PressureLevel::Moderate`].
    pub moderate_available_pct: f64,
    /// Available memory percentage at or below which pressure becomes [`PressureLevel::Critical`].
    pub critical_available_pct: f64,
    /// Swap utilization percentage at or above which pressure escalates to at least `Moderate`.
    pub swap_warning_pct: f64,
}

impl Default for MemoryPolicy {
    fn default() -> Self {
        Self {
            moderate_available_pct: 20.0,
            critical_available_pct: 10.0,
            swap_warning_pct: 75.0,
        }
    }
}

/// Result of evaluating a [`MemInfo`] snapshot against a [`MemoryPolicy`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MemoryAssessment {
    /// Computed pressure level.
    pub level: PressureLevel,
    /// Advisory recommendation for callers.
    pub recommended_action: MemoryAction,
    /// Available memory percentage observed.
    pub available_percent: f64,
    /// Swap utilization percentage observed, if swap is configured.
    pub swap_used_percent: Option<f64>,
}

impl MemoryPolicy {
    /// Checks that policy thresholds are finite and sensibly ordered.
    pub fn validate(&self) -> Result<(), &'static str> {
        if !self.critical_available_pct.is_finite()
            || !self.moderate_available_pct.is_finite()
            || !self.swap_warning_pct.is_finite()
        {
            return Err("thresholds must be finite");
        }
        if self.critical_available_pct < 0.0 || self.moderate_available_pct > 100.0 {
            return Err("available memory thresholds must stay within 0..=100");
        }
        if self.critical_available_pct > self.moderate_available_pct {
            return Err("critical_available_pct must not exceed moderate_available_pct");
        }
        if !(0.0..=100.0).contains(&self.swap_warning_pct) {
            return Err("swap_warning_pct must stay within 0..=100");
        }
        Ok(())
    }

    /// Evaluates a parsed [`MemInfo`] snapshot against these thresholds.
    pub fn evaluate(&self, mem: &MemInfo) -> Result<MemoryAssessment, &'static str> {
        self.validate()?;
        let available_percent = mem.available_percent();
        let swap_used_percent = mem.swap_used_percent();
        let high_swap = swap_used_percent.map_or(false, |pct| pct >= self.swap_warning_pct);

        let (level, recommended_action) = if available_percent <= self.critical_available_pct {
            (PressureLevel::Critical, MemoryAction::AdvisoryReclaim)
        } else if available_percent <= self.moderate_available_pct || high_swap {
            (PressureLevel::Moderate, MemoryAction::AdvisoryLog)
        } else {
            (PressureLevel::Normal, MemoryAction::None)
        };

        Ok(MemoryAssessment {
            level,
            recommended_action,
            available_percent,
            swap_used_percent,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mem(total: u64, available: u64, swap_total: u64, swap_free: u64) -> MemInfo {
        MemInfo {
            total_kib: total,
            free_kib: available / 2,
            available_kib: available,
            buffers_kib: 0,
            cached_kib: 0,
            swap_total_kib: swap_total,
            swap_free_kib: swap_free,
        }
    }

    #[test]
    fn classifies_normal_moderate_and_critical_levels() {
        let policy = MemoryPolicy::default();

        let normal = policy
            .evaluate(&mem(4_000_000, 2_000_000, 1_000_000, 900_000))
            .expect("normal evaluation");
        assert_eq!(normal.level, PressureLevel::Normal);
        assert_eq!(normal.recommended_action, MemoryAction::None);

        let moderate = policy
            .evaluate(&mem(4_000_000, 720_000, 1_000_000, 900_000))
            .expect("moderate evaluation");
        assert_eq!(moderate.level, PressureLevel::Moderate);
        assert_eq!(moderate.recommended_action, MemoryAction::AdvisoryLog);

        let swap_pressure = policy
            .evaluate(&mem(4_000_000, 1_800_000, 1_000_000, 150_000))
            .expect("swap pressure evaluation");
        assert_eq!(swap_pressure.level, PressureLevel::Moderate);
        assert_eq!(swap_pressure.recommended_action, MemoryAction::AdvisoryLog);

        let critical = policy
            .evaluate(&mem(4_000_000, 300_000, 1_000_000, 500_000))
            .expect("critical evaluation");
        assert_eq!(critical.level, PressureLevel::Critical);
        assert_eq!(critical.recommended_action, MemoryAction::AdvisoryReclaim);
    }

    #[test]
    fn rejects_invalid_policy_thresholds() {
        let bad = MemoryPolicy {
            moderate_available_pct: 10.0,
            critical_available_pct: 25.0,
            swap_warning_pct: 75.0,
        };
        assert!(bad.validate().is_err());

        let bad_swap = MemoryPolicy {
            swap_warning_pct: 120.0,
            ..MemoryPolicy::default()
        };
        assert!(bad_swap.validate().is_err());
    }
}
