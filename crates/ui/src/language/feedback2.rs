// SPDX-License-Identifier: GPL-3.0-or-later
/// Feedback specimens — ATOMS · 03 progress / spinner / skeleton / tooltip / scrollbar
/// painted plates. Live variants (stock `Progress`/`Spinner`/`Skeleton`, real tooltips,
/// real scrollbars) ride the theme seats; these compositions pin the sheet-exact values
/// for the static gallery cells.
use super::{Mode, prim_hsla, role_hsla};
use gpui_kit::base::h_flex;
use gpui_kit::{Div, FontWeight, Hsla, ParentElement as _, SharedString, Styled as _, div, px};

/// The progress tone (ATOMS · 03: neutral fill, or success/danger/warning/accent).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProgressTone {
    /// inverted neutral fill.
    Neutral,
    /// success (finish).
    Success,
    /// warning.
    Warning,
    /// danger (failure).
    Danger,
    /// accent.
    Accent,
}

impl ProgressTone {
    fn fill(self, mode: Mode) -> Option<Hsla> {
        match self {
            ProgressTone::Neutral => role_hsla(mode, "progress-fill"),
            ProgressTone::Success => role_hsla(mode, "success"),
            ProgressTone::Warning => role_hsla(mode, "warning"),
            ProgressTone::Danger => role_hsla(mode, "danger"),
            ProgressTone::Accent => role_hsla(mode, "accent"),
        }
    }
}

/// Determinate progress bar: white-a8 track + tone fill, pill radius, given height.
pub fn progress_bar(pct: f32, tone: ProgressTone, height: f32, width: f32, mode: Mode) -> Div {
    let fill = tone.fill(mode).unwrap_or_default();
    div()
        .relative()
        .w(px(width))
        .h(px(height))
        .rounded_full()
        .bg(prim_hsla("white-a8").unwrap_or_default())
        .child(
            div()
                .absolute()
                .h(px(height))
                .w(px(width * pct.clamp(0., 100.) / 100.))
                .rounded_full()
                .bg(fill),
        )
}

/// Progress label row: name left (11/400 secondary-foreground), `n / total` right (10/500).
pub fn progress_label(
    name: impl Into<SharedString>,
    n: usize,
    total: usize,
    width: f32,
    mode: Mode,
) -> Div {
    h_flex()
        .w(px(width))
        .justify_between()
        .child(
            div()
                .text_size(px(11.))
                .line_height(px(15.))
                .text_color(role_hsla(mode, "secondary-foreground").unwrap_or_default())
                .child(name.into()),
        )
        .child(
            div()
                .text_size(px(10.))
                .line_height(px(12.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(prim_hsla("neutral-500").unwrap_or_default())
                .child(format!("{n} / {total}")),
        )
}

/// Tooltip plate (the one inverted surface): `tooltip` bg, dark ink, rx6, shadow
/// 0 4px 12px black@40%, padding 4px 8px, 11/400 text.
pub fn tooltip_plate(content: Div, width: Option<f32>, mode: Mode) -> Div {
    let mut plate = div()
        .p(px(4.))
        .px(px(8.))
        .rounded(px(6.))
        .shadow_lg()
        .bg(role_hsla(mode, "tooltip").unwrap_or_default())
        .text_color(role_hsla(mode, "tooltip-foreground").unwrap_or_default())
        .child(content);
    if let Some(w) = width {
        plate = plate.w(px(w));
    }
    plate
}

/// The inverse kbd hint inside a tooltip: neutral-200 cap, neutral-300 border with a
/// 2px base, rx4, h16.5, padding 0 5px, 11/500 neutral-750 ink.
pub fn tooltip_kbd(key: impl Into<SharedString>, _mode: Mode) -> Div {
    div()
        .h(px(16.5))
        .px(px(5.))
        .rounded(px(4.))
        .bg(prim_hsla("neutral-200").unwrap_or_default())
        .border_1()
        .border_color(prim_hsla("neutral-300").unwrap_or_default())
        .border_b(px(2.))
        .text_size(px(11.))
        .line_height(px(15.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(prim_hsla("neutral-750").unwrap_or_default())
        .child(key.into())
}

/// Scrollbar interaction state (ATOMS · 03 scrollbar columns).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScrollIx {
    /// not scrolling: track transparent, thumb 6px white-a24.
    Rest,
    /// scrolling: track white-a4, thumb 8px white-a40.
    Hover,
    /// dragging: track white-a14, thumb 8px neutral-300.
    Pressed,
}

/// Scrollbar specimen: 12px track + thumb per state — rest thumb 6px white-a24,
/// hover track white-a4 + thumb 8px white-a40, pressed track white-a8 + thumb 8px
/// neutral-300 (ATOMS · 03 scrollbar states).
pub fn scrollbar(track_h: f32, thumb_top: f32, thumb_h: f32, ix: ScrollIx) -> Div {
    let (track_bg, thumb_w, thumb_bg) = match ix {
        ScrollIx::Rest => (
            Some(gpui_kit::transparent_white()),
            6.,
            prim_hsla("white-a24"),
        ),
        ScrollIx::Hover => (prim_hsla("white-a4"), 8., prim_hsla("white-a40")),
        ScrollIx::Pressed => (prim_hsla("white-a8"), 8., prim_hsla("neutral-300")),
    };
    let mut track = div().relative().w(px(12.)).h(px(track_h)).rounded_full();
    if let Some(bg) = track_bg {
        track = track.bg(bg);
    }
    let mut thumb = div()
        .absolute()
        .left(px(if thumb_w > 6. { 2. } else { 3. }))
        .top(px(thumb_top))
        .w(px(thumb_w))
        .h(px(thumb_h))
        .rounded_full();
    if let Some(bg) = thumb_bg {
        thumb = thumb.bg(bg);
    }
    track.child(thumb)
}

/// Type alias kept for table readability.
pub type ColorOpt = Option<Hsla>;

/// Re-export for call sites.
pub type Shared = SharedString;
