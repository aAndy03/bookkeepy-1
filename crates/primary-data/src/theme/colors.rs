// SPDX-License-Identifier: GPL-3.0-or-later
//! Colors: palette + per-mode semantic roles (`data/theme/colors.toml`).

use super::*;

const COLORS_RAW: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../data/theme/colors.toml"
));

/// Raw `colors.toml`: primitives + per-mode role groups.
#[derive(Debug, Deserialize)]
struct ColorsFile {
    palette: PaletteRaw,
    theme: BTreeMap<Mode, BTreeMap<String, BTreeMap<String, String>>>,
}

/// Raw `[palette.*]` — flattened to `<group>-<step>` / `<hue>-<step>` aliases.
#[derive(Debug, Deserialize)]
struct PaletteRaw {
    neutral: BTreeMap<String, String>,
    alpha: BTreeMap<String, String>,
    hue: BTreeMap<String, BTreeMap<String, String>>,
}

/// The resolved color palette: alias → lowercase hex (e.g. `neutral-925` → `#111111`).
pub type Palette = BTreeMap<String, String>;

/// Semantic color roles of one theme mode, 1:1 with the TOKENS sheet §02.
/// Values in the file are `#hex` or `$alias`; [`ThemeColors::get`] returns the resolved
/// lowercase hex.
#[derive(Debug)]
pub struct ThemeColors {
    raw: BTreeMap<String, String>,
    resolved: OnceLock<BTreeMap<String, String>>,
}

impl ThemeColors {
    fn parse(groups: BTreeMap<String, BTreeMap<String, String>>) -> Self {
        let raw = groups.into_values().flatten().collect();
        Self {
            raw,
            resolved: OnceLock::new(),
        }
    }

    /// The raw (unresolved) role value — `#hex` or `$alias`.
    pub fn raw(&self, role: &str) -> Option<&str> {
        self.raw.get(role).map(|s| s.as_str())
    }

    /// The resolved role color as a lowercase `#rrggbb[aa]` hex; `None` if the role is
    /// absent or its alias does not resolve (corrupted data degrades, never panics).
    pub fn get(&self, role: &str) -> Option<&str> {
        let palette = palette();
        let resolved = self.resolved.get_or_init(|| {
            self.raw
                .iter()
                .filter_map(|(k, v)| {
                    let hex = resolve_color(v, palette)?;
                    Some((k.clone(), hex))
                })
                .collect()
        });
        resolved.get(role).map(|s| s.as_str())
    }

    /// Every role name defined for this mode.
    pub fn roles(&self) -> impl Iterator<Item = &str> {
        self.raw.keys().map(|s| s.as_str())
    }
}

/// Resolve a color value: `#hex` (normalized lowercase) or `$alias` into the palette.
pub(crate) fn resolve_color(value: &str, palette: &Palette) -> Option<String> {
    if let Some(alias) = value.strip_prefix('$') {
        return palette.get(alias).cloned();
    }
    if hex_ok(value) {
        return Some(value.to_ascii_lowercase());
    }
    None
}

/// Parsed `colors.toml`.
struct ColorsParsed {
    palette: Palette,
    themes: BTreeMap<Mode, ThemeColors>,
}

fn colors_parsed() -> &'static ColorsParsed {
    static FILE: OnceLock<ColorsParsed> = OnceLock::new();
    FILE.get_or_init(|| {
        let file: ColorsFile = toml::from_str(COLORS_RAW)
            .unwrap_or_else(|e| panic!("primary data theme/colors.toml failed to parse: {e}"));
        let mut palette = Palette::new();
        // neutral/alpha keys are already full aliases (neutral-925, white-a8, black-a60)
        for (k, v) in file.palette.neutral.iter().chain(&file.palette.alpha) {
            palette.insert(k.to_ascii_lowercase(), v.to_ascii_lowercase());
        }
        for (hue, steps) in &file.palette.hue {
            for (step, hex) in steps {
                palette.insert(format!("{hue}-{step}"), hex.to_ascii_lowercase());
            }
        }
        let themes = file
            .theme
            .into_iter()
            .map(|(mode, groups)| (mode, ThemeColors::parse(groups)))
            .collect();
        ColorsParsed { palette, themes }
    })
}

/// The resolved color palette (`[palette.*]` flattened: `neutral-925`, `white-a8`,
/// `orange-500`, …).
pub fn palette() -> &'static Palette {
    &colors_parsed().palette
}

/// Palette hue names in design-sheet order (NOT alphabetical — this is the SSOT for any
/// code that enumerates hues, e.g. the profile-accent swatches in onboarding).
pub const HUES: &[&str] = &[
    "orange", "lime", "cyan", "pink", "violet", "green", "red", "amber", "sand", "steel",
];

/// The base (500) step of every palette hue, in [`HUES`] order: `(hue, "#rrggbb")`.
/// This is the swatch palette for choosing a profile accent color — 1:1 with
/// `data/theme/colors.toml` `[palette.hue.*]`, never hardcoded (RULE-UI-005).
pub fn hue500_palette() -> Vec<(&'static str, &'static str)> {
    let p = palette();
    HUES.iter()
        .filter_map(|h| p.get(&format!("{h}-500")).map(|hex| (*h, hex.as_str())))
        .collect()
}

/// Semantic color roles of `mode` (dark is the design language's native theme).
pub fn colors(mode: Mode) -> &'static ThemeColors {
    colors_parsed().themes.get(&mode).unwrap_or_else(|| {
        panic!(
            "primary data theme/colors.toml has no theme {:?}",
            mode.as_str()
        )
    })
}

pub(crate) fn hex_ok(v: &str) -> bool {
    let h = v.strip_prefix('#').unwrap_or(v);
    (h.len() == 6 || h.len() == 8) && h.chars().all(|c| c.is_ascii_hexdigit())
}

/// Semantic roles every theme mode must define (TOKENS §02 — the sheet's full list).
pub(crate) const REQUIRED_ROLES: &[&str] = &[
    // surfaces
    "background",
    "surface",
    "surface-raised",
    "surface-sunken",
    "surface-overlay",
    "popover",
    "tooltip",
    "hud",
    "scrim",
    "sidebar",
    // text
    "foreground",
    "secondary-foreground",
    "muted-foreground",
    "subtle-foreground",
    "disabled-foreground",
    "placeholder",
    "sidebar-label",
    "tooltip-foreground",
    "primary-foreground",
    "link",
    "on-solid",
    // structure
    "border",
    "border-subtle",
    "border-strong",
    "divider",
    "input",
    "input-hover",
    "input-focus",
    "ring",
    "ring-accent",
    "selection",
    // interaction
    "control",
    "control-hover",
    "control-active",
    "control-selected",
    "ghost-hover",
    "ghost-active",
    "sidebar-hover",
    "sidebar-selected",
    "primary",
    "primary-hover",
    "primary-active",
    // icons
    "icon",
    "icon-muted",
    "icon-hover",
    "icon-selected",
    "icon-disabled",
    "icon-attention",
    // accent & status
    "accent",
    "accent-foreground",
    "accent-subtle",
    "success",
    "success-foreground",
    "success-subtle",
    "danger",
    "danger-foreground",
    "danger-subtle",
    "warning",
    "warning-foreground",
    "info",
    // money / time / board & loading / data
    "money-in",
    "money-out",
    "money-negative",
    "money-transfer",
    "money-pending",
    "money-forecast",
    "time-now",
    "time-past",
    "time-past-surface",
    "time-future",
    "time-future-surface",
    "board-bg",
    "board-dot",
    "board-region",
    "board-card",
    "board-connector",
    "board-note",
    "skeleton",
    "skeleton-highlight",
    "progress-track",
    "progress-fill",
    "spinner",
    "data-1",
    "data-2",
    "data-3",
    "data-4",
    "data-5",
    "data-6",
    "data-7",
    "data-8",
];
