// SPDX-License-Identifier: GPL-3.0-or-later
//! The `notify` organism (M3-23, RULE-ERR-005): the gallery-visible face of the
//! shared `notify` helper — renders the toast-routed items of the global NotifyStack.

pub mod source;

pub use source::NotifyView;

/// The widget's `meta.toml` (RULE-UI-008), embedded for the gallery's version-history
/// panel — parse with the `toml` crate; `govern ui` validates schema + cross-refs.
pub const META_TOML: &str = include_str!("meta.toml");
