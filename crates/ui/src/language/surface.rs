// SPDX-License-Identifier: GPL-3.0-or-later
/// Surface presets — the design's panel surfaces (TOKENS §02 surfaces: `surface`
/// #171717 spec panels, `surface-raised` #1c1c1c cards, `popover` #222222 floating
/// panels). All borderless — the design language avoids hard separators.
use super::{Mode, radius_role, role_hsla};
use gpui_kit::{Div, Styled as _, px};

/// A card: `surface-raised` fill + radius-card (rx16), NO border (TEMPLATES demo
/// cards are plain #1c1c1c rx16 fills). `mode` = the active theme mode.
pub fn card(div: Div, mode: Mode) -> Div {
    let mut div = div.border_0();
    if let Some(bg) = role_hsla(mode, "surface-raised") {
        div = div.bg(bg);
    }
    div.rounded(px(radius_role("card")))
}

/// A dialog panel on the design surface: `surface-raised` rx20 borderless over the
/// scrim (ORGANISMS · 01 dialog: 440x327 rx20 #1c1c1c on scrim black@60%).
pub fn dialog<D>(d: D, mode: Mode) -> D
where
    D: gpui_kit::Styled,
{
    let mut d = d.border_0().rounded(px(radius_role("dialog")));
    if let Some(bg) = role_hsla(mode, "surface-raised") {
        d = d.bg(bg);
    }
    d
}

/// A group box: `surface` fill + radius-card, borderless (TOKENS §02 `surface`).
pub fn group_box<G>(g: G, mode: Mode) -> G
where
    G: gpui_kit::Styled,
{
    let mut g = g.border_0().rounded(px(radius_role("card")));
    if let Some(bg) = role_hsla(mode, "surface") {
        g = g.bg(bg);
    }
    g
}

/// A spec/demo panel exactly as the design sheets draw their caption cards:
/// `surface` #171717 rx16, borderless (ATOMS/ORGANISMS/CHARTS sheets).
pub fn spec_panel(div: Div, mode: Mode) -> Div {
    let mut div = div.border_0();
    if let Some(bg) = role_hsla(mode, "surface") {
        div = div.bg(bg);
    }
    div.rounded(px(radius_role("card")))
}

/// A floating panel exactly as the design draws popovers/menus/hover cards:
/// `popover` #222222 rx12, borderless (MOLECULES · 01 panels).
pub fn popup_panel(div: Div, mode: Mode) -> Div {
    let mut div = div.border_0();
    if let Some(bg) = role_hsla(mode, "popover") {
        div = div.bg(bg);
    }
    div.rounded(px(radius_role("popover")))
}
