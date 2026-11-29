// SPDX-License-Identifier: GPL-3.0-or-later
//! The `text-input` atom (M3-19) with the `algebra` capability trait (RULE-INPUT-002):
//! a text field whose content may be an arithmetic expression (`+ - * /`, parentheses);
//! with the `algebra` trait enabled the widget shows the evaluated result inline
//! (`142,50 + 7,50 → 150,00`). The evaluator is a pure function in `algebra.rs`
//! (proptest-guarded); the live editor wiring lands with the transaction form (M4).

pub mod algebra;
pub mod source;
pub mod variant_algebra;

pub use source::TextInput;

/// The widget's `meta.toml` (RULE-UI-008), embedded for the gallery's version-history
/// panel — parse with the `toml` crate; `govern ui` validates schema + cross-refs.
pub const META_TOML: &str = include_str!("meta.toml");
