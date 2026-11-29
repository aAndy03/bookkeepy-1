// SPDX-License-Identifier: GPL-3.0-or-later

use super::controls::ControlSize;
use super::*;
use bookkeepy_primary_data::theme::Mode;

#[test]
fn control_scale_matches_the_design_sheets() {
    // ATOMS · 01 sizes row as drawn: 20/24/32/40 height, rx 4/6/6/8,
    // h-padding 6/8/12/16, glyph 12/14/14/16.
    let ladder = [
        (ControlSize::XSmall, 20, 4, 6, 12),
        (ControlSize::Small, 24, 6, 8, 14),
        (ControlSize::Medium, 32, 6, 12, 14),
        (ControlSize::Large, 40, 8, 16, 16),
    ];
    for (size, height, radius, h_pad, icon) in ladder {
        assert_eq!(size.height(), height, "{size:?} height");
        assert_eq!(size.radius(), radius, "{size:?} radius");
        assert_eq!(size.h_padding(), h_pad, "{size:?} h-padding");
        assert_eq!(size.icon_px(), icon, "{size:?} icon");
    }
}

#[test]
fn tokens_resolve_for_both_modes() {
    for mode in [Mode::Dark, Mode::Light] {
        assert!(role_hsla(mode, "accent").is_some(), "{mode:?}");
        assert!(role_hsla(mode, "primary").is_some(), "{mode:?}");
        assert!(role_hsla(mode, "surface-raised").is_some(), "{mode:?}");
    }
    assert!(prim_hsla("white-a8").is_some());
    assert!(prim_hsla("orange-500").is_some());
    // A corrupted token degrades to `None` — the themed fallback — never a panic.
    assert!(token_hsla("not-a-color").is_none());
    assert!(colors(Mode::Dark).get("no-such-role").is_none());
}
