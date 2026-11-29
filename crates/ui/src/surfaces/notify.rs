// SPDX-License-Identifier: GPL-3.0-or-later
//! The shared `notify` helper (M3-23, RULE-ERR-005): the ONLY way engines surface
//! user-facing messages, so every screen behaves identically. `notify` routes by
//! severity (`routing.rs`) and pushes onto the global `NotifyStack`; warning toasts
//! render in the `ToastOverlay`, error/fatal wait for a dialog surface the app mounts.

use gpui_kit::{App, Global};

use super::routing::{Route, Severity, route};

/// One user-facing notification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notification {
    /// Severity (drives the route).
    pub severity: Severity,
    /// Registered BK-code, if any (RULE-ERR-002) — shown in the surface.
    pub code: Option<&'static str>,
    /// Localized message (already translated by the caller via `i18n::t`).
    pub message: String,
}

impl Notification {
    /// A warning toast.
    pub fn warning(message: impl Into<String>) -> Self {
        Self {
            severity: Severity::Warning,
            code: None,
            message: message.into(),
        }
    }

    /// An error dialog with a BK-code.
    pub fn error(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            severity: Severity::Error,
            code: Some(code),
            message: message.into(),
        }
    }

    /// A fatal dialog (carries Copy diagnostic in the surface).
    pub fn fatal(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            severity: Severity::Fatal,
            code: Some(code),
            message: message.into(),
        }
    }

    /// Where this notification routes (RULE-ERR-005).
    pub fn route(&self) -> Route {
        route(self.severity)
    }
}

/// The global stack of active notifications (single writer: `notify`).
#[derive(Default)]
pub struct NotifyStack {
    items: Vec<Notification>,
}

impl Global for NotifyStack {}

impl NotifyStack {
    /// Active notifications, oldest first.
    pub fn items(&self) -> &[Notification] {
        &self.items
    }

    /// The toast-visible items (warnings only — RULE-ERR-005).
    pub fn toasts(&self) -> impl Iterator<Item = &Notification> {
        self.items.iter().filter(|n| n.route() == Route::Toast)
    }
}

/// Ensure the global stack exists (the app shell sets it at boot; the gallery may not —
/// `global_mut` panics on a missing global, so lazily install the default instead).
fn ensure_stack(cx: &mut App) {
    if cx.try_global::<NotifyStack>().is_none() {
        cx.set_global(NotifyStack::default());
    }
}

/// Push a notification onto the global stack (the shared `notify` helper).
pub fn notify(cx: &mut App, n: Notification) {
    ensure_stack(cx);
    cx.global_mut::<NotifyStack>().items.push(n);
    cx.refresh_windows();
}

/// Dismiss the notification at `index` (toast close button / dialog OK).
pub fn dismiss(cx: &mut App, index: usize) {
    ensure_stack(cx);
    let stack = cx.global_mut::<NotifyStack>();
    if index < stack.items.len() {
        stack.items.remove(index);
    }
    cx.refresh_windows();
}

/// Read the stack (rendering).
pub fn stack(cx: &App) -> Vec<Notification> {
    cx.try_global::<NotifyStack>()
        .map(|s| s.items().to_vec())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constructors_carry_severity_and_code() {
        let w = Notification::warning("disk almost full");
        assert_eq!(w.route(), Route::Toast);
        assert_eq!(w.code, None);
        let e = Notification::error("BK-STORE-0001", "cannot open");
        assert_eq!(e.route(), Route::Dialog);
        assert_eq!(e.code, Some("BK-STORE-0001"));
        let f = Notification::fatal("BK-APP-0001", "crash");
        assert_eq!(f.route(), Route::FatalDialog);
    }
}
