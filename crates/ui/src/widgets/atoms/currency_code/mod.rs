// SPDX-License-Identifier: GPL-3.0-or-later
//! The `currency-code` atom (M3-18): an ISO 4217 code rendered as a compact badge
//! (e.g. `RON`), validated against `data/currencies.toml` (RULE-DATA-002) so a code
//! that is not in the controlled set degrades to a muted `???` instead of panicking.

pub mod source;

pub use source::CurrencyCodeAtom;

/// The widget's `meta.toml` (RULE-UI-008), embedded for the gallery's version-history
/// panel — parse with the `toml` crate; `govern ui` validates schema + cross-refs.
pub const META_TOML: &str = include_str!("meta.toml");
