// SPDX-License-Identifier: GPL-3.0-or-later
/// Group/disclosure/feedback molecule presets — MOLECULES · 02 sheet
/// (toggle group, radio group, input group, dropdown button, hover card,
/// collapsible, accordion, alert, description list, clipboard, pagination,
/// stepper). Painted cells pin the sheet-exact geometry; rest cells in the
/// gallery are the live stock components.
use super::atoms::icon;
use super::{Mode, prim_hsla, role_hsla};
use gpui_kit::assets::IconName;
use gpui_kit::base::{h_flex, v_flex};
use gpui_kit::component::StyledExt as _;
use gpui_kit::{
    Div, FontWeight, ParentElement as _, SharedString, StyleRefinement, Styled as _, div, px,
};

fn c(alias: &str) -> gpui_kit::Hsla {
    prim_hsla(alias).unwrap_or_default()
}
fn r(mode: Mode, role: &str) -> gpui_kit::Hsla {
    role_hsla(mode, role).unwrap_or_default()
}

include!("a.rs");
include!("b.rs");
