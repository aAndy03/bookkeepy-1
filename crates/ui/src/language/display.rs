// SPDX-License-Identifier: GPL-3.0-or-later
/// Display presets — badges/tags/avatars per ATOMS · 02 + TOKENS §02: tags are pills on
/// the hue wells (900) with the light tint (300) as ink; the neutral tag sits on
/// `control`; avatars are borderless circles.
use super::{Mode, prim_hsla, radius_tier, role_hsla};
use bookkeepy_primary_data::theme::style;
use gpui_kit::assets::IconName;
use gpui_kit::base::h_flex;
use gpui_kit::component::avatar::Avatar;
use gpui_kit::component::tag::Tag;
use gpui_kit::{
    DefiniteLength, Div, FontWeight, IntoElement, ParentElement as _, SharedString, Styled as _,
    div, px,
};

/// Apply a named type style (`data/theme/typography.toml`) to any styled element.
fn type_style<S: gpui_kit::Styled>(el: S, id: &str) -> S {
    let mut el = el;
    if let Some(s) = style(id) {
        el = el
            .text_size(px(s.size_px as f32))
            .line_height(DefiniteLength::Fraction(
                s.line_height_px as f32 / s.size_px as f32,
            ))
            .font_weight(FontWeight::from(s.weight as f32));
        if s.tabular {
            el = el.font_features(gpui_kit::FontFeatures(std::sync::Arc::new(vec![(
                "tnum".into(),
                1,
            )])));
        }
    }
    el
}

/// The tag tone, selecting the matching well + tint token pair (ATOMS · 02).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TagTone {
    /// The neutral tag: `control` fill + `secondary-foreground` ink.
    Neutral,
    /// `accent-subtle` well + `accent-foreground` tint.
    Accent,
    /// `success-subtle` + `success-foreground`.
    Success,
    /// `warning-subtle` well + `warning-foreground`.
    Warning,
    /// `danger-subtle` + `danger-foreground`.
    Danger,
    /// `info-subtle` well + `info-foreground`.
    Info,
}

impl TagTone {
    /// (well fill, tint ink) for the subtle style; the outline style reuses the
    /// hue-500 @ 40% border + hue-300 ink.
    fn well_tint(self, mode: Mode) -> (Option<gpui_kit::Hsla>, Option<gpui_kit::Hsla>) {
        match self {
            TagTone::Neutral => (
                role_hsla(mode, "control"),
                role_hsla(mode, "secondary-foreground"),
            ),
            TagTone::Accent => (
                role_hsla(mode, "accent-subtle"),
                role_hsla(mode, "accent-foreground"),
            ),
            TagTone::Success => (
                role_hsla(mode, "success-subtle"),
                role_hsla(mode, "success-foreground"),
            ),
            TagTone::Warning => (
                role_hsla(mode, "warning-subtle"),
                role_hsla(mode, "warning-foreground"),
            ),
            TagTone::Danger => (
                role_hsla(mode, "danger-subtle"),
                role_hsla(mode, "danger-foreground"),
            ),
            TagTone::Info => (
                role_hsla(mode, "info-subtle"),
                role_hsla(mode, "info-foreground"),
            ),
        }
    }

    /// hue-500 @ 40% — the outline border color (e.g. `#f5823a66` for accent).
    fn border_40(self) -> Option<gpui_kit::Hsla> {
        let alias = match self {
            TagTone::Neutral => "neutral-700",
            TagTone::Accent => "orange-500",
            TagTone::Success => "green-500",
            TagTone::Warning => "amber-500",
            TagTone::Danger => "red-500",
            TagTone::Info => "cyan-500",
        };
        prim_hsla(alias).map(|c| c.opacity(0.4))
    }
}

/// The sheet's tag geometry: h20, padding 0 6px, radius-sm (4), `tag` type style
/// (11/500 lh15). The 24px size variant is [`tag_tall`]; filter pills use
/// [`Tag::rounded_full`]. Instance refinement lands last in Tag's render, so these
/// win over the component's own padding/size mapping.
fn tag_geometry(tag: Tag) -> Tag {
    type_style(tag.h(px(20.)).px(px(6.)), "tag")
        .rounded(px(radius_tier("sm")))
        .gap(px(4.))
}

/// A subtle tag: tone well fill + tint ink, no border (ATOMS · 02 tone × style:
/// subtle = the default state).
pub fn tag_soft(tag: Tag, tone: TagTone, mode: Mode) -> Tag {
    let (well, tint) = tone.well_tint(mode);
    let mut tag = tag_geometry(tag).border_0();
    if let Some(bg) = well {
        tag = tag.bg(bg);
    }
    if let Some(fg) = tint {
        tag = tag.text_color(fg);
    }
    tag
}

/// An outline tag: transparent fill, 1px hue-500 @ 40% border, tint ink.
pub fn tag_outline(tag: Tag, tone: TagTone, mode: Mode) -> Tag {
    let (_, tint) = tone.well_tint(mode);
    let mut tag = tag_geometry(tag)
        .bg(gpui_kit::transparent_white())
        .border_1();
    if let Some(b) = tone.border_40() {
        tag = tag.border_color(b);
    }
    if let Some(fg) = tint {
        tag = tag.text_color(fg);
    }
    tag
}

/// The 24px tag size (padding 0 8px, same type style).
pub fn tag_tall(tag: Tag) -> Tag {
    type_style(tag.h(px(24.)).px(px(8.)), "tag")
}

/// The badge tone — one semantic color family per tone (ATOMS · 02: neutral ·
/// accent · success · warning · danger · info).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BadgeTone {
    /// neutral-200 fill, dark ink.
    Neutral,
    /// orange-500 fill, dark ink.
    Accent,
    /// green-500 fill, dark ink.
    Success,
    /// amber-500 fill, dark ink.
    Warning,
    /// red-500 fill, white ink.
    Danger,
    /// cyan-500 fill, dark ink.
    Info,
}

impl BadgeTone {
    /// (fill, ink): hue-500 fill with dark ink, except danger (red-500 + white)
    /// and neutral (neutral-200 + neutral-925).
    fn fill_ink(self) -> (Option<gpui_kit::Hsla>, Option<gpui_kit::Hsla>) {
        let (fill, dark) = match self {
            BadgeTone::Neutral => ("neutral-200", true),
            BadgeTone::Accent => ("orange-500", true),
            BadgeTone::Success => ("green-500", true),
            BadgeTone::Warning => ("amber-500", true),
            BadgeTone::Danger => ("red-500", false),
            BadgeTone::Info => ("cyan-500", true),
        };
        (
            prim_hsla(fill),
            prim_hsla(if dark { "neutral-925" } else { "neutral-0" }),
        )
    }
}

/// A count badge: h16 pill, padding 0 5px, `badge` type style (10/600 lh12,
/// tabular), tone fill + ink. `count == 0` renders nothing (the sheet hides it).
pub fn badge_count(count: usize, tone: BadgeTone) -> Option<Div> {
    if count == 0 {
        return None;
    }
    let (fill, ink) = tone.fill_ink();
    let mut el = type_style(
        h_flex()
            .h(px(16.))
            .px(px(5.))
            .items_center()
            .justify_center()
            .rounded_full()
            .child(count.to_string()),
        "badge",
    );
    if let Some(bg) = fill {
        el = el.bg(bg);
    }
    if let Some(fg) = ink {
        el = el.text_color(fg);
    }
    Some(el)
}

/// Count badge as an element; renders an empty placeholder when `count == 0`.
pub fn badge_count_el(count: usize, tone: BadgeTone) -> Div {
    badge_count(count, tone).unwrap_or_else(div)
}

/// A status dot: 8px circle with a 2px ring of the surface it sits on (gpui 0.3
/// has no outline property, so the ring is a 2px border inside a 12px box — the
/// same 8+2 geometry the sheet draws as outline).
pub fn badge_dot(tone: BadgeTone, ring: gpui_kit::Hsla) -> Div {
    let (fill, _) = tone.fill_ink();
    let mut el = div()
        .size(px(12.))
        .rounded_full()
        .border_2()
        .border_color(ring);
    if let Some(bg) = fill {
        el = el.bg(bg);
    }
    el
}

/// An icon badge: 16px disc, 10px glyph in the tone ink, bottom-right anchored.
pub fn badge_icon(icon: IconName, tone: BadgeTone) -> Div {
    let (fill, ink) = tone.fill_ink();
    let mut el = h_flex()
        .size(px(16.))
        .rounded_full()
        .items_center()
        .justify_center()
        .child(super::atoms::icon(icon, 10.));
    if let Some(bg) = fill {
        el = el.bg(bg);
    }
    if let Some(fg) = ink {
        el = el.text_color(fg);
    }
    el
}

/// Anchor a badge over a child element (bell icon, avatar…): the count sits at the
/// top-right corner, the icon badge at the bottom-right (ATOMS · 02 anchored row).
pub fn badge_anchored(anchor: impl IntoElement, badge: Div, top_right: bool) -> Div {
    // self_start so the wrapper hugs the anchor in a column-flex cell — a stretched block would
    // stretch to the cell width and fling the absolute badge to the cell corner.
    // Offsets overlap the anchor's corner like the sheet (pill over the icon's
    // top-right, dot over the avatar's bottom-right).
    let badge = badge.absolute();
    let badge = if top_right {
        badge.top(px(-6.)).right(px(-10.))
    } else {
        badge.bottom(px(-6.)).right(px(-6.))
    };
    div().relative().self_start().child(anchor).child(badge)
}

/// The avatar hue ramp — initials pick a well/tint pair deterministically from the
/// name (ATOMS · 02: hue-900 disc, hue-300 letters, chosen from the name).
const AVATAR_HUES: &[&str] = &[
    "cyan", "lime", "pink", "violet", "orange", "green", "amber", "red", "sand", "steel",
];

fn name_hue(name: &str) -> &'static str {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    let mut h = DefaultHasher::new();
    name.hash(&mut h);
    AVATAR_HUES[(h.finish() as usize) % AVATAR_HUES.len()]
}

fn initials_of(name: &str) -> SharedString {
    // Two words → first letter of each ("Andy Motor" → AM); one word → first two
    // letters ("IO" → IO).
    let mut words = name.split_whitespace();
    let first = words.next().unwrap_or("?");
    let second = words.next();
    let initials = match second {
        Some(w) => format!(
            "{}{}",
            first.chars().next().unwrap_or('?').to_uppercase(),
            w.chars().next().unwrap_or('?').to_uppercase()
        ),
        None => first.chars().take(2).collect::<String>().to_uppercase(),
    };
    SharedString::from(initials)
}

/// Initials avatar at an exact size (16/20/24/32/48): hue-900 disc + hue-300
/// letters, weight 600, text scaled per the sheet (6/8/10/13/19px).
pub fn avatar_initials(name: &str, size_px: u32) -> Div {
    let hue = name_hue(name);
    let well = prim_hsla(&format!("{hue}-900"));
    let tint = prim_hsla(&format!("{hue}-300"));
    let (fs, lh) = match size_px {
        16 => (6., 7.),
        20 => (8., 10.),
        24 => (10., 12.),
        32 => (13., 16.),
        48 => (19., 23.),
        s => (s as f32 * 0.4, s as f32 * 0.48),
    };
    let mut el = div()
        .size(px(size_px as f32))
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(fs))
        .line_height(px(lh))
        .font_weight(FontWeight::SEMIBOLD)
        .child(initials_of(name));
    if let Some(bg) = well {
        el = el.bg(bg);
    }
    if let Some(fg) = tint {
        el = el.text_color(fg);
    }
    el
}

/// Placeholder avatar: `neutral-850` disc + user glyph in `neutral-400` at 60% of
/// the size (ATOMS · 02 placeholder kind).
pub fn avatar_placeholder(size_px: u32, mode: Mode) -> Div {
    let mut el = div()
        .size(px(size_px as f32))
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .child(super::atoms::icon(IconName::User, size_px as f32 * 0.6));
    if let Some(bg) = role_hsla(mode, "surface-overlay") {
        el = el.bg(bg);
    }
    if let Some(fg) = role_hsla(mode, "icon-muted") {
        el = el.text_color(fg);
    }
    el
}

/// The "current profile" ring: 2px accent @ 40% drawn OUTSIDE the disc (gpui 0.3
/// has no outline property, so the ring is a padded wrapper — the sheet's 32px
/// disc + 2px outline = 36px overall).
pub fn avatar_current(el: Div) -> Div {
    match prim_hsla("orange-500") {
        Some(c) => div().p(px(2.)).rounded_full().bg(c.opacity(0.4)).child(el),
        None => el,
    }
}

/// An overlap-stack item: 2px ring of the surface it sits on + −6px overlap
/// (ATOMS · 02 group: −6 overlap, 2px surface ring, +N disc).
pub fn avatar_stack_item(el: Div, ring: gpui_kit::Hsla, first: bool) -> Div {
    let ring_wrap = div().p(px(2.)).rounded_full().bg(ring).child(el);
    if first {
        ring_wrap
    } else {
        ring_wrap.ml(px(-6.))
    }
}

/// The +N overflow disc of an avatar stack: `neutral-800` fill, tint "+N" 10/600.
pub fn avatar_overflow(n: usize, size_px: u32, mode: Mode) -> Div {
    let mut el = div()
        .size(px(size_px as f32))
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(10.))
        .line_height(px(12.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(format!("+{n}"));
    if let Some(bg) = prim_hsla("neutral-800") {
        el = el.bg(bg);
    }
    if let Some(fg) = role_hsla(mode, "secondary-foreground") {
        el = el.text_color(fg);
    }
    el
}

/// An avatar: borderless circle (ATOMS · 02 — the ring appears only in overlap
/// stacks and on the current profile, both composed above).
pub fn avatar(avatar: Avatar) -> Avatar {
    avatar.border_0()
}
