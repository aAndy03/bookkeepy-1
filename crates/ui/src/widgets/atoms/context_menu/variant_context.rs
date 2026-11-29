// SPDX-License-Identifier: GPL-3.0-or-later
//! The `menu`/`context` variant of the context-menu atom (M3-22, F21): one entry row
//! of the shared context menu — label + optional shortcut kbd hint, hover highlight,
//! disabled and danger states, all from theme tokens (M3-13).

use gpui_kit::base::h_flex;
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::{
    App, InteractiveElement as _, ParentElement as _, SharedString, Styled as _, div, px,
};

use super::menu::MenuEntry;
use super::source::ContextMenu;
use crate::traits::ids;

impl ContextMenu {
    /// Toggle the `menu` capability trait on: the `context` variant renders (F21).
    /// The toggle goes through the traits manager (RULE-UI-012), never a direct write.
    pub fn context(mut self) -> Self {
        self.traits_mut().enable(ids::MENU);
        self
    }
}

/// Render one menu entry row; `hovered` marks the keyboard/mouse highlight.
pub fn entry_row(
    id: &str,
    entry: &MenuEntry,
    hovered: bool,
    cx: &App,
) -> gpui_kit::Stateful<gpui_kit::Div> {
    let theme = cx.theme();
    let (bg, fg) = if !entry.enabled {
        (None, theme.muted_foreground)
    } else if entry.danger {
        (hovered.then_some(theme.danger_hover), theme.danger)
    } else if hovered {
        (Some(theme.background), theme.foreground)
    } else {
        (None, theme.foreground)
    };
    let mut row = h_flex()
        .id(SharedString::from(id.to_string()))
        .items_center()
        .gap_2()
        .w_full()
        .px_2()
        .py_1()
        .rounded(px(6.))
        .text_size(px(13.))
        .text_color(fg)
        .child(SharedString::from(entry.label.clone()));
    if let Some(bg) = bg {
        row = row.bg(bg);
    }
    if let Some(kbd) = &entry.shortcut {
        row = row.child(
            div()
                .ml_auto()
                .text_size(px(11.))
                .text_color(theme.muted_foreground)
                .child(SharedString::from(kbd.clone())),
        );
    }
    row
}
