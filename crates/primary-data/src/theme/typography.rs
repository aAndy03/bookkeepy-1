// SPDX-License-Identifier: GPL-3.0-or-later
//! Typography: fonts + text styles (`data/theme/typography.toml`).

use super::*;

const TYPOGRAPHY_RAW: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../data/theme/typography.toml"
));

/// Parsed `typography.toml` (`[font]` + `[[style]]` + `[typography.*]`).
#[derive(Debug, Deserialize)]
pub struct TypographyFile {
    pub(crate) font: FontStack,
    pub(crate) style: Vec<TextStyle>,
    #[serde(default)]
    typography: TypographyAux,
}

/// `[typography.para]` + `[typography.measure]`.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct TypographyAux {
    #[serde(default)]
    para: BTreeMap<String, u32>,
    #[serde(default)]
    measure: BTreeMap<String, u32>,
}

impl TypographyFile {
    /// The font stacks (`[font]`): `ui` for surfaces, `mono` for numeric/code.
    pub fn fonts(&self) -> &FontStack {
        &self.font
    }

    /// Paragraph-gap tokens (`type-body-para` …), px.
    pub fn para_gaps(&self) -> &BTreeMap<String, u32> {
        &self.typography.para
    }

    /// Measure tokens (max line length: `narrow`/`body`/`wide`), px.
    pub fn measure(&self) -> &BTreeMap<String, u32> {
        &self.typography.measure
    }
}

/// The font stacks (`[font]`).
#[derive(Debug, Clone, Deserialize)]
pub struct FontStack {
    /// UI font stack (Inter first, as drawn).
    pub ui: String,
    /// Numeric/monospaced surface family.
    pub mono: String,
}

/// One named text style from `[[style]]`.
#[derive(Debug, Clone, Deserialize)]
pub struct TextStyle {
    /// Style id (SSOT name referenced by widgets).
    pub id: String,
    /// Font size, px.
    pub size_px: u32,
    /// Weight (400/500/600).
    pub weight: u32,
    /// Absolute line height, px (as drawn in the sheet).
    pub line_height_px: u32,
    /// Letter spacing, px (negative = tighter).
    pub letter_spacing_px: f32,
    /// `ui` or `mono`.
    pub font: String,
    /// Tabular figures (amounts) — aligned in columns.
    #[serde(default)]
    pub tabular: bool,
}

/// Typography: font stacks + named text styles.
pub fn typography() -> &'static TypographyFile {
    static TOKENS: OnceLock<TypographyFile> = OnceLock::new();
    TOKENS.get_or_init(|| {
        toml::from_str(TYPOGRAPHY_RAW)
            .unwrap_or_else(|e| panic!("primary data theme/typography.toml failed to parse: {e}"))
    })
}

/// Named text style by id (e.g. `body`, `amount`).
pub fn style(id: &str) -> Option<&'static TextStyle> {
    typography().style.iter().find(|s| s.id == id)
}
