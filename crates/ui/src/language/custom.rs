// SPDX-License-Identifier: GPL-3.0-or-later
/// COMPONENTS · bookkeepy custom — the app's own atoms/molecules/board parts (C1–C10).
/// Each painter is token-driven and reusable anywhere in the app, not just the gallery.
use super::atoms::{duotone_icon, icon};
use super::popups::popup_shadow;
use super::{Mode, prim_hsla, radius_tier, role_hsla};
use gpui_kit::assets::IconName;
use gpui_kit::base::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    BoxShadow, Div, FontWeight, Hsla, ParentElement as _, SharedString, Styled as _, div, px,
};

fn c(alias: &str) -> Hsla {
    prim_hsla(alias).unwrap_or_default()
}

fn r(mode: Mode, role: &str) -> Hsla {
    role_hsla(mode, role).unwrap_or_default()
}

fn txt(size: f32, lh: f32, w: FontWeight, color: Hsla, s: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(size))
        .line_height(px(lh))
        .font_weight(w)
        .text_color(color)
        .child(s.into())
}

/// C1 amount size classes (typography.toml: amount-xl / amount / amount-sm).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AmountSz {
    /// 44/600/−1.6/44.
    Xl,
    /// 20/500/−0.4/22.
    Md,
    /// 13/500/0/16.
    Sm,
}

impl AmountSz {
    fn metrics(self) -> (f32, f32, f32, FontWeight) {
        match self {
            AmountSz::Xl => (44., 44., -1.6, FontWeight::SEMIBOLD),
            AmountSz::Md => (20., 22., -0.4, FontWeight::MEDIUM),
            AmountSz::Sm => (13., 16., 0., FontWeight::MEDIUM),
        }
    }
}

/// C1 · amount atom: sign + tabular digits (money ink) + currency caption that
/// never wraps away from the digits (pl 3, muted). `masked` swaps digits for ••••.
pub fn amount(
    sign: &str,
    digits: &str,
    currency: &str,
    ink: Hsla,
    sz: AmountSz,
    masked: bool,
    _mode: Mode,
) -> Div {
    let (size, lh, _ls, w) = sz.metrics();
    let digits = if masked { "••••" } else { digits };
    h_flex()
        .items_end()
        .gap(px(1.))
        .child(
            div()
                .text_size(px(size))
                .line_height(px(lh))
                .font_weight(w)
                .text_color(ink)
                .child(format!("{sign}{digits}")),
        )
        .child(txt(11., 15., FontWeight::NORMAL, c("neutral-400"), currency).pl(px(3.)))
}

/// C2 · category dot: filled circle in a data-N color, optional selected ring
/// (1.5px foreground, used in legends to filter).
pub fn cat_dot(size_px: f32, color: Hsla, selected: bool) -> Div {
    let el = div().size(px(size_px)).rounded_full().bg(color);
    if selected {
        el.border(px(1.5)).border_color(c("neutral-0"))
    } else {
        el
    }
}

/// C3 · money direction mark: 14px glyph slot in icon ink (neutral-200).
pub fn dir_mark(glyph: IconName, ink: Hsla) -> Div {
    div()
        .flex()
        .items_center()
        .child(icon(glyph, 14.).text_color(ink))
}

/// C3 · in-row direction plate: surface r6 plate holding mark + amount (C1 sm).
pub fn dir_plate(
    glyph: IconName,
    ink: Hsla,
    sign: &str,
    digits: &str,
    currency: &str,
    mode: Mode,
) -> Div {
    h_flex()
        .items_center()
        .gap(px(8.))
        .rounded(px(radius_tier("md")))
        .bg(r(mode, "surface"))
        .p(px(8.))
        .pl(px(12.))
        .pr(px(12.))
        .child(dir_mark(glyph, ink))
        .child(amount(
            sign,
            digits,
            currency,
            ink,
            AmountSz::Sm,
            false,
            mode,
        ))
}

/// C5 switcher interaction state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SwIx {
    /// rest: secondary value, regular caret.
    Rest,
    /// hover/open: foreground value, duotone caret.
    Open,
    /// focus: 2px ring border.
    Focus,
    /// disabled: 40% opacity, disabled ink.
    Disabled,
}

/// C5 · switcher: caption overline + value row (optional 16px avatar) + 12px caret.
pub fn switcher(
    caption: impl Into<SharedString>,
    value: impl Into<SharedString>,
    avatar: Option<(&str, &str, &str)>,
    ix: SwIx,
    mode: Mode,
) -> Div {
    let (value_c, caret, ring, op) = match ix {
        SwIx::Rest => (
            c("neutral-300"),
            icon(IconName::ChevronsUpDown, 12.),
            None,
            1.,
        ),
        SwIx::Open => (
            c("neutral-0"),
            duotone_icon(IconName::ChevronsUpDown, 12.).text_color(c("neutral-300")),
            None,
            1.,
        ),
        SwIx::Focus => (
            c("neutral-0"),
            duotone_icon(IconName::ChevronsUpDown, 12.).text_color(c("neutral-300")),
            Some(c("neutral-200")),
            1.,
        ),
        SwIx::Disabled => (
            c("neutral-600"),
            icon(IconName::ChevronsUpDown, 12.),
            None,
            0.4,
        ),
    };
    let mut row = h_flex().gap(px(4.)).items_center();
    if let Some((initials, bg, ink)) = avatar {
        row = row.child(
            div()
                .size(px(16.))
                .rounded_full()
                .bg(c(bg))
                .flex()
                .items_center()
                .justify_center()
                .child(txt(7., 8., FontWeight::SEMIBOLD, c(ink), initials)),
        );
    }
    row = row
        .child(txt(12., 14., FontWeight::SEMIBOLD, value_c, value))
        .child(caret.text_color(value_c));
    let _ = mode;
    v_flex()
        .gap(px(2.))
        .rounded(px(radius_tier("md")))
        .border_2()
        .border_color(ring.unwrap_or(gpui_kit::transparent_white()))
        .p(px(4.))
        .px(px(6.))
        .opacity(op)
        .child(txt(10., 12., FontWeight::MEDIUM, c("neutral-400"), caption))
        .child(row)
}

/// C6 · location chip: HUD plate (neutral-950@90%) with segments separated by a
/// 10px caret-right; `hover_seg` paints the hovered segment white-a8.
pub fn loc_chip(segs: &[(SharedString, Hsla)], hover_seg: Option<usize>, _mode: Mode) -> Div {
    let mut row = h_flex()
        .h(px(28.))
        .rounded(px(radius_tier("lg")))
        .bg(c("neutral-950"))
        .p(px(4.))
        .gap(px(2.))
        .items_center()
        .opacity(0.9);
    for (i, (text, color)) in segs.iter().enumerate() {
        if i > 0 {
            row = row.child(icon(IconName::ChevronRight, 10.).text_color(c("neutral-400")));
        }
        let mut seg = h_flex()
            .h(px(20.))
            .rounded(px(radius_tier("sm")))
            .px(px(6.))
            .items_center();
        if hover_seg == Some(i) {
            seg = seg.bg(c("white-a8"));
        }
        row = row.child(seg.child(txt(11., 15., FontWeight::NORMAL, *color, text.clone())));
    }
    row
}

/// C8 · zoom control HUD plate: minus / percent / plus, divider, fit (Expand).
pub fn zoom_ctrl(
    pct: &str,
    minus_dis: bool,
    plus_dis: bool,
    focus_fit: bool,
    hover: Option<u8>,
    _mode: Mode,
) -> Div {
    let btn = |glyph: IconName, dis: bool, hov: bool, focus: bool| {
        let el = div()
            .size(px(28.))
            .rounded(px(radius_tier("md")))
            .border_2()
            .border_color(if focus {
                c("neutral-200")
            } else {
                gpui_kit::transparent_white()
            })
            .flex()
            .items_center()
            .justify_center()
            .opacity(if dis { 0.4 } else { 1. });
        let g = if hov {
            duotone_icon(glyph, 16.)
        } else {
            icon(glyph, 16.)
        };
        el.child(g.text_color(c("neutral-200")))
    };
    h_flex()
        .rounded(px(radius_tier("lg")))
        .bg(c("neutral-950"))
        .border_1()
        .border_color(c("border-subtle"))
        .shadow(popup_shadow())
        .p(px(4.))
        .gap(px(2.))
        .items_center()
        .child(btn(IconName::Minus, minus_dis, hover == Some(0), false))
        .child(
            h_flex()
                .h(px(28.))
                .rounded(px(radius_tier("md")))
                .px(px(8.))
                .items_center()
                .when(hover == Some(1), |el| el.bg(c("white-a4")))
                .child(txt(
                    12.,
                    14.,
                    FontWeight::MEDIUM,
                    if hover == Some(1) {
                        c("neutral-0")
                    } else {
                        c("neutral-300")
                    },
                    pct,
                )),
        )
        .child(btn(IconName::Plus, plus_dis, hover == Some(2), false))
        .child(div().w(px(1.)).h(px(16.)).bg(c("white-a8")))
        .child(btn(IconName::Expand, false, hover == Some(3), focus_fit))
}

/// C9 · place card (board HUD): raised surface r12 with a stroke that brightens
/// on hover / accent on active.
pub fn place_card(label: impl Into<SharedString>, stroke: Hsla, dimmed: bool, mode: Mode) -> Div {
    v_flex()
        .w(px(260.))
        .h(px(56.))
        .rounded(px(radius_tier("xl")))
        .bg(r(mode, "surface-raised"))
        .border_1()
        .border_color(stroke)
        .px(px(16.))
        .items_center()
        .opacity(if dimmed { 0.25 } else { 1. })
        .child(txt(12., 14., FontWeight::MEDIUM, c("neutral-0"), label))
}

/// C9 · tucked tag: hangs under a place card (rounded bottom only, three-side stroke).
pub fn tucked_tag(text: impl Into<SharedString>, dimmed: bool, mode: Mode) -> Div {
    h_flex()
        .w(px(150.))
        .items_center()
        .gap(px(6.))
        .rounded_b(px(radius_tier("lg")))
        .bg(r(mode, "surface-raised"))
        .border_b_1()
        .border_l_1()
        .border_r_1()
        .border_color(c("white-a4"))
        .p(px(3.))
        .pl(px(10.))
        .pr(px(10.))
        .pb(px(4.))
        .ml(px(16.))
        .opacity(if dimmed { 0.25 } else { 1. })
        .child(icon(IconName::Clock, 12.).text_color(c("neutral-400")))
        .child(txt(11., 15., FontWeight::NORMAL, c("neutral-400"), text))
}

/// C10 · sticky note: tone well bg + tone ink, shadow sm, optional editing ring.
pub fn sticky_note(
    bg: Hsla,
    ink: Hsla,
    text: impl Into<SharedString>,
    meta: impl Into<SharedString>,
    editing: bool,
    dimmed: bool,
) -> Div {
    v_flex()
        .w(px(180.))
        .rounded(px(radius_tier("sm")))
        .bg(bg)
        .border_2()
        .border_color(if editing {
            c("neutral-200")
        } else {
            gpui_kit::transparent_white()
        })
        .shadow(vec![
            BoxShadow::new(px(0.), px(2.), c("black-a60")).blur_radius(px(6.)),
        ])
        .p(px(12.))
        .gap(px(10.))
        .opacity(if dimmed { 0.4 } else { 1. })
        .child(txt(12., 18., FontWeight::NORMAL, ink, text).w(px(156.)))
        .child(
            h_flex()
                .items_center()
                .child(txt(11., 15., FontWeight::NORMAL, ink, meta).opacity(0.6))
                .child(div().flex_1())
                .child(icon(IconName::Link, 12.).text_color(ink)),
        )
}

// ── ORGANISMS · bookkeepy custom (D1–D3 board cards) ────────────────────

/// D1/D2 · outline pill: h 18, radius full, 1px border-strong outline, transparent
/// bg, caption-size label (period chips, version pills).
pub fn outline_pill(label: impl Into<SharedString>, _mode: Mode) -> Div {
    h_flex()
        .h(px(18.))
        .px(px(6.))
        .items_center()
        .rounded_full()
        .border_1()
        .border_color(c("neutral-700"))
        .child(txt(10., 14., FontWeight::MEDIUM, c("neutral-300"), label))
}

/// D1 · diverging in/out bars: 16 column pairs in a 40px-tall strip, bar w 6 r 1,
/// pitch 14.5; `in` grows up from y 20 (money-in), `out` grows down from y 22
/// (money-negative); no-activity pairs are 2px neutral-750 stubs.
pub fn diverging_bars(pairs: &[(f32, f32)], mode: Mode) -> Div {
    let mut strip = div().relative().w_full().h(px(40.));
    let in_c = r(mode, "money-in");
    let out_c = r(mode, "money-negative");
    let stub_c = c("neutral-750");
    for (i, (hi, ho)) in pairs.iter().enumerate() {
        let left = i as f32 * 14.5;
        let (ci, ho_top, hc) = if *hi <= 2. && *ho <= 2. {
            (stub_c, 20., 2.)
        } else {
            (in_c, 20. - hi, *hi)
        };
        strip = strip.child(
            div()
                .absolute()
                .left(px(left))
                .top(px(ho_top))
                .w(px(6.))
                .h(px(hc))
                .rounded(px(1.))
                .bg(ci),
        );
        let oc = if *hi <= 2. && *ho <= 2. {
            stub_c
        } else {
            out_c
        };
        strip = strip.child(
            div()
                .absolute()
                .left(px(left))
                .top(px(22.))
                .w(px(6.))
                .h(px(if *hi <= 2. && *ho <= 2. { 2. } else { *ho }))
                .rounded(px(1.))
                .bg(oc),
        );
    }
    strip
}

/// D1 account card interaction/privacy state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AcctIx {
    /// rest: white-a4 hairline.
    Rest,
    /// hover: white-a12 hairline.
    Hover,
    /// selected: accent @ 40% hairline.
    Selected,
    /// privacy hidden: balance masked, bars keep shape, rest hairline.
    Hidden,
    /// first load: skeleton bars + balance.
    Loading,
}

/// D1 account card parameters (clippy: one struct instead of 8 args).
pub struct AcctCard {
    /// account name (head row).
    pub name: SharedString,
    /// period chip label (e.g. "3 mo / w").
    pub period: SharedString,
    /// amount sign ("", "−", "+", "≈").
    pub sign: String,
    /// amount digits.
    pub digits: String,
    /// currency caption.
    pub currency: String,
    /// 16 diverging in/out bar pairs.
    pub pairs: Vec<(f32, f32)>,
    /// interaction / privacy / loading state.
    pub ix: AcctIx,
}

/// D1 · account card: w 260, p 16, r 16, surface-raised, hairline per state;
/// head (name + period pill) + amount (Md) + diverging bars (or skeletons).
pub fn account_card(p: AcctCard, mode: Mode) -> Div {
    let AcctCard {
        name,
        period,
        sign,
        digits,
        currency,
        pairs,
        ix,
    } = p;
    let pairs = &pairs;
    let outline = match ix {
        AcctIx::Rest | AcctIx::Hidden | AcctIx::Loading => c("white-a4"),
        AcctIx::Hover => c("white-a12"),
        AcctIx::Selected => r(mode, "accent").opacity(0.4),
    };
    let body = match ix {
        AcctIx::Loading => v_flex()
            .gap(px(8.))
            .child(
                div()
                    .w(px(80.))
                    .h(px(10.))
                    .rounded(px(2.))
                    .bg(c("neutral-850")),
            )
            .child(
                div()
                    .w(px(120.))
                    .h(px(20.))
                    .rounded(px(2.))
                    .bg(c("neutral-850")),
            )
            .child(
                div()
                    .w_full()
                    .h(px(40.))
                    .rounded(px(4.))
                    .bg(c("neutral-850")),
            ),
        _ => v_flex()
            .gap(px(12.))
            .child(
                h_flex()
                    .items_center()
                    .gap(px(8.))
                    .child(txt(12., 14., FontWeight::MEDIUM, c("neutral-0"), name).flex_1())
                    .child(outline_pill(period, mode)),
            )
            .child(amount(
                &sign,
                &digits,
                &currency,
                c("neutral-0"),
                AmountSz::Md,
                ix == AcctIx::Hidden,
                mode,
            ))
            .child(diverging_bars(pairs, mode)),
    };
    v_flex()
        .w(px(260.))
        .p(px(16.))
        .gap(px(12.))
        .rounded(px(radius_tier("2xl")))
        .bg(r(mode, "surface-raised"))
        .border_1()
        .border_color(outline)
        .child(body)
}

/// D2 net worth card variant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NwIx {
    /// now: raised surface, white-a4 hairline.
    Now,
    /// privacy hidden: every amount masked.
    Hidden,
    /// forecast: steel-tinted bg + steel hairline, ≈ ink.
    Forecast,
}

/// D2 · 36-bar trend strip: h 80, gap 3, flex-1 bars r 1 in neutral-800, the
/// current (last) bar in data-2.
pub fn trend_bars(heights: &[f32], _mode: Mode) -> Div {
    let cur = c("data-2");
    let base = c("neutral-800");
    h_flex()
        .items_end()
        .gap(px(3.))
        .w_full()
        .h(px(80.))
        .children(heights.iter().enumerate().map(|(i, h)| {
            div()
                .flex_1()
                .h(px(*h))
                .rounded(px(1.))
                .bg(if i == heights.len() - 1 { cur } else { base })
        }))
}

/// D2 net worth card parameters (clippy: one struct instead of 11 args).
pub struct NwCard {
    /// balance sign ("", "≈").
    pub sign: String,
    /// balance digits.
    pub digits: String,
    /// currency caption.
    pub currency: String,
    /// delta sign ("+", "≈").
    pub delta_sign: String,
    /// delta digits.
    pub delta_digits: String,
    /// delta trailing caption ("this month" / "/ month forecast").
    pub delta_cap: SharedString,
    /// 36 trend bar heights.
    pub trend: Vec<f32>,
    /// assets digits.
    pub assets: String,
    /// debts digits.
    pub debts: String,
    /// now / hidden / forecast.
    pub ix: NwIx,
}

/// D2 · net worth card: w 440, p 24, r 16; kicker + Xl amount + delta row with
/// direction mark + 36-bar trend + assets/debts split.
pub fn net_worth_card(p: NwCard, mode: Mode) -> Div {
    let NwCard {
        sign,
        digits,
        currency,
        delta_sign,
        delta_digits,
        delta_cap,
        trend,
        assets,
        debts,
        ix,
    } = p;
    let trend = &trend;
    let fc = r(mode, "money-forecast");
    let (bg, outline, amt_ink, delta_ink, cap_ink) = match ix {
        NwIx::Now => (
            r(mode, "surface-raised"),
            c("white-a4"),
            c("neutral-0"),
            r(mode, "money-in"),
            c("neutral-400"),
        ),
        NwIx::Hidden => (
            r(mode, "surface-raised"),
            c("white-a4"),
            c("neutral-0"),
            r(mode, "money-in"),
            c("neutral-400"),
        ),
        NwIx::Forecast => (c("steel-900").opacity(0.53), fc, fc, fc, fc),
    };
    let masked = ix == NwIx::Hidden;
    let split_amt = |sign: &str, digits: &str, ink: Hsla| {
        amount(sign, digits, "RON", ink, AmountSz::Sm, masked, mode)
    };
    let assets = assets.as_str();
    let debts = debts.as_str();
    v_flex()
        .w(px(440.))
        .p(px(24.))
        .gap(px(12.))
        .rounded(px(radius_tier("2xl")))
        .bg(bg)
        .border_1()
        .border_color(outline)
        .child(txt(
            10.,
            12.,
            FontWeight::MEDIUM,
            c("neutral-400"),
            "net worth",
        ))
        .child(amount(
            &sign,
            &digits,
            &currency,
            amt_ink,
            AmountSz::Xl,
            masked,
            mode,
        ))
        .child(
            h_flex()
                .items_center()
                .gap(px(4.))
                .child(dir_mark(
                    IconName::ArrowDownLeft,
                    if masked { c("neutral-400") } else { delta_ink },
                ))
                .child(amount(
                    &delta_sign,
                    &delta_digits,
                    "RON",
                    if masked { c("neutral-400") } else { delta_ink },
                    AmountSz::Sm,
                    masked,
                    mode,
                ))
                .child(txt(11., 15., FontWeight::NORMAL, cap_ink, delta_cap)),
        )
        .child(trend_bars(trend, mode))
        .child(
            h_flex().gap(px(24.)).children([
                v_flex()
                    .gap(px(2.))
                    .child(txt(
                        11.,
                        15.,
                        FontWeight::NORMAL,
                        c("neutral-400"),
                        "assets",
                    ))
                    .child(split_amt("", assets, c("neutral-0"))),
                v_flex()
                    .gap(px(2.))
                    .child(txt(11., 15., FontWeight::NORMAL, c("neutral-400"), "debts"))
                    .child(split_amt("−", debts, c("neutral-0"))),
            ]),
        )
}

/// D3 todo tone (icon ink only).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TodoTone {
    /// accent (duotone on hover).
    Accent,
    /// warning.
    Warning,
    /// neutral icon ink.
    Neutral,
}

/// D3 · todo row: h 52, r 6, px 12, gap 12; 16px tone icon, title + source caption,
/// trailing caret-right. `bg` paints the interaction plate (transparent at rest).
pub fn todo_row(
    glyph: IconName,
    tone: TodoTone,
    duotone: bool,
    title: impl Into<SharedString>,
    caption: impl Into<SharedString>,
    bg: Hsla,
    _mode: Mode,
) -> Div {
    let ink = match tone {
        TodoTone::Accent => c("accent"),
        TodoTone::Warning => c("amber-500"),
        TodoTone::Neutral => c("neutral-200"),
    };
    let g = if duotone {
        duotone_icon(glyph, 16.)
    } else {
        icon(glyph, 16.)
    };
    h_flex()
        .w_full()
        .h(px(52.))
        .items_center()
        .gap(px(12.))
        .rounded(px(radius_tier("md")))
        .px(px(12.))
        .bg(bg)
        .child(g.text_color(ink))
        .child(
            v_flex()
                .flex_1()
                .gap(px(2.))
                .child(txt(12., 14., FontWeight::NORMAL, c("neutral-0"), title))
                .child(txt(11., 15., FontWeight::NORMAL, c("neutral-400"), caption)),
        )
        .child(icon(IconName::ChevronRight, 12.).text_color(c("neutral-400")))
}

/// D3 · count pill: h 16, radius full, neutral-200 bg, neutral-925 ink, 10/600.
pub fn count_pill(n: impl Into<SharedString>) -> Div {
    h_flex()
        .h(px(16.))
        .px(px(5.))
        .items_center()
        .rounded_full()
        .bg(c("neutral-200"))
        .child(txt(10., 12., FontWeight::SEMIBOLD, c("neutral-925"), n))
}
