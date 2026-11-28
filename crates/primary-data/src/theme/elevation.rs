// SPDX-License-Identifier: GPL-3.0-or-later
//! Elevation: shadows + focus ring (`data/theme/elevation.toml`).

use super::colors::resolve_color;
use super::*;

const ELEVATION_RAW: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../data/theme/elevation.toml"
));

/// One shadow step from `elevation.toml`.
#[derive(Debug, Deserialize)]
pub struct Shadow {
    /// Blur radius, px.
    pub blur_px: u32,
    /// Vertical offset, px.
    pub offset_y_px: u32,
    /// Horizontal offset, px.
    pub offset_x_px: u32,
    /// Shadow color.
    pub color: String,
    /// Opacity, 0..=1.
    pub opacity: f32,
}

/// The two drawn shadow steps (`[shadow.popover]`, `[shadow.dialog]`).
#[derive(Debug, Deserialize)]
struct Shadows {
    popover: Shadow,
    dialog: Shadow,
}

/// The focus-ring spec (`[focus]` in `elevation.toml`) — color resolved to hex.
#[derive(Debug, Clone)]
pub struct FocusRing {
    /// Ring width, px (2 as drawn).
    pub ring_width_px: u32,
    /// Ring offset from the control, px (2 as drawn).
    pub ring_offset_px: u32,
    /// Ring color, resolved lowercase hex.
    pub color: String,
}

/// Elevation tokens: the two shadows, the z-index layers, the focus ring.
#[derive(Debug)]
pub struct Elevation {
    /// The two drawn shadows.
    pub shadow: ShadowsPub,
    /// Z-index layers (`flat` … `tooltip`).
    pub z: BTreeMap<String, u32>,
    /// Focus-ring spec.
    pub focus: FocusRing,
}

/// Public shadow pair (popover, dialog).
#[derive(Debug)]
pub struct ShadowsPub {
    /// Popover shadow: `0 8 24` black @ 60%.
    pub popover: Shadow,
    /// Dialog shadow: `0 16 48` black @ 60%.
    pub dialog: Shadow,
}

/// Parsed `elevation.toml`.
#[derive(Debug, Deserialize)]
struct ElevationFile {
    shadow: Shadows,
    #[serde(default)]
    z: BTreeMap<String, u32>,
    focus: FocusRaw,
}

#[derive(Debug, Deserialize)]
struct FocusRaw {
    ring_width_px: u32,
    ring_offset_px: u32,
    color: String,
}

/// Elevation tokens (`data/theme/elevation.toml`).
pub fn elevation() -> &'static Elevation {
    static TOKENS: OnceLock<Elevation> = OnceLock::new();
    TOKENS.get_or_init(|| {
        let file: ElevationFile = toml::from_str(ELEVATION_RAW)
            .unwrap_or_else(|e| panic!("primary data theme/elevation.toml failed to parse: {e}"));
        let color = resolve_color(&file.focus.color, palette())
            .unwrap_or_else(|| file.focus.color.to_ascii_lowercase());
        Elevation {
            shadow: ShadowsPub {
                popover: file.shadow.popover,
                dialog: file.shadow.dialog,
            },
            z: file.z,
            focus: FocusRing {
                ring_width_px: file.focus.ring_width_px,
                ring_offset_px: file.focus.ring_offset_px,
                color,
            },
        }
    })
}
