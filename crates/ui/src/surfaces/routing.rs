// SPDX-License-Identifier: GPL-3.0-or-later
//! Severity → surface routing (RULE-ERR-005, M3-23): the pure mapping every screen
//! gets for free through the shared `notify` helper — `warning` → toast, `error` →
//! dialog (app continues), `fatal` → dialog with Copy diagnostic
//! (`bookkeepy-diagnostic@1`). Pure and unit-tested; the surfaces themselves live in
//! `toast.rs` / `dialog.rs` / `sheet.rs`.

/// How severe a user-facing message is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    /// Non-blocking notice → toast.
    Warning,
    /// Recoverable failure → dialog; the app continues (never-block, RULE-UX-001).
    Error,
    /// Fatal → dialog with Copy diagnostic bundle.
    Fatal,
}

/// Which surface a severity routes to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    /// Auto-dismissing toast (bottom corner stack).
    Toast,
    /// Modal-less dialog; app continues.
    Dialog,
    /// Dialog carrying the Copy-diagnostic action (`bookkeepy-diagnostic@1`).
    FatalDialog,
}

/// The RULE-ERR-005 mapping.
pub fn route(severity: Severity) -> Route {
    match severity {
        Severity::Warning => Route::Toast,
        Severity::Error => Route::Dialog,
        Severity::Fatal => Route::FatalDialog,
    }
}

/// Does this route keep the app interactive (no scrim)?
pub fn is_non_blocking(route: Route) -> bool {
    matches!(route, Route::Toast)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn severity_routes_per_rule_err_005() {
        assert_eq!(route(Severity::Warning), Route::Toast);
        assert_eq!(route(Severity::Error), Route::Dialog);
        assert_eq!(route(Severity::Fatal), Route::FatalDialog);
    }

    #[test]
    fn only_toast_is_non_blocking() {
        assert!(is_non_blocking(Route::Toast));
        assert!(!is_non_blocking(Route::Dialog));
        assert!(!is_non_blocking(Route::FatalDialog));
    }
}
