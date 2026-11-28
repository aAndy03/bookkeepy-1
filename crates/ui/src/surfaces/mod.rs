// SPDX-License-Identifier: GPL-3.0-or-later
//! User-facing surfaces + the shared `notify` helper (M3-23, RULE-ERR-005): toast /
//! dialog / sheet, routed by severity from ONE place so every screen behaves the same.
//! Engines never render surfaces directly — they call `notify::notify`.

pub mod dialog;
pub mod notify;
pub mod routing;
pub mod sheet;
pub mod toast;

pub use dialog::DialogSurface;
pub use notify::{Notification, NotifyStack, dismiss, notify, stack};
pub use routing::{Route, Severity, route};
pub use sheet::SheetSurface;
pub use toast::ToastOverlay;
