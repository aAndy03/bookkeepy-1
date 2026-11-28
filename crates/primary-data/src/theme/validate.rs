// SPDX-License-Identifier: GPL-3.0-or-later
//! Cross-file structural validation of the theme scope.

use super::colors::{REQUIRED_ROLES, hex_ok};
use super::index::index;
use super::*;

/// Structural + semantic validation (RULE-DATA-002: scope index ↔ files agree).
pub fn validate_structure() -> Result<(), PrimaryDataError> {
    let idx = index();
    if idx.meta.themes != vec![Mode::Dark, Mode::Light] {
        return Err(PrimaryDataError::Invalid(
            "theme/index.toml must ship themes = [\"dark\", \"light\"]".into(),
        ));
    }
    let pal = palette();
    for (alias, value) in pal {
        if !hex_ok(value) {
            return Err(PrimaryDataError::Invalid(format!(
                "theme/colors.toml palette.{alias} is not a #rrggbb[aa] value: {value:?}"
            )));
        }
    }
    for mode in [Mode::Dark, Mode::Light] {
        let map = colors(mode);
        for role in REQUIRED_ROLES {
            match map.get(role) {
                Some(hex) if hex_ok(hex) => {}
                _ => {
                    return Err(PrimaryDataError::Invalid(format!(
                        "theme/colors.toml theme.{}.{} must resolve to a #rrggbb[aa] value (raw {:?})",
                        mode.as_str(),
                        role,
                        map.raw(role)
                    )));
                }
            }
        }
    }
    if colors(Mode::Dark).get("accent") != colors(Mode::Light).get("accent") {
        return Err(PrimaryDataError::Invalid(
            "theme/colors.toml the light theme must keep the dark theme's accent hue".into(),
        ));
    }
    let s = spacing();
    if s.grid == 0 {
        return Err(PrimaryDataError::Invalid(
            "theme/spacing.toml grid must be > 0".into(),
        ));
    }
    for (name, v) in s.scale.iter().chain(s.gap.iter()) {
        if *v == 0 || v % s.grid != 0 {
            return Err(PrimaryDataError::Invalid(format!(
                "theme/spacing.toml {name}={v} must be a positive multiple of grid {}",
                s.grid
            )));
        }
    }
    for (name, inset) in &s.inset {
        if inset.h_px == 0 || inset.v_px == 0 {
            return Err(PrimaryDataError::Invalid(format!(
                "theme/spacing.toml inset.{name} h_px/v_px must be > 0"
            )));
        }
    }
    let r = radii();
    if r.tiers.is_empty() {
        return Err(PrimaryDataError::Invalid(
            "theme/radii.toml must define tiers".into(),
        ));
    }
    for (name, v) in &r.tiers {
        if *v == 0 {
            return Err(PrimaryDataError::Invalid(format!(
                "theme/radii.toml tier {name} must be > 0"
            )));
        }
    }
    for role in [
        "control", "row", "chip", "tooltip", "hud", "popover", "card", "dialog",
    ] {
        if !r.roles.contains_key(role) {
            return Err(PrimaryDataError::Invalid(format!(
                "theme/radii.toml role {role} must reference a tier"
            )));
        }
    }
    let t = typography();
    if t.font.ui.is_empty() || t.font.mono.is_empty() {
        return Err(PrimaryDataError::Invalid(
            "theme/typography.toml font.ui and font.mono must not be empty".into(),
        ));
    }
    let mut ids: std::collections::BTreeSet<&str> = std::collections::BTreeSet::new();
    for st in &t.style {
        if !ids.insert(st.id.as_str()) {
            return Err(PrimaryDataError::Invalid(format!(
                "theme/typography.toml duplicate style id {:?}",
                st.id
            )));
        }
        if !["ui", "mono"].contains(&st.font.as_str()) {
            return Err(PrimaryDataError::Invalid(format!(
                "theme/typography.toml style {:?} unknown font {:?} (ui|mono)",
                st.id, st.font
            )));
        }
        if st.size_px == 0 || st.line_height_px == 0 {
            return Err(PrimaryDataError::Invalid(format!(
                "theme/typography.toml style {:?} size_px/line_height_px must be > 0",
                st.id
            )));
        }
    }
    if style("body").is_none() {
        return Err(PrimaryDataError::Invalid(
            "theme/typography.toml must define the `body` text style".into(),
        ));
    }
    let e = elevation();
    for (name, shadow) in [("popover", &e.shadow.popover), ("dialog", &e.shadow.dialog)] {
        if !(0.0..=1.0).contains(&shadow.opacity) {
            return Err(PrimaryDataError::Invalid(format!(
                "theme/elevation.toml shadow.{name} opacity must be within 0..=1"
            )));
        }
    }
    if !hex_ok(&e.focus.color) {
        return Err(PrimaryDataError::Invalid(
            "theme/elevation.toml focus.color must resolve to a #rrggbb[aa] value".into(),
        ));
    }
    for layer in [
        "flat", "raised", "hud", "popover", "dialog", "toast", "tooltip",
    ] {
        if !e.z.contains_key(layer) {
            return Err(PrimaryDataError::Invalid(format!(
                "theme/elevation.toml z.{layer} must be defined"
            )));
        }
    }
    let m = motion();
    for (name, v) in m.duration.iter().chain(m.delay.iter()) {
        if *v == 0 {
            return Err(PrimaryDataError::Invalid(format!(
                "theme/motion.toml {name} must be > 0 ms"
            )));
        }
    }
    if m.skeleton_cycle_ms == 0 {
        return Err(PrimaryDataError::Invalid(
            "theme/motion.toml skeleton-cycle-ms must be > 0".into(),
        ));
    }
    for name in ["instant", "fast", "base", "slow", "camera"] {
        if !m.duration.contains_key(name) {
            return Err(PrimaryDataError::Invalid(format!(
                "theme/motion.toml duration.{name} must be defined"
            )));
        }
    }
    for name in ["standard", "enter", "exit", "camera"] {
        if !m.easing.contains_key(name) {
            return Err(PrimaryDataError::Invalid(format!(
                "theme/motion.toml easing.{name} must be defined"
            )));
        }
    }
    let ic = icons();
    for name in ["xs", "sm", "md", "lg", "xl"] {
        if ic.size.get(name).is_none_or(|v| *v == 0) {
            return Err(PrimaryDataError::Invalid(format!(
                "theme/icons.toml size.{name} must be > 0"
            )));
        }
    }
    if ic.hit_min_px == 0 {
        return Err(PrimaryDataError::Invalid(
            "theme/icons.toml hit-min-px must be > 0".into(),
        ));
    }
    let l = layout();
    for (name, v) in [
        ("sidebar_expanded_px", l.sidebar_expanded_px),
        ("sidebar_collapsed_px", l.sidebar_collapsed_px),
        ("sidebar_divider_px", l.sidebar_divider_px),
    ] {
        if v == 0 {
            return Err(PrimaryDataError::Invalid(format!(
                "theme/layout.toml {name} must be > 0"
            )));
        }
    }
    if l.sidebar_collapsed_px >= l.sidebar_expanded_px {
        return Err(PrimaryDataError::Invalid(
            "theme/layout.toml sidebar_collapsed_px must be < sidebar_expanded_px".into(),
        ));
    }
    Ok(())
}
