// SPDX-License-Identifier: GPL-3.0-or-later
//! The UI test harness (M3-26, doc 09 UI row). Two layers, by design:
//!
//! 1. **Window-less view-logic tests (always available, incl. offline CI):** every
//!    widget keeps its behavior in a PURE engine module — `timeline::scope`,
//!    `context_menu::menu`, `table::selection`, `surfaces::routing`, `undo` — with no
//!    gpui types, unit-tested directly (`cargo test -p bookkeepy-ui`). Presenters follow
//!    the same rule: state + transitions in a plain struct, the `Render` impl is a thin
//!    projection. This is the primary harness and what runs in the local gate.
//! 2. **Headless-window tests (`#[gpui_kit::test]`)**: available when the
//!    `gpui-kit/test-support` feature resolves (CI with network); locally offline it
//!    does not resolve, so it is NOT part of the local gate. When used, it verifies
//!    real interaction (clicks/keys) on top of layer 1. Visual verification is always
//!    the gallery + RULE-UI-013 visual check — snapshots are not stored.
//!
//! Rule of thumb: if it can be expressed without a window, it MUST be (layer 1).

/// Example harness usage: pure engines compose and are asserted without a window.
#[cfg(test)]
mod tests {
    use crate::undo::UndoStack;
    use crate::widgets::organisms::timeline::scope::{TimeScope, TimelineView};

    #[test]
    fn harness_example_scope_plus_undo_compose_without_a_window() {
        let tz = jiff::tz::TimeZone::UTC;
        let scope = TimeScope::new(
            jiff::civil::Date::new(2026, 3, 29).unwrap_or_else(|_| unreachable!()),
            tz,
        )
        .with_view(TimelineView::Day);
        let (a, b) = scope.range();
        // UTC day is always 24 h — the DST cases live in scope.rs with Europe/Bucharest.
        assert_eq!((b - a).as_hours(), 24);

        let mut undo: UndoStack<String> = UndoStack::new();
        undo.record("draft".into());
        assert_eq!(undo.undo("draft!".into()).as_deref(), Some("draft"));
    }
}
