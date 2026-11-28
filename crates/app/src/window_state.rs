// SPDX-License-Identifier: GPL-3.0-or-later
//! Window state persistence (M3-29/30): rect + display id stored in `ui_state` (kv),
//! restored on boot (multi-display aware: if the stored display is gone, fall back to
//! the primary), and written back debounced on move/resize/close. The pure decision
//! logic (`choose_display`, `Debouncer`) is unit-tested; the kv round-trip is tested
//! against a temp profile db.

use std::time::{Duration, Instant};

use bookkeepy_storage::api::conn::Db;
use bookkeepy_storage::kv;
use serde::{Deserialize, Serialize};

use crate::error::AppError;

/// The `ui_state` key for the window state.
pub const WINDOW_STATE_KEY: &str = "window.state";

/// A persisted window state (all values in logical px; display is an opaque id).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WindowState {
    /// Window origin x (logical px).
    pub x: f32,
    /// Window origin y (logical px).
    pub y: f32,
    /// Window width (logical px).
    pub w: f32,
    /// Window height (logical px).
    pub h: f32,
    /// Display id the window was on (opaque, from the OS via gpui).
    pub display: Option<String>,
}

/// One display the OS reports (pure data — the app fills it from gpui at runtime).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DisplayInfo {
    /// Opaque display id.
    pub id: String,
    /// Is this the primary display?
    pub primary: bool,
}

/// The display the window should open on, given the stored state and the displays
/// currently attached (M3-29). Stored display wins if still present; else primary;
/// else the first. Never panics on an empty list — returns `None` then.
pub fn choose_display<'a>(
    stored: Option<&str>,
    displays: &'a [DisplayInfo],
) -> Option<&'a DisplayInfo> {
    if let Some(id) = stored
        && let Some(d) = displays.iter().find(|d| d.id == id)
    {
        return Some(d);
    }
    displays.iter().find(|d| d.primary).or(displays.first())
}

/// Save the window state to `ui_state`.
pub fn save(db: &Db, state: &WindowState) -> Result<(), AppError> {
    let s = serde_json::to_string(state).map_err(|e| AppError::Cli(format!("encode: {e}")))?;
    kv::ui_set(db, WINDOW_STATE_KEY, &s)?;
    Ok(())
}

/// Load the window state from `ui_state` (`None` when never saved / unreadable).
pub fn load(db: &Db) -> Result<Option<WindowState>, AppError> {
    let Some(s) = kv::ui_get(db, WINDOW_STATE_KEY)? else {
        return Ok(None);
    };
    Ok(serde_json::from_str(&s).ok())
}

/// Debounced writer for move/resize events (M3-30): changes within the window are
/// coalesced; `flush_if_due(now)` returns the pending state when the debounce elapsed.
/// The clock is injectable for tests.
pub struct Debouncer {
    pending: Option<WindowState>,
    last_write: Instant,
    delay: Duration,
}

impl Debouncer {
    /// A debouncer with the given delay.
    pub fn new(delay: Duration) -> Self {
        Self {
            pending: None,
            last_write: Instant::now(),
            delay,
        }
    }

    /// Record a change (replaces any pending one).
    pub fn record(&mut self, state: WindowState) {
        self.pending = Some(state);
    }

    /// If a change is pending and the debounce delay elapsed since the last write,
    /// return it (to persist) and clear the pending slot.
    pub fn flush_if_due(&mut self, now: Instant) -> Option<WindowState> {
        let pending = self.pending.clone()?;
        if now.duration_since(self.last_write) >= self.delay {
            self.pending = None;
            self.last_write = now;
            Some(pending)
        } else {
            None
        }
    }

    /// Force-flush (on close): returns the pending state regardless of timing.
    pub fn flush(&mut self) -> Option<WindowState> {
        self.pending.take()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn displays() -> Vec<DisplayInfo> {
        vec![
            DisplayInfo {
                id: "d1".into(),
                primary: true,
            },
            DisplayInfo {
                id: "d2".into(),
                primary: false,
            },
        ]
    }

    #[test]
    fn choose_display_prefers_stored_then_primary() {
        let ds = displays();
        assert_eq!(
            choose_display(Some("d2"), &ds).map(|d| d.id.as_str()),
            Some("d2")
        );
        assert_eq!(
            choose_display(Some("gone"), &ds).map(|d| d.id.as_str()),
            Some("d1")
        );
        assert_eq!(choose_display(None, &ds).map(|d| d.id.as_str()), Some("d1"));
        assert!(choose_display(Some("d1"), &[]).is_none());
    }

    #[test]
    fn debouncer_coalesces_and_flushes() {
        let t0 = Instant::now();
        let mut d = Debouncer::new(Duration::from_millis(300));
        d.last_write = t0;
        let s1 = WindowState {
            x: 1.,
            y: 1.,
            w: 800.,
            h: 600.,
            display: None,
        };
        let s2 = WindowState {
            x: 2.,
            ..s1.clone()
        };
        d.record(s1.clone());
        d.record(s2.clone()); // coalesced: only the latest survives
        assert!(d.flush_if_due(t0 + Duration::from_millis(100)).is_none());
        assert_eq!(d.flush_if_due(t0 + Duration::from_millis(400)), Some(s2));
        assert!(d.flush_if_due(t0 + Duration::from_millis(500)).is_none());
        d.record(s1.clone());
        assert_eq!(d.flush(), Some(s1));
    }

    #[test]
    fn kv_roundtrip_window_state() {
        let dir = tempfile::tempdir().expect("tempdir");
        let db = Db::open(&dir.path().join("app.db")).expect("open db");
        assert!(load(&db).expect("load").is_none());
        let s = WindowState {
            x: 10.,
            y: 20.,
            w: 1280.,
            h: 800.,
            display: Some("d2".into()),
        };
        save(&db, &s).expect("save");
        assert_eq!(load(&db).expect("load"), Some(s));
    }
}
