// SPDX-License-Identifier: GPL-3.0-or-later
#![cfg(test)]
//! Tests for the theme token scope.

#[test]
fn theme_validates() {
    super::validate_structure().unwrap();
    let dark = super::colors(super::Mode::Dark);
    assert_eq!(dark.get("background"), Some("#111111"));
    assert_eq!(dark.get("surface"), Some("#171717"));
    assert_eq!(dark.get("popover"), Some("#222222"));
    assert_eq!(dark.get("accent"), Some("#f5823a"));
    assert_eq!(dark.get("ring-accent"), Some("#f5823a"));
    assert_eq!(dark.get("primary"), Some("#ededed"));
    assert_eq!(dark.get("data-4"), Some("#6944f0"));
    assert_eq!(dark.get("selection"), Some("#ffffff1f"));
    let light = super::colors(super::Mode::Light);
    assert_eq!(light.get("background"), Some("#ededed"));
    assert_eq!(dark.get("accent"), light.get("accent"));
    assert_eq!(
        super::palette().get("neutral-925").map(|s| s.as_str()),
        Some("#111111")
    );
    assert_eq!(
        super::palette().get("orange-500").map(|s| s.as_str()),
        Some("#f5823a")
    );
    let swatches = super::hue500_palette();
    assert_eq!(swatches.len(), super::HUES.len());
    assert_eq!(swatches.first().map(|(h, _)| *h), Some("orange"));
    assert_eq!(swatches[0].1, "#f5823a", "brand accent is the first swatch");
    assert!(
        swatches
            .iter()
            .all(|(_, hex)| hex.starts_with('#') && hex.len() == 7)
    );
    let s = super::spacing();
    assert_eq!(s.grid, 2);
    assert_eq!(s.scale.get("space-8"), Some(&32));
    assert_eq!(s.gap.get("gap-block"), Some(&16));
    assert_eq!(s.inset.get("control").map(|i| i.h_px), Some(12));
    assert_eq!(s.inset.get("control").map(|i| i.v_px), Some(6));
    let r = super::radii();
    assert_eq!(r.tiers.get("md"), Some(&6));
    assert_eq!(r.roles.get("control"), Some(&6));
    assert_eq!(r.roles.get("card"), Some(&16));
    assert_eq!(r.roles.get("dialog"), Some(&20));
    assert_eq!(r.roles.get("chip"), Some(&999));
    let body = super::style("body").unwrap();
    assert_eq!(body.size_px, 12);
    assert_eq!(body.line_height_px, 18);
    let display = super::style("display").unwrap();
    assert_eq!(display.letter_spacing_px, -1.4);
    assert_eq!(super::typography().measure().get("body"), Some(&560));
    assert!(super::style("nonexistent").is_none());
    let e = super::elevation();
    assert_eq!(e.shadow.popover.blur_px, 24);
    assert_eq!(e.shadow.dialog.blur_px, 48);
    assert_eq!(e.z.get("tooltip"), Some(&60));
    assert_eq!(e.focus.ring_width_px, 2);
    assert_eq!(e.focus.ring_offset_px, 2);
    assert_eq!(e.focus.color, "#f5823a");
    let m = super::motion();
    assert_eq!(m.duration.get("base"), Some(&200));
    assert_eq!(m.easing.get("standard"), Some(&[0.2, 0.0, 0.0, 1.0]));
    assert_eq!(m.delay.get("tooltip"), Some(&1400));
    assert_eq!(m.skeleton_cycle_ms, 900);
    let ic = super::icons();
    assert_eq!(ic.size.get("md"), Some(&16));
    assert_eq!(ic.hit_min_px, 24);
    assert_eq!(ic.active, "duotone");
    assert_eq!(super::layout().sidebar_expanded_px, 284);
    assert_eq!(super::layout().sidebar_collapsed_px, 72);
    assert_eq!(super::layout().sidebar_divider_px, 2);
}
