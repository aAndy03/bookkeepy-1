// SPDX-License-Identifier: GPL-3.0-or-later

//! `data/theme/` — the design-token directory scope (RULE-DATA-003, RULE-UI-005/007):
//! the "variables" of the Figma model (ADR-0017). ONE file per sub-concern
//! (`index.toml` lists them); the loader merges the whole scope and validates it.
//! The files are 1:1 with the design language's TOKENS sheet: color roles reference
//! primitives as "$neutral-925" aliases, resolved here. `bookkeepy-ui` bridges these
//! tokens into the gpui-kit `Theme` — no UI value is ever hardcoded in source
//! (RULE-DATA-001).

// M3-14 (RULE-DATA-005): the loader is split per token file — `data/theme/*.toml` maps
// 1:1 to the modules below; this file keeps `Mode`, the module wiring, and the re-exports
// (the public API `bookkeepy_primary_data::theme::*` is unchanged).
mod colors;
mod elevation;
mod icons;
mod index;
mod layout;
mod motion;
mod radii;
mod spacing;
#[cfg(test)]
mod tests;
mod typography;
mod validate;

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde::Deserialize;

use crate::PrimaryDataError;

pub use colors::{HUES, Palette, ThemeColors, colors, hue500_palette, palette};
pub use elevation::{Elevation, FocusRing, Shadow, ShadowsPub, elevation};
pub use icons::{Icons, icons};
pub use layout::{Layout, layout};
pub use motion::{Motion, motion};
pub use radii::{Radii, radii};
pub use spacing::{Inset, Spacing, spacing};
pub use typography::{FontStack, TextStyle, TypographyAux, TypographyFile, style, typography};
pub use validate::validate_structure;

/// Theme mode. Dark is the design language's native theme; light mirrors the same ramp.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    /// The designed native theme.
    Dark,
    /// Ramp inversion with identical functional hues.
    Light,
}

impl Mode {
    fn as_str(self) -> &'static str {
        match self {
            Mode::Dark => "dark",
            Mode::Light => "light",
        }
    }
}
