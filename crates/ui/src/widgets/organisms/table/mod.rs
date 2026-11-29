// SPDX-License-Identifier: GPL-3.0-or-later
//! The `table` organism (M3-20) with the `selectable` capability (F20 bulk selection):
//! rows render with a checkbox column and a bulk action bar when the trait is on. The
//! selection state lives in `selection.rs` (a pure, tested engine) owned by the caller;
//! the widget renders a snapshot and reports toggle requests through `on_toggle`.

pub mod selection;
pub mod source;
pub mod variant_selectable;

pub use source::{Table, TableRow};

/// The widget's `meta.toml` (RULE-UI-008), embedded for the gallery's version-history
/// panel — parse with the `toml` crate; `govern ui` validates schema + cross-refs.
pub const META_TOML: &str = include_str!("meta.toml");
