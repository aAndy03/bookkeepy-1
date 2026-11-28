// SPDX-License-Identifier: GPL-3.0-or-later
//! Spacing scale + insets (`data/theme/spacing.toml`).

use super::*;

const SPACING_RAW: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../data/theme/spacing.toml"
));

/// Parsed `spacing.toml`.
#[derive(Debug, Deserialize)]
struct SpacingFile {
    spacing: SpacingRaw,
}

#[derive(Debug, Deserialize)]
struct SpacingRaw {
    grid: u32,
    #[serde(default)]
    scale: BTreeMap<String, u32>,
    #[serde(default)]
    gap: BTreeMap<String, u32>,
    #[serde(default)]
    inset: BTreeMap<String, Inset>,
}

/// One container inset (TOKENS §04): horizontal × vertical padding, px.
#[derive(Debug, Clone, Deserialize)]
pub struct Inset {
    /// Horizontal padding, px.
    pub h_px: u32,
    /// Vertical padding, px.
    pub v_px: u32,
}

/// The spacing tokens: 2px-grid scale, gap roles, container insets.
#[derive(Debug, Clone)]
pub struct Spacing {
    /// Base unit every scale token is a multiple of (2px).
    pub grid: u32,
    /// Scale ladder (`space-0.5` = 2px … `space-20` = 80px).
    pub scale: BTreeMap<String, u32>,
    /// Gap roles by relationship (`gap-hair` … `gap-page`).
    pub gap: BTreeMap<String, u32>,
    /// Container insets (`inset-chip` … `inset-card`).
    pub inset: BTreeMap<String, Inset>,
}

/// Spacing tokens (the scale + gap roles + insets).
pub fn spacing() -> &'static Spacing {
    static TOKENS: OnceLock<Spacing> = OnceLock::new();
    TOKENS.get_or_init(|| {
        let file: SpacingFile = toml::from_str(SPACING_RAW)
            .unwrap_or_else(|e| panic!("primary data theme/spacing.toml failed to parse: {e}"));
        Spacing {
            grid: file.spacing.grid,
            scale: file.spacing.scale,
            gap: file.spacing.gap,
            inset: file.spacing.inset,
        }
    })
}
