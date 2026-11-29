// SPDX-License-Identifier: GPL-3.0-or-later
//! `ui_state` / `settings` presenters (M3-59, doc 05 §5.14, RULE-STATE-001): the UI
//! persists session state (timeline scope, central filters, window state) as plain
//! string values in the profile db. The SQL lives in `bookkeepy-storage::api::kv` (S3);
//! this module only wraps with AppError mapping (RULE-UI-004).

use bookkeepy_storage::Db;
use bookkeepy_storage::kv;

use super::app::AppError;

/// Well-known `ui_state` keys (SSOT for the keys the ui layer persists, M3-59).
pub mod keys {
    /// Timeline scope (`ui.state::TimelineScope` encoded string).
    pub const TIMELINE_SCOPE: &str = "ui.timeline.scope";
    /// Central filters (`ui.state::Filters` encoded string).
    pub const FILTERS: &str = "ui.filters";
    /// Window geometry (already used by the app's window_state, M3-35).
    pub const WINDOW: &str = "window.state";
}

/// Read a `ui_state` value (`None` when unset).
pub fn ui_get(db: &Db, key: &str) -> Result<Option<String>, AppError> {
    Ok(kv::ui_get(db, key)?)
}

/// Write a `ui_state` value (upsert, atomic at the storage layer).
pub fn ui_set(db: &Db, key: &str, value: &str) -> Result<(), AppError> {
    Ok(kv::ui_set(db, key, value)?)
}

/// Remove a `ui_state` key (the "clear" affordance of M3-59).
pub fn ui_clear(db: &Db, key: &str) -> Result<(), AppError> {
    Ok(kv::ui_clear(db, key)?)
}

/// Resolve a setting: stored override wins, else `default` (the caller passes the
/// `data/settings-defaults.toml` value — that file is the SSOT, storage keeps deltas
/// only, and app-services deliberately does not depend on primary-data).
pub fn settings_resolve(db: &Db, key: &str, default: &str) -> Result<String, AppError> {
    Ok(kv::settings_resolve(db, key, default)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ui_state_round_trip_and_clear() {
        let dir = tempfile::tempdir().expect("tempdir");
        let db = Db::open(&dir.path().join("app.db")).expect("open");
        assert_eq!(ui_get(&db, keys::TIMELINE_SCOPE).unwrap(), None);
        ui_set(&db, keys::TIMELINE_SCOPE, "v1|view=month|focus=2026-10-19").unwrap();
        assert_eq!(
            ui_get(&db, keys::TIMELINE_SCOPE).unwrap().as_deref(),
            Some("v1|view=month|focus=2026-10-19")
        );
        ui_set(&db, keys::TIMELINE_SCOPE, "v1|view=week").unwrap(); // upsert
        assert_eq!(
            ui_get(&db, keys::TIMELINE_SCOPE).unwrap().as_deref(),
            Some("v1|view=week")
        );
        ui_clear(&db, keys::TIMELINE_SCOPE).unwrap();
        assert_eq!(ui_get(&db, keys::TIMELINE_SCOPE).unwrap(), None);
    }

    #[test]
    fn settings_resolve_falls_back_to_defaults_ssot() {
        let dir = tempfile::tempdir().expect("tempdir");
        let db = Db::open(&dir.path().join("app.db")).expect("open");
        // `timezone` default in data/settings-defaults.toml is "" (system tz).
        assert_eq!(settings_resolve(&db, "timezone", "").unwrap(), "");
    }
}
