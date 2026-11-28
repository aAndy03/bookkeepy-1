// SPDX-License-Identifier: GPL-3.0-or-later
// ── MOLECULES · 01 — date picker ──────────────────────────────────────────────
/// Date-picker calendar pieces (MOLECULES · 01).
use super::atoms::icon;
use super::popups::{TriggerIx, popup_shadow};
use super::{Mode, prim_hsla, radius_tier, role_hsla};
use gpui_kit::assets::IconName;
use gpui_kit::base::h_flex;
use gpui_kit::component::StyledExt as _;
use gpui_kit::{
    Div, FontWeight, ParentElement as _, SharedString, StyleRefinement, Styled as _, div, px,
};

/// Calendar day cell state (MOLECULES · 01 day-cell axis).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DayIx {
    /// default day.
    Default,
    /// today: accent ring, white number.
    Today,
    /// selected/range end: primary fill, dark number.
    Selected,
    /// in-range middle: white-a8 fill.
    RangeMiddle,
    /// other-month day: muted.
    Outside,
    /// disabled: struck, neutral-600.
    Disabled,
    /// hover: white-a4 fill.
    Hover,
}

/// One 32×32 day cell, rx6, 1px border, number 12/400.
pub fn day_cell(n: u32, ix: DayIx, _mode: Mode) -> Div {
    let (bg, border, color) = match ix {
        DayIx::Default => (None, None, prim_hsla("neutral-300")),
        DayIx::Today => (None, prim_hsla("orange-500"), prim_hsla("neutral-0")),
        DayIx::Selected => (prim_hsla("neutral-100"), None, prim_hsla("neutral-925")),
        DayIx::RangeMiddle => (prim_hsla("white-a8"), None, prim_hsla("neutral-300")),
        DayIx::Outside => (None, None, prim_hsla("neutral-500")),
        DayIx::Disabled => (None, None, prim_hsla("neutral-600")),
        DayIx::Hover => (prim_hsla("white-a4"), None, prim_hsla("neutral-300")),
    };
    let mut cell = div()
        .size(px(32.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(radius_tier("md")))
        .border_1()
        .border_color(border.unwrap_or_else(gpui_kit::transparent_white));
    if let Some(bg) = bg {
        cell = cell.bg(bg);
    }
    cell.child(
        div()
            .text_size(px(12.))
            .line_height(px(14.))
            .text_color(color.unwrap_or_default())
            .child(n.to_string()),
    )
}

/// Calendar popup frame: popover fill, hairline, shadow, rx12, padding 12,
/// width 248 (single month).
pub fn calendar_popup(mode: Mode) -> Div {
    let mut el = div()
        .w(px(248.))
        .p(px(12.))
        .rounded(px(radius_tier("xl")))
        .border_1()
        .bg(role_hsla(mode, "popover").unwrap_or_default())
        .refine_style(&StyleRefinement {
            box_shadow: Some(popup_shadow()),
            ..Default::default()
        })
        .flex()
        .flex_col()
        .gap(px(4.));
    if let Some(b) = role_hsla(mode, "border-subtle") {
        el = el.border_color(b);
    }
    el
}

/// Calendar head: prev/next month icon-buttons 24×24 rx6 + month title 12/500.
pub fn calendar_head(month: impl Into<SharedString>, mode: Mode) -> Div {
    let btn = |name: IconName| {
        div()
            .size(px(24.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(radius_tier("md")))
            .child(icon(name, 14.).text_color(role_hsla(mode, "icon").unwrap_or_default()))
    };
    h_flex()
        .w_full()
        .pb(px(8.))
        .items_center()
        .justify_between()
        .child(btn(IconName::ChevronLeft))
        .child(
            div()
                .text_size(px(12.))
                .line_height(px(14.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(role_hsla(mode, "foreground").unwrap_or_default())
                .child(month.into()),
        )
        .child(btn(IconName::ChevronRight))
}

/// Weekday header cell: 32×24, 10/500 muted.
pub fn weekday(label: &'static str, mode: Mode) -> Div {
    div()
        .w(px(32.))
        .h(px(24.))
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(10.))
        .line_height(px(12.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(role_hsla(mode, "muted-foreground").unwrap_or_default())
        .child(label)
}

/// Date-picker trigger: like a select trigger with the calendar glyph
/// (duotone when open) — reuses popups::select_trigger via leading icon.
pub fn date_trigger(value: Option<SharedString>, w: f32, ix: TriggerIx, mode: Mode) -> Div {
    super::popups::select_trigger(
        Some((IconName::Calendar, ix == TriggerIx::Open)),
        value,
        w,
        ix,
        mode,
    )
}

/// Range-preset row in the left rail: h28 rx6 pad 0 8, label 12/400 white,
/// hover white-a4 (rail separated by a right hairline white-a8).
pub fn preset_row(label: impl Into<SharedString>, hover: bool, mode: Mode) -> Div {
    let mut r = h_flex()
        .w_full()
        .h(px(28.))
        .px(px(8.))
        .items_center()
        .rounded(px(radius_tier("md")));
    if hover {
        r = r.bg(prim_hsla("white-a4").unwrap_or_default());
    }
    r.child(
        div()
            .text_size(px(12.))
            .line_height(px(14.))
            .text_color(role_hsla(mode, "foreground").unwrap_or_default())
            .child(label.into()),
    )
}
