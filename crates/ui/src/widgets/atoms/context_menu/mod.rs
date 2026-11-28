// SPDX-License-Identifier: GPL-3.0-or-later
//! The `context-menu` atom (M3-22, F21): the shared context-menu surface. `menu.rs`
//! is the pure open/highlight/select engine (keyboard-navigable); `source.rs` is the
//! widget; the `menu`/`context` variant renders entries in `variant_context.rs`.

pub mod menu;
pub mod source;
pub mod variant_context;

pub use menu::{MenuEntry, MenuState};
pub use source::{ContextMenu, entries_for};

/// The widget's `meta.toml` (RULE-UI-008), embedded for the gallery's version-history
/// panel — parse with the `toml` crate; `govern ui` validates schema + cross-refs.
pub const META_TOML: &str = include_str!("meta.toml");
