// SPDX-License-Identifier: GPL-3.0-or-later
//! The `timeline` organism (M3-21, F19, RULE-TL-001, ADR-0019): the centralized time
//! scope toolbar. `scope.rs` is the pure DST-safe scope-math engine (the SSOT for
//! day/week/month/trimester/year period math); `source.rs` is the widget; the
//! `compare` capability renders its lane in `variant_compare.rs`.

pub mod scope;
pub mod source;
pub mod variant_compare;
pub mod variant_timeline;

pub use scope::{CompareMode, CompareScope, TimeScope, TimelineView};
pub use source::Timeline;

/// The widget's `meta.toml` (RULE-UI-008), embedded for the gallery's version-history
/// panel — parse with the `toml` crate; `govern ui` validates schema + cross-refs.
pub const META_TOML: &str = include_str!("meta.toml");
