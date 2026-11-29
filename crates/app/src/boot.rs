// SPDX-License-Identifier: GPL-3.0-or-later
//! Boot plan + cold-start budget (M3-33, INV-LOAD-001): the canonical boot steps come
//! from `data/load-policies.toml [boot_sequence]` (SSOT — storage asserts its executed
//! steps are a subsequence). The app measures boot_ms and checks it against the
//! `cold_start_to_add_transaction` budget in `data/perf-budgets.toml`; exceeding `max`
//! is a diagnostic entry, never a crash (never-block, RULE-UX-001).

use bookkeepy_primary_data::{load_policies, perf_budgets};

use crate::error::AppError;

/// The cold-start budget id (INV-LOAD-001).
pub const COLD_START_BUDGET: &str = "cold_start_to_add_transaction";

/// The canonical boot steps (SSOT: `data/load-policies.toml [boot_sequence]`).
pub fn boot_steps() -> Vec<load_policies::BootStep> {
    load_policies::get().boot_sequence.steps.clone()
}

/// Boot progress tracker: steps complete in order; a step may fail non-fatally.
#[derive(Debug, Default)]
pub struct BootProgress {
    done: Vec<String>,
    failed: Vec<String>,
}

impl BootProgress {
    /// A fresh tracker.
    pub fn new() -> Self {
        Self::default()
    }

    /// Mark a step done.
    pub fn step_done(&mut self, id: &str) {
        self.done.push(id.to_string());
    }

    /// Mark a step failed (non-fatal — boot continues).
    pub fn step_failed(&mut self, id: &str) {
        self.failed.push(id.to_string());
    }

    /// Completed step ids.
    pub fn done(&self) -> &[String] {
        &self.done
    }

    /// Failed (non-fatal) step ids.
    pub fn failed(&self) -> &[String] {
        &self.failed
    }
}

/// Check `boot_ms` against the cold-start budget: `Ok` within target, `Err` when over
/// `max` (a diagnostic, never a crash).
pub fn check_cold_start_budget(boot_ms: u128) -> Result<(), AppError> {
    let budget = perf_budgets::get(COLD_START_BUDGET)
        .ok_or_else(|| AppError::Cli(format!("missing budget {COLD_START_BUDGET}")))?;
    if boot_ms > budget.max as u128 {
        return Err(AppError::Cli(format!(
            "cold start {boot_ms}ms exceeds max {}ms ({COLD_START_BUDGET})",
            budget.max
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boot_steps_come_from_primary_data_and_cover_the_canonical_order() {
        let steps = boot_steps();
        let ids: Vec<&str> = steps.iter().map(|s| s.id.as_str()).collect();
        for expected in [
            "single_instance",
            "diagnostics_logging",
            "registry",
            "profile_open",
            "window_restore",
            "jobs_resume",
        ] {
            assert!(ids.contains(&expected), "missing boot step {expected}");
        }
        // The executed storage steps must be a subsequence of the canonical list.
        let mut pos = 0;
        for s in bookkeepy_storage::api::session::BOOT_STEPS {
            while pos < ids.len() && ids[pos] != *s {
                pos += 1;
            }
            assert!(
                pos < ids.len(),
                "storage step {s} not in load-policies order"
            );
            pos += 1;
        }
    }

    #[test]
    fn budget_check_passes_under_max_and_fails_over_it() {
        let b = perf_budgets::get(COLD_START_BUDGET).expect("budget exists");
        assert!(check_cold_start_budget(b.target as u128).is_ok());
        assert!(check_cold_start_budget(b.max as u128).is_ok());
        assert!(check_cold_start_budget(b.max as u128 + 1).is_err());
    }

    #[test]
    fn progress_tracks_done_and_failed() {
        let mut p = BootProgress::new();
        p.step_done("registry");
        p.step_failed("rates_cache");
        p.step_done("settings");
        assert_eq!(p.done(), &["registry", "settings"]);
        assert_eq!(p.failed(), &["rates_cache"]);
    }
}
