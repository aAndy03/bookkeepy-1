// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

//! `bookkeepy-ui` — the ONE component set: gpui-kit styled components arranged by Atomic
//! Design, with Bookkeepy variants = capability-trait toggles linked to their SSOT source
//! (ADR-0017, doc 04 §4.9). Gallery-first: every component is built and approved in the
//! `gallery` binary before app use; the gallery is a harness over this crate, never a
//! second copy (RULE-UI-006).
//!
//! Theme: design tokens from `data/theme/` (loaded via the `primary-data` crate — never
//! hardcoded); strings: `data/locales` via the `i18n` crate; shortcuts: `data/shortcuts.toml`.
//! The UI layer talks only to `app-services::api`, the data layers, and `contracts`
//! (RULE-UI-004).

pub mod api;
pub mod assets;
pub mod capabilities;
pub mod fonts;
/// The i18n runtime over the active locale (M3-25): `tr`/`tr_with` with EN fallback.
pub mod i18n;
/// The design-language toolkit (token accessors + per-family preset modules, M3-02).
pub mod language;
/// App screens (M3-D): pure presenters + thin views over the widget layer.
pub mod screens;
/// Global UI state (M3-E): timeline scope + central filters, persisted via `ui_state`.
pub mod state;
/// User-facing surfaces + the shared `notify` helper (M3-23, RULE-ERR-005).
pub mod surfaces;
/// The UI test harness docs + window-less testing pattern (M3-26, doc 09 UI row).
pub mod testkit;
pub mod theme;
/// The capability-trait manager — the only mutation path for widget traits (RULE-UI-012).
pub mod traits;
/// Undo/redo stack for non-audited input state only (M3-24, RULE-UNDO-001).
pub mod undo;
pub mod widgets;
