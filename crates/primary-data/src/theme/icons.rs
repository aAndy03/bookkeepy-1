// SPDX-License-Identifier: GPL-3.0-or-later
//! Icons (`data/theme/icons.toml`).

use super::*;

const ICONS_RAW: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../data/theme/icons.toml"
));

/// Parsed `icons.toml`.
#[derive(Debug, Deserialize)]
struct IconsFile {
    icons: IconsRaw,
}

#[derive(Debug, Deserialize)]
struct IconsRaw {
    set: String,
    rest: String,
    active: String,
    #[serde(rename = "hit-min-px")]
    hit_min_px: u32,
    #[serde(default)]
    size: BTreeMap<String, u32>,
}

/// Iconography tokens: the glyph set, state weights, size ladder, hit target.
#[derive(Debug, Clone)]
pub struct Icons {
    /// Glyph set (`phosphor`).
    pub set: String,
    /// Weight at rest (`regular`).
    pub rest: String,
    /// Weight for hover/pressed/selected/attention (`duotone`).
    pub active: String,
    /// Size ladder, px (`xs` … `xl`).
    pub size: BTreeMap<String, u32>,
    /// Minimum hit target, px.
    pub hit_min_px: u32,
}

/// Iconography tokens (`data/theme/icons.toml`).
pub fn icons() -> &'static Icons {
    static TOKENS: OnceLock<Icons> = OnceLock::new();
    TOKENS.get_or_init(|| {
        let file: IconsFile = toml::from_str(ICONS_RAW)
            .unwrap_or_else(|e| panic!("primary data theme/icons.toml failed to parse: {e}"));
        Icons {
            set: file.icons.set,
            rest: file.icons.rest,
            active: file.icons.active,
            size: file.icons.size,
            hit_min_px: file.icons.hit_min_px,
        }
    })
}
