// SPDX-License-Identifier: GPL-3.0-or-later
// ── ORGANISMS · 01 — title bar, sidebar, dialog, alert, notification, table ───
/// O1–O8 sheet presets (references/designlanguage ORGANISMS · 01).
use super::atoms::icon;
use super::popups::popup_shadow;
use super::{Mode, prim_hsla, radius_tier, role_hsla};
use gpui_kit::assets::IconName;
use gpui_kit::base::{h_flex, v_flex};
use gpui_kit::component::StyledExt as _;
use gpui_kit::{
    BoxShadow, Div, FontWeight, Hsla, IntoElement as _, ParentElement as _, SharedString,
    StyleRefinement, Styled as _, div, px,
};

fn c(alias: &str) -> Hsla {
    prim_hsla(alias).unwrap_or_default()
}
fn r(mode: Mode, role: &str) -> Hsla {
    role_hsla(mode, role).unwrap_or_default()
}

include!("a.rs");
include!("b.rs");
