// SPDX-License-Identifier: GPL-3.0-or-later
//! Radii (`data/theme/radii.toml`).

use super::*;

const RADII_RAW: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../data/theme/radii.toml"
));

/// Parsed `radii.toml`.
#[derive(Debug, Deserialize)]
struct RadiiFile {
    radii: RadiiRaw,
}

#[derive(Debug, Deserialize)]
struct RadiiRaw {
    tiers: BTreeMap<String, u32>,
    #[serde(default)]
    roles: BTreeMap<String, String>,
}

/// The radius tokens: named tiers (px) + roles resolved to their tier's px.
#[derive(Debug, Clone)]
pub struct Radii {
    /// Radius tiers (`xs` … `viewport`, `full`).
    pub tiers: BTreeMap<String, u32>,
    /// Role assignments resolved to px (`control`, `card`, `dialog`, …).
    pub roles: BTreeMap<String, u32>,
}

/// Corner-radius tokens.
pub fn radii() -> &'static Radii {
    static TOKENS: OnceLock<Radii> = OnceLock::new();
    TOKENS.get_or_init(|| {
        let file: RadiiFile = toml::from_str(RADII_RAW)
            .unwrap_or_else(|e| panic!("primary data theme/radii.toml failed to parse: {e}"));
        let roles = file
            .radii
            .roles
            .iter()
            .filter_map(|(role, tier)| file.radii.tiers.get(tier).map(|px| (role.clone(), *px)))
            .collect();
        Radii {
            tiers: file.radii.tiers,
            roles,
        }
    })
}
