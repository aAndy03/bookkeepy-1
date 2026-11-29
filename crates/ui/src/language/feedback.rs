// SPDX-License-Identifier: GPL-3.0-or-later
/// Feedback presets — alert banners are the design's hue WELL fills (900) with NO border
/// and the card radius (MOLECULES · 02 alert: rx16 in the semantic well, light glyph).
/// gpui's alert bg is a 4% hue wash; this pins the drawn well fill per tone.
use super::{Mode, prim_hsla, radius_role, role_hsla};
use gpui_kit::component::alert::Alert;
use gpui_kit::{Styled as _, px};

/// The alert tone, selecting the matching well token (MOLECULES · 02 alert wells).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlertTone {
    /// `accent-subtle` well + `accent-foreground` glyph.
    Accent,
    /// `cyan-900` well.
    Info,
    /// `success-subtle`.
    Success,
    /// `amber-900` well.
    Warning,
    /// `danger-subtle`.
    Danger,
}

/// An alert banner on the design surface: well fill, borderless, radius-card, with
/// the title in `icon` ink and the glyph in the light tint (MOLECULES · 02 alert:
/// title #d1d1d1/#ededed, light icon variant — not the raw hue).
pub fn alert(alert: Alert, tone: AlertTone, mode: Mode) -> Alert {
    let well = match tone {
        AlertTone::Accent => role_hsla(mode, "accent-subtle"),
        AlertTone::Info => prim_hsla("cyan-900"),
        AlertTone::Success => role_hsla(mode, "success-subtle"),
        AlertTone::Warning => prim_hsla("amber-900"),
        AlertTone::Danger => role_hsla(mode, "danger-subtle"),
    };
    let mut alert = alert
        .border_0()
        .rounded(px(radius_role("card")))
        .text_color(role_hsla(mode, "icon").unwrap_or_default());
    if let Some(bg) = well {
        alert = alert.bg(bg);
    }
    alert
}

/// A toast notification on the design surface: borderless `surface-raised` rx20 card
/// (ORGANISMS · 01 notification: 380x238 rx20 #1c1c1c, no hard border — gpui draws
/// a 1px `border` outline by default).
pub fn notification<N>(n: N, mode: Mode) -> N
where
    N: gpui_kit::Styled,
{
    let mut n = n.border_0().rounded(px(radius_role("dialog")));
    if let Some(bg) = role_hsla(mode, "surface-raised") {
        n = n.bg(bg);
    }
    n
}
