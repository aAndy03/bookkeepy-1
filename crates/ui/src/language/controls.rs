// SPDX-License-Identifier: GPL-3.0-or-later
/// Control presets — the ATOMS · 01 control-size scale (20/24/32/40px with radii
/// sm/md/md/lg = 4/6/6/8). The old sheets drew the scale on buttons only; gpui-kit 0.11
/// carries more size-aware components, and every one of them is sized through this
/// scale, so the whole gallery stays on the same ladder.
use super::*;

/// The design language's control-size scale (ATOMS · 01 size chips:
/// xsmall 20 · small 24 · medium 32 · large 40, radius 6/6/6/8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControlSize {
    /// 20px — chips and micro controls (radius `md` tier = 6).
    XSmall,
    /// 24px — dense controls (radius `md` tier = 6).
    Small,
    /// 32px — the standard control (radius `md` tier = 6).
    Medium,
    /// 40px — large controls (radius `lg` tier = 8).
    Large,
}

impl ControlSize {
    /// Height on the scale: the `space-*` ladder (space-5/6/8/10 = 20/24/32/40).
    pub fn height(self) -> u32 {
        match self {
            Self::XSmall => space("space-5"),
            Self::Small => space("space-6"),
            Self::Medium => space("space-8"),
            Self::Large => space("space-10"),
        }
    }

    /// Corner radius on the scale as drawn: 20px → **4** (tier sm), 24/32 → 6 (md),
    /// 40 → 8 (lg).
    pub fn radius(self) -> u32 {
        match self {
            Self::XSmall => radius_tier("sm") as u32,
            Self::Small => radius_tier("md") as u32,
            Self::Medium => radius_tier("md") as u32,
            Self::Large => radius_tier("lg") as u32,
        }
    }

    /// Horizontal padding on the scale as drawn: 20 → 6, 24 → 8, 32 → 12, 40 → 16
    /// (TOKENS §04 `inset-control` ladder; gpui-kit's own h_*/px_* steps differ).
    pub fn h_padding(self) -> u32 {
        match self {
            Self::XSmall => space("space-1.5"),
            Self::Small => space("space-2"),
            Self::Medium => space("space-3"),
            Self::Large => space("space-4"),
        }
    }

    /// Glyph size INSIDE a control of this size — ATOMS · 01 sizes row as drawn:
    /// 20px control → 12px icon, 24 → 14, 32 → 14, 40 → 16 (icons stay ~44% of the
    /// control height; gpui-kit's default icon size is too large for the small
    /// controls, which is why the preset pins it per size).
    pub fn icon_px(self) -> u32 {
        match self {
            Self::XSmall => 12,
            Self::Small => 14,
            Self::Medium => 14,
            Self::Large => 16,
        }
    }
}

/// Size a [`Button`] on the design control-size scale — height, radius AND horizontal
/// padding stay on the sheet's ladder even where gpui's own sizes differ (its
/// `large` is 32px, the sheet's large is 40px). The label weight pins to 500 —
/// every button label in ATOMS · 01 is drawn medium (gpui leaves it at the theme
/// default 400; the component never sets a weight on the label, so the instance
/// refinement cascades into it).
pub fn button_size(button: Button, size: ControlSize) -> Button {
    button
        .with_size(Size::Size(px(size.height() as f32)))
        // gpui-kit maps Size::Size on a LABELED button to horizontal padding only
        // (px(size*0.2)) and never sets the height — pin it explicitly so the
        // control keeps its 20/24/32/40 ladder instead of collapsing to text height
        .h(px(size.height() as f32))
        .rounded(ButtonRounded::Size(px(size.radius() as f32)))
        .px(px(size.h_padding() as f32))
        .font_weight(gpui_kit::FontWeight::MEDIUM)
}

/// Size an icon-ONLY [`Button`] on the scale — a square (height = width), no
/// horizontal padding (the padded branch of gpui's layout only applies to labeled
/// buttons, and an instance `px()` would break the square).
pub fn icon_button_size(button: Button, size: ControlSize) -> Button {
    button
        .with_size(Size::Size(px(size.height() as f32)))
        .rounded(ButtonRounded::Size(px(size.radius() as f32)))
}

/// Size a [`ColorPicker`] on the design control-size scale — the only size-aware
/// picker; its swatch rides the same height ladder as buttons (ATOMS · 01/03).
pub fn color_picker_size(picker: ColorPicker, size: ControlSize) -> ColorPicker {
    picker.with_size(Size::Size(px(size.height() as f32)))
}

/// A checkbox on the design geometry — 16x16 rx4, rest fill white @ 8% with NO
/// border (ATOMS · 02: rest = `sidebar-selected` overlay, not gpui's dark input
/// well). Checked fill/ink ride the `primary` seat (inverted neutral).
pub fn checkbox(
    c: gpui_kit::component::checkbox::Checkbox,
    mode: Mode,
) -> gpui_kit::component::checkbox::Checkbox {
    let mut c = c.rounded(px(radius_tier("sm"))).border_0();
    if let Some(bg) = role_hsla(mode, "sidebar-selected") {
        c = c.bg(bg);
    }
    c
}

/// A radio on the design geometry — full-round outer, rest fill light (ATOMS · 02:
/// rest outer = the inverted neutral, no dark well), checked = `primary` + dot.
pub fn radio(
    r: gpui_kit::component::radio::Radio,
    mode: Mode,
) -> gpui_kit::component::radio::Radio {
    let mut r = r.rounded(px(radius_tier("full"))).border_0();
    if let Some(bg) = role_hsla(mode, "primary") {
        r = r.bg(bg);
    }
    r
}

/// A kbd keycap on the design surface: `control` fill (#1c1c1c) rx4 with a 2px
/// `border-strong` base (the "raised key with a 2px base", ATOMS · 01 kbd:
/// 44x16.5, padding 0 5px, ink `secondary-foreground` 11px/500).
pub fn kbd(k: gpui_kit::component::kbd::Kbd, mode: Mode) -> gpui_kit::component::kbd::Kbd {
    // ATOMS · 01 kbd glyphs are 11px/500 (the stock component hardcodes text_xs;
    // its render applies our refinement last, so this wins).
    let mut k = k
        .rounded(px(radius_tier("sm")))
        .border_b(px(2.))
        .px(px(5.))
        .py_1()
        .text_size(px(11.))
        .font_weight(gpui_kit::FontWeight::MEDIUM);
    if let Some(bg) = role_hsla(mode, "control") {
        k = k.bg(bg);
    }
    if let Some(border) = role_hsla(mode, "border-strong") {
        k = k.border_color(border);
    }
    if let Some(fg) = role_hsla(mode, "secondary-foreground") {
        k = k.text_color(fg);
    }
    k
}

/// A toggle button on the design surface: rest fill `ghost-hover` (white @ 4%),
/// borderless, the 120x32 drawn size (ATOMS · 02 toggle: rest → active overlay
/// ladder; the checked overlay rides the component's own active state).
pub fn toggle(
    t: gpui_kit::component::button::Toggle,
    mode: Mode,
) -> gpui_kit::component::button::Toggle {
    let mut t = t.border_0().min_w(px(120.));
    if let Some(bg) = role_hsla(mode, "ghost-hover") {
        t = t.bg(bg);
    }
    t
}

/// A segmented toggle group on the design surface: **transparent** rx8 track, p2,
/// gap2, h28 (MOLECULES · 02 toggle group: "segmented track: transparent rx8 p2
/// gap2 · item h28 rx6"). The stock group fills `control` and drops the gap when
/// segmented; our refinement lands after both, so it wins.
pub fn toggle_group<G>(g: G, _mode: Mode) -> G
where
    G: gpui_kit::Styled,
{
    g.border_0()
        .bg(gpui_kit::transparent_white())
        .rounded(px(radius_tier("lg")))
        .p(px(2.))
        .gap_2()
        .h(px(28.))
}

/// GroupBox legend refinement in the design's `overline` named style (10/500) — the
/// stock GroupBox renders its title at the inherited 12/400 (ORGANISMS · 02 O14).
pub fn group_box_title_style() -> gpui_kit::StyleRefinement {
    let mut st = gpui_kit::StyleRefinement::default();
    if let Some(s) = bookkeepy_primary_data::theme::style("overline") {
        st = st
            .text_size(px(s.size_px as f32))
            .line_height(px(s.line_height_px as f32))
            .font_weight(gpui_kit::FontWeight::from(s.weight as f32));
    }
    st
}
