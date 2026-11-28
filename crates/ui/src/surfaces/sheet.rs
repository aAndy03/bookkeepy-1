// SPDX-License-Identifier: GPL-3.0-or-later
//! The sheet surface (M3-23): a bottom sheet for secondary flows that must not block
//! the app (never-block, RULE-UX-001) — e.g. the timeline's compare/filter panel.
//! Token-driven chrome (M3-13).

use gpui_kit::base::v_flex;
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::{App, IntoElement, ParentElement as _, RenderOnce, Styled as _, Window, px};

/// A bottom sheet wrapping arbitrary content (the caller provides the body).
#[derive(IntoElement)]
pub struct SheetSurface {
    body: gpui_kit::AnyElement,
}

impl SheetSurface {
    /// A sheet over an already-built body element.
    pub fn new(body: impl IntoElement) -> Self {
        Self {
            body: body.into_any_element(),
        }
    }
}

impl RenderOnce for SheetSurface {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        v_flex()
            .w_full()
            .p_4()
            .rounded_t(px(16.))
            .border_1()
            .border_color(theme.border)
            .bg(theme.popover)
            .child(self.body)
    }
}
