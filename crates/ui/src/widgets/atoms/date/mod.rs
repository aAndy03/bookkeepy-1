// SPDX-License-Identifier: GPL-3.0-or-later
//! The `date` atom (M3-18): a civil date rendered per the active locale's format
//! (en: `01/05/2026`, ro: `05.01.2026`) — the SSOT date display for ledger rows,
//! timeline ticks and forms. Never hardcodes a format string in call sites.

pub mod source;

pub use source::DateAtom;

/// The widget's `meta.toml` (RULE-UI-008), embedded for the gallery's version-history
/// panel — parse with the `toml` crate; `govern ui` validates schema + cross-refs.
pub const META_TOML: &str = include_str!("meta.toml");
