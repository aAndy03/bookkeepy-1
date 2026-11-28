// SPDX-License-Identifier: GPL-3.0-or-later
/// Choice-control specimens — ATOMS · 02 checkbox / radio / switch / toggle / slider.
///
/// gpui-kit 0.11 draws these controls' inner track/indicator as CHILD elements fed by
/// theme seats (so the live rest/on cells are pixel-right through the theme bridge),
/// but hover/pressed/focus are live-only pseudo-states with no state flag. The gallery
/// matrix therefore paints those columns with these composed specimens — same tokens,
/// same geometry as the sheet — while the rest/on/mixed cells stay LIVE components you
/// can click. All colors resolve through roles/aliases, never literals.
use super::{Mode, prim_hsla, radius_tier, role_hsla};
use gpui_kit::assets::IconName;
use gpui_kit::base::h_flex;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{Div, FontWeight, Hsla, ParentElement as _, SharedString, Styled as _, div, px};

/// The checked axis: off / on / mixed (checkbox + radio).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tri {
    /// unchecked.
    Off,
    /// checked.
    On,
    /// indeterminate (some rows selected).
    Mixed,
}

/// The interaction axis. Rest is a live state on the real components; hover /
/// pressed / focus / disabled are painted here (gpui has no flag for them).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ix {
    /// live rest state.
    Rest,
    /// painted hover.
    Hover,
    /// painted pressed.
    Pressed,
    /// painted focus ring.
    Focus,
    /// painted disabled (40%).
    Disabled,
}

fn disabled(ix: Ix) -> bool {
    ix == Ix::Disabled
}

/// The 20px focus ring wrapper drawn around checkbox/radio/switch (rx6, padding
/// 1px, 1.5px border — transparent at rest, `ring` color when focused).
fn ring_wrap(box_el: Div, ix: Ix, mode: Mode, full: bool) -> Div {
    // hugs the control (checkbox/radio 16px box, switch 20px track) + 1px padding
    // + 1.5px border; gpui borders sit inside, so the wrapper grows instead of
    // clipping the control the way a fixed 20px box did for the switch track.
    let mut w = div()
        .p(px(1.))
        .border(px(1.5))
        .border_color(gpui_kit::transparent_white())
        .rounded(if full {
            px(radius_tier("full"))
        } else {
            px(radius_tier("md"))
        })
        .child(box_el);
    if ix == Ix::Focus
        && let Some(c) = role_hsla(mode, "ring")
    {
        w = w.border_color(c);
    }
    if disabled(ix) {
        w = w.opacity(0.4);
    }
    w
}

/// Checkbox box (16px rx4) at a checked × interaction cell, with the check/minus
/// glyph in `primary-foreground` when filled.
pub fn checkbox_box(tri: Tri, ix: Ix, mode: Mode) -> Div {
    let filled = tri != Tri::Off;
    let mut b = h_flex()
        .size(px(16.))
        .rounded(px(radius_tier("sm")))
        .border_1()
        .items_center()
        .justify_center();
    // fill + border per interaction (off: transparent → white-a4 → white-a8;
    // on: primary → foreground → ring; focus brightens the box border)
    let (bg, border) = match (filled, ix) {
        (false, Ix::Rest) | (false, Ix::Disabled) => (None, role_hsla(mode, "input")),
        (false, Ix::Hover) => (prim_hsla("white-a4"), role_hsla(mode, "input-hover")),
        (false, Ix::Pressed) => (prim_hsla("white-a8"), role_hsla(mode, "input-hover")),
        (false, Ix::Focus) => (None, role_hsla(mode, "input-focus")),
        (true, Ix::Rest) | (true, Ix::Disabled) | (true, Ix::Focus) => {
            (role_hsla(mode, "primary"), role_hsla(mode, "primary"))
        }
        (true, Ix::Hover) => (role_hsla(mode, "foreground"), role_hsla(mode, "foreground")),
        (true, Ix::Pressed) => (role_hsla(mode, "ring"), role_hsla(mode, "ring")),
    };
    if let Some(bg) = bg {
        b = b.bg(bg);
    }
    if let Some(bd) = border {
        b = b.border_color(bd);
    }
    if filled {
        let mark = if tri == Tri::Mixed {
            IconName::Minus
        } else {
            IconName::Check
        };
        let mut icon = super::atoms::icon(mark, 12.);
        if let Some(fg) = role_hsla(mode, "primary-foreground") {
            icon = icon.text_color(fg);
        }
        b = b.child(icon);
    }
    ring_wrap(b, ix, mode, false)
}

/// Radio circle (16px, full round) at a checked × interaction cell, with the 6px
/// `primary-foreground` dot when on.
pub fn radio_circle(on: bool, ix: Ix, mode: Mode) -> Div {
    let mut c = h_flex()
        .size(px(16.))
        .rounded_full()
        .border_1()
        .items_center()
        .justify_center();
    let (bg, border) = match (on, ix) {
        (false, Ix::Rest) | (false, Ix::Disabled) => (None, role_hsla(mode, "input")),
        (false, Ix::Hover) => (prim_hsla("white-a4"), role_hsla(mode, "input-hover")),
        (false, Ix::Pressed) => (prim_hsla("white-a8"), role_hsla(mode, "input-hover")),
        (false, Ix::Focus) => (None, role_hsla(mode, "input-focus")),
        (true, Ix::Rest) | (true, Ix::Disabled) | (true, Ix::Focus) => {
            (role_hsla(mode, "primary"), role_hsla(mode, "primary"))
        }
        (true, Ix::Hover) => (role_hsla(mode, "foreground"), role_hsla(mode, "foreground")),
        (true, Ix::Pressed) => (role_hsla(mode, "ring"), role_hsla(mode, "ring")),
    };
    if let Some(bg) = bg {
        c = c.bg(bg);
    }
    if let Some(bd) = border {
        c = c.border_color(bd);
    }
    if on {
        let mut dot = div().size(px(6.)).rounded_full();
        if let Some(fg) = role_hsla(mode, "primary-foreground") {
            dot = dot.bg(fg);
        }
        c = c.child(dot);
    }
    ring_wrap(c, ix, mode, true)
}

/// Switch track + thumb at an on × interaction cell. Medium = 36x20 (thumb 16),
/// small = 28x16 (thumb 12).
pub fn switch_track(on: bool, small: bool, ix: Ix, mode: Mode) -> Div {
    let (tw, th, thumb) = if small {
        (28., 16., 12.)
    } else {
        (36., 20., 16.)
    };
    let (bg, thumb_bg) = match (on, ix) {
        (false, Ix::Rest) | (false, Ix::Disabled) => (
            role_hsla(mode, "input"),
            role_hsla(mode, "secondary-foreground"),
        ),
        (false, Ix::Hover) => (role_hsla(mode, "border-strong"), role_hsla(mode, "ring")),
        (false, Ix::Pressed) => (role_hsla(mode, "input-hover"), role_hsla(mode, "ring")),
        (false, Ix::Focus) => (
            role_hsla(mode, "input"),
            role_hsla(mode, "secondary-foreground"),
        ),
        (true, Ix::Rest) | (true, Ix::Disabled) | (true, Ix::Focus) => (
            role_hsla(mode, "primary"),
            role_hsla(mode, "primary-foreground"),
        ),
        (true, Ix::Hover) => (
            role_hsla(mode, "foreground"),
            role_hsla(mode, "primary-foreground"),
        ),
        (true, Ix::Pressed) => (
            role_hsla(mode, "ring"),
            role_hsla(mode, "primary-foreground"),
        ),
    };
    let mut t = h_flex()
        .w(px(tw))
        .h(px(th))
        .p(px(2.))
        .rounded_full()
        .items_center()
        .map(|this| {
            if on {
                this.justify_end()
            } else {
                this.justify_start()
            }
        });
    if let Some(bg) = bg {
        t = t.bg(bg);
    }
    let mut knob = div().size(px(thumb)).rounded_full().shadow_sm().border_0();
    if let Some(bg) = thumb_bg {
        knob = knob.bg(bg);
    }
    t = t.child(knob);
    ring_wrap(t, ix, mode, true)
}

/// Toggle chip at an on × interaction cell (ghost or outline), at a control size:
/// xs 20/6 · sm 24/8 · md 32/10 · lg 40/14, gap 6, 14px glyph, 12/500 label, rx6.
/// Icon is duotone whenever the state is "engaged" (hover/pressed/on), regular at
/// rest-off — the sheet's regular ↔ duotone swap.
#[allow(clippy::too_many_arguments)]
pub fn toggle_chip(
    on: bool,
    outline: bool,
    ix: Ix,
    icon: IconName,
    label: impl Into<SharedString>,
    h_px: f32,
    height_px: f32,
    mode: Mode,
) -> Div {
    let engaged = on || matches!(ix, Ix::Hover | Ix::Pressed);
    let (bg, fg) = match (on, ix) {
        (false, Ix::Rest) | (false, Ix::Disabled) => {
            (None, role_hsla(mode, "secondary-foreground"))
        }
        (false, Ix::Hover) => (prim_hsla("white-a4"), role_hsla(mode, "foreground")),
        (false, Ix::Pressed) => (prim_hsla("white-a8"), role_hsla(mode, "foreground")),
        (false, Ix::Focus) => (None, role_hsla(mode, "secondary-foreground")),
        (true, Ix::Rest) | (true, Ix::Disabled) => (
            role_hsla(mode, "control-selected"),
            role_hsla(mode, "foreground"),
        ),
        (true, Ix::Hover) => (prim_hsla("white-a16"), role_hsla(mode, "foreground")),
        (true, Ix::Pressed) => (prim_hsla("white-a8"), role_hsla(mode, "foreground")),
        (true, Ix::Focus) => (
            role_hsla(mode, "control-selected"),
            role_hsla(mode, "foreground"),
        ),
    };
    let glyph = if engaged {
        super::atoms::duotone_icon(icon, 14.)
    } else {
        super::atoms::icon(icon, 14.)
    };
    let mut el = h_flex()
        .h(px(height_px))
        .px(px(h_px))
        .gap(px(6.))
        .items_center()
        .rounded(px(radius_tier("md")))
        .border(px(2.))
        .border_color(gpui_kit::transparent_white())
        .child(glyph)
        .child(
            div()
                .text_size(px(12.))
                .line_height(px(14.))
                .font_weight(FontWeight::MEDIUM)
                .child(label.into()),
        );
    if outline {
        el = el.border_1().map(|this| {
            this.border_color(
                role_hsla(mode, "border-strong").unwrap_or(gpui_kit::transparent_white()),
            )
        });
    }
    if ix == Ix::Focus
        && let Some(c) = role_hsla(mode, "ring")
    {
        el = el.border_2().border_color(c);
    }
    if let Some(bg) = bg {
        el = el.bg(bg);
    }
    if let Some(fg) = fg {
        el = el.text_color(fg);
    }
    if disabled(ix) {
        el = el.opacity(0.4);
    }
    el
}

/// Slider specimen: 4px track (white-a8) + `primary` fill + 14px thumb (2px
/// `primary-foreground` ring inside) + 20px halo (transparent / white-a12 hover /
/// white-a24 pressed / `ring` on focus). gpui's stock Slider keeps fixed internal
/// geometry, so the sheet-exact track is composed here; the live draggable Slider
/// rides the same theme seats.
pub fn slider_track(pct: f32, ix: Ix, width: f32, mode: Mode) -> Div {
    slider_track_bubble(pct, ix, width, None, mode)
}

/// [`slider_track`] with a value bubble floating above the thumb (pressed state).
pub fn slider_track_bubble(
    pct: f32,
    ix: Ix,
    width: f32,
    bubble: Option<SharedString>,
    mode: Mode,
) -> Div {
    let pct = pct.clamp(0., 100.);
    let fill_w = width * pct / 100.;
    let halo = match ix {
        Ix::Hover => prim_hsla("white-a12"),
        Ix::Pressed => prim_hsla("white-a24"),
        Ix::Focus => role_hsla(mode, "ring"),
        _ => Some(gpui_kit::transparent_white()),
    };
    let mut track = div()
        .w(px(width))
        .h(px(4.))
        .rounded_full()
        .bg(prim_hsla("white-a8").unwrap_or(gpui_kit::transparent_white()));
    let mut fill = div()
        .w(px(fill_w))
        .h(px(4.))
        .rounded_full()
        .bg(role_hsla(mode, "primary").unwrap_or(gpui_kit::transparent_white()));
    if disabled(ix) {
        track = track.opacity(0.4);
        fill = fill.opacity(0.4);
    }
    let mut halo_el = div()
        .absolute()
        .size(px(20.))
        .rounded_full()
        .left(px(fill_w - 10.))
        .top(px(-5.));
    if let Some(h) = halo {
        halo_el = halo_el.bg(h);
    }
    let mut thumb = div()
        .absolute()
        .size(px(14.))
        .rounded_full()
        .border_2()
        .left(px(fill_w - 7.))
        .top(px(3.))
        .bg(role_hsla(mode, "primary").unwrap_or(gpui_kit::transparent_white()))
        .border_color(
            role_hsla(mode, "primary-foreground").unwrap_or(gpui_kit::transparent_white()),
        );
    if disabled(ix) {
        thumb = thumb.opacity(0.4);
    }
    let mut root = div()
        .relative()
        .w(px(width))
        .h(px(20.))
        .child(track)
        .child(fill)
        .child(halo_el)
        .child(thumb);
    if let Some(text) = bubble {
        // Bubble floats above the thumb, centered on the thumb's midpoint. A
        // zero-width flex container at left=fill_w with justify_center centers the
        // bubble on that x without needing to know the bubble's measured width.
        root = root.child(
            div()
                .absolute()
                .left(px(fill_w))
                .top(px(-26.))
                .w(px(0.))
                .h(px(20.))
                .flex()
                .justify_center()
                .child(slider_bubble(text, mode)),
        );
    }
    root
}

/// Range slider specimen: fill BETWEEN the two thumbs (p1..p2).
pub fn slider_range(p1: f32, p2: f32, width: f32, mode: Mode) -> Div {
    let (a, b) = (
        p1.clamp(0., 100.).min(p2.clamp(0., 100.)),
        p2.clamp(0., 100.).max(p1.clamp(0., 100.)),
    );
    let fill = div()
        .absolute()
        .h(px(4.))
        .rounded_full()
        .left(px(width * a / 100.))
        .w(px(width * (b - a) / 100.))
        .top(px(8.))
        .bg(role_hsla(mode, "primary").unwrap_or(gpui_kit::transparent_white()));
    let thumb = |p: f32| {
        div()
            .absolute()
            .size(px(14.))
            .rounded_full()
            .border_2()
            .left(px(width * p / 100. - 7.))
            .top(px(3.))
            .bg(role_hsla(mode, "primary").unwrap_or(gpui_kit::transparent_white()))
            .border_color(
                role_hsla(mode, "primary-foreground").unwrap_or(gpui_kit::transparent_white()),
            )
    };
    div()
        .relative()
        .w(px(width))
        .h(px(20.))
        .child(
            div()
                .absolute()
                .w(px(width))
                .h(px(4.))
                .rounded_full()
                .top(px(8.))
                .bg(prim_hsla("white-a8").unwrap_or(gpui_kit::transparent_white())),
        )
        .child(fill)
        .child(thumb(a))
        .child(thumb(b))
}

/// The pressed-state value bubble above the thumb: `primary` pill, rx4, padding
/// 2px 6px, 11/500 ink (ATOMS · 02 slider pressed: "620 RON").
pub fn slider_bubble(text: impl Into<SharedString>, mode: Mode) -> Div {
    let mut el = h_flex()
        .p(px(2.))
        .px(px(6.))
        .rounded(px(radius_tier("sm")))
        .text_size(px(11.))
        .line_height(px(15.))
        .font_weight(FontWeight::MEDIUM)
        .child(text.into());
    if let Some(bg) = role_hsla(mode, "primary") {
        el = el.bg(bg);
    }
    if let Some(fg) = role_hsla(mode, "primary-foreground") {
        el = el.text_color(fg);
    }
    el
}

/// One mark tick under the slider track + its caption (11/400 `icon-muted`).
pub fn slider_mark(pct: f32, width: f32, label: impl Into<SharedString>, mode: Mode) -> Div {
    let mut tick = div()
        .absolute()
        .w(px(1.))
        .h(px(4.))
        .left(px(width * pct / 100.))
        .bg(role_hsla(mode, "icon-muted").unwrap_or(gpui_kit::transparent_white()));
    let mut cap = div()
        .absolute()
        .left(px(width * pct / 100.))
        .top(px(8.))
        .text_size(px(11.))
        .line_height(px(15.))
        .child(label.into());
    if let Some(fg) = role_hsla(mode, "icon-muted") {
        tick = tick.bg(fg);
        cap = cap.text_color(fg);
    }
    div()
        .relative()
        .w(px(width))
        .h(px(20.))
        .child(tick)
        .child(cap)
}

/// Re-export for call sites that build the live controls' labels.
pub fn label_text(text: impl Into<SharedString>) -> SharedString {
    text.into()
}

/// Type alias so gallery tables can name the specimen kinds.
pub type HslaOpt = Option<Hsla>;
