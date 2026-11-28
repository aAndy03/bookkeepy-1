// SPDX-License-Identifier: GPL-3.0-or-later
//! Layout (`data/theme/layout.toml`).

use super::*;

const LAYOUT_RAW: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../data/theme/layout.toml"
));

/// Parsed `layout.toml` (`[source]` + `[layout]`) — fixed shell geometry in px.
#[derive(Debug, Deserialize)]
struct LayoutFile {
    layout: Layout,
}

/// The fixed shell dimensions (`[layout]`) — px.
#[derive(Debug, Clone, Deserialize)]
pub struct Layout {
    /// Sidebar expanded width (ORGANISMS · 01).
    pub sidebar_expanded_px: u32,
    /// Sidebar collapsed-to-icons width (ORGANISMS · 01).
    pub sidebar_collapsed_px: u32,
    /// Sidebar trailing-edge divider/resize line width (ORGANISMS · 01).
    pub sidebar_divider_px: u32,
}

/// Fixed shell geometry (`data/theme/layout.toml`).
pub fn layout() -> &'static Layout {
    static TOKENS: OnceLock<Layout> = OnceLock::new();
    TOKENS.get_or_init(|| {
        let file: LayoutFile = toml::from_str(LAYOUT_RAW)
            .unwrap_or_else(|e| panic!("primary data theme/layout.toml failed to parse: {e}"));
        file.layout
    })
}
