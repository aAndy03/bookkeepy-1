// SPDX-License-Identifier: GPL-3.0-or-later
//! First-run detection (M3-35, F17): the `ui_state` flag `onboarding.done` — when
//! absent, the app enters the onboarding flow (never blocking, RULE-UX-001). The flag
//! lives in the profile db; the profile registry having no profiles also means
//! first run (handled by the shell).

use bookkeepy_storage::api::conn::Db;
use bookkeepy_storage::kv;

use crate::error::AppError;

/// The `ui_state` key of the onboarding-done flag.
pub const ONBOARDING_DONE_KEY: &str = "onboarding.done";

/// Has onboarding completed for this profile?
pub fn is_first_run(db: &Db) -> Result<bool, AppError> {
    Ok(kv::ui_get(db, ONBOARDING_DONE_KEY)?.is_none())
}

/// Mark onboarding done.
pub fn mark_done(db: &Db) -> Result<(), AppError> {
    kv::ui_set(db, ONBOARDING_DONE_KEY, "1")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_run_then_done() {
        let dir = tempfile::tempdir().expect("tempdir");
        let db = Db::open(&dir.path().join("app.db")).expect("open db");
        assert!(is_first_run(&db).expect("check"));
        mark_done(&db).expect("mark");
        assert!(!is_first_run(&db).expect("check"));
    }
}
