// SPDX-License-Identifier: GPL-3.0-or-later
// ── MOLECULES · 01 — tabs / empty ─────────────────────────────────────────────
/// Tabs + empty states (MOLECULES · 01).
use super::atoms::icon;
use super::{Mode, prim_hsla, radius_tier, role_hsla};
use gpui_kit::assets::IconName;
use gpui_kit::base::{h_flex, v_flex};
use gpui_kit::{Div, FontWeight, ParentElement as _, SharedString, Styled as _, div, px};

/// Underline-tab interaction state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TabIx {
    /// rest.
    Rest,
    /// hover: white-a16 line preview, white label.
    Hover,
    /// selected: 2px white line.
    Selected,
    /// disabled: neutral-600 label.
    Disabled,
}

/// One underline tab: h31, padding 0 4, 2px bottom line (transparent / white-a16
/// hover / white selected), gap 6, icon 14, label 12/500, optional count badge.
pub fn tab_underline(
    label: impl Into<SharedString>,
    glyph: Option<IconName>,
    count: Option<usize>,
    ix: TabIx,
    _mode: Mode,
) -> Div {
    let (line, label_color) = match ix {
        TabIx::Rest => (prim_hsla("transparent"), prim_hsla("neutral-400")),
        TabIx::Hover => (prim_hsla("white-a16"), prim_hsla("neutral-0")),
        TabIx::Selected => (prim_hsla("neutral-0"), prim_hsla("neutral-0")),
        TabIx::Disabled => (prim_hsla("transparent"), prim_hsla("neutral-600")),
    };
    let mut content = h_flex()
        .h(px(31.))
        .px(px(4.))
        .gap(px(6.))
        .items_center()
        .border_b(px(2.))
        .border_color(line.unwrap_or_else(gpui_kit::transparent_white));
    if let Some(g) = glyph {
        content = content.child(icon(g, 14.).text_color(label_color.unwrap_or_default()));
    }
    content = content.child(
        div()
            .text_size(px(12.))
            .line_height(px(14.))
            .font_weight(FontWeight::MEDIUM)
            .text_color(label_color.unwrap_or_default())
            .child(label.into()),
    );
    if let Some(n) = count {
        content = content.child(
            div()
                .h(px(16.))
                .px(px(5.))
                .flex()
                .items_center()
                .rounded_full()
                .bg(prim_hsla("neutral-200").unwrap_or_default())
                .text_size(px(10.))
                .line_height(px(12.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(prim_hsla("neutral-925").unwrap_or_default())
                .child(n.to_string()),
        );
    }
    content
}

/// Underline bar: bottom hairline white-a8, height 31.5, gap 24.
pub fn underline_bar(tabs: Div, w: f32) -> Div {
    h_flex()
        .w(px(w))
        .h(px(31.5))
        .gap(px(24.))
        .items_end()
        .border_b(px(1.))
        .border_color(prim_hsla("white-a8").unwrap_or_default())
        .child(tabs)
}

/// Segmented bar container: #1c1c1c rx6, padding 2, gap 2.
pub fn segmented_bar(segs: Div) -> Div {
    h_flex()
        .p(px(2.))
        .gap(px(2.))
        .rounded(px(radius_tier("md")))
        .bg(prim_hsla("neutral-875").unwrap_or_default())
        .child(segs)
}

/// One segmented tab: h24, padding 0 10, rx4 — rest transparent / hover white-a4 /
/// selected #2a2a2a; label 12/500.
pub fn tab_segment(label: impl Into<SharedString>, ix: TabIx, _mode: Mode) -> Div {
    let (bg, label_color) = match ix {
        TabIx::Rest => (None, prim_hsla("neutral-400")),
        TabIx::Hover => (prim_hsla("white-a4"), prim_hsla("neutral-0")),
        TabIx::Selected => (prim_hsla("neutral-800"), prim_hsla("neutral-0")),
        TabIx::Disabled => (None, prim_hsla("neutral-600")),
    };
    let mut seg = h_flex()
        .h(px(24.))
        .px(px(10.))
        .items_center()
        .rounded(px(4.));
    if let Some(bg) = bg {
        seg = seg.bg(bg);
    }
    seg.child(
        div()
            .text_size(px(12.))
            .line_height(px(14.))
            .font_weight(FontWeight::MEDIUM)
            .text_color(label_color.unwrap_or_default())
            .child(label.into()),
    )
}

/// Empty state block: gap 12, padding 32 24 — 24px muted glyph, title 16/600,
/// description 12/400 muted, actions row (padding-top 8, gap 8).
pub fn empty_block(
    w: f32,
    glyph: IconName,
    icon_color: Option<gpui_kit::Hsla>,
    title: impl Into<SharedString>,
    desc: impl Into<SharedString>,
    actions: Div,
    mode: Mode,
) -> Div {
    let icon_ink = icon_color
        .or_else(|| role_hsla(mode, "icon-muted"))
        .unwrap_or_default();
    v_flex()
        .w(px(w))
        .p(px(32.))
        .px(px(24.))
        .gap(px(12.))
        .child(icon(glyph, 24.).text_color(icon_ink))
        .child(
            v_flex()
                .gap(px(6.))
                .child(
                    div()
                        .text_size(px(16.))
                        .line_height(px(21.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(role_hsla(mode, "foreground").unwrap_or_default())
                        .child(title.into()),
                )
                .child(
                    div()
                        .w(px(w - 80.))
                        .text_size(px(12.))
                        .line_height(px(18.))
                        .text_color(role_hsla(mode, "muted-foreground").unwrap_or_default())
                        .child(desc.into()),
                ),
        )
        .child(actions.pt(px(8.)).flex().gap(px(8.)))
}
