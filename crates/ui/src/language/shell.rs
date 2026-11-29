// SPDX-License-Identifier: GPL-3.0-or-later
/// Shell presets — TEMPLATES · shell + ORGANISMS · 01, so the app shell and any new
/// window build identically from the tokens: one call per shell region.
use bookkeepy_primary_data::theme::layout;
use gpui_kit::component::sidebar::{Sidebar, SidebarItem};
use gpui_kit::{Styled as _, px};

/// The app sidebar at the design's expanded width (ORGANISMS · 01: 284px; the
/// collapsed 72px state is the same component with `.collapsed(true)`) with the
/// 2px trailing divider line (same sheet: "2px border-strong on the trailing edge").
pub fn sidebar<E: SidebarItem>(sidebar: Sidebar<E>) -> Sidebar<E> {
    sidebar
        .w(px(layout().sidebar_expanded_px as f32))
        .border_r(px(layout().sidebar_divider_px as f32))
}
