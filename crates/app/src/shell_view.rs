// SPDX-License-Identifier: GPL-3.0-or-later
//! The app's root view (M3-27 scaffold): window chrome only — the real screens land in
//! M3-D. Kept deliberately minimal so the binary boots; the gallery remains the place
//! where components are designed (RULE-UI-006).

use gpui_kit::base::v_flex;
use gpui_kit::component::TitleBar;
use gpui_kit::{
    Context, IntoElement, ParentElement as _, Render, SharedString, Styled as _, Window, div, px,
};

/// The root view of the app window.
pub struct ShellView;

impl ShellView {
    /// A new root view.
    pub fn new() -> Self {
        ShellView
    }
}

impl Default for ShellView {
    fn default() -> Self {
        Self::new()
    }
}

impl Render for ShellView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<'_, Self>) -> impl IntoElement {
        v_flex()
            .size_full()
            .child(TitleBar::new().child(SharedString::from("Bookkeepy 1")))
            .child(
                div()
                    .flex_1()
                    .p_4()
                    .text_size(px(14.))
                    .child(SharedString::from(format!(
                        "Bookkeepy 1 v{} — boot ok",
                        bookkeepy_build_info::VERSION
                    )))
                    .child(div().text_size(px(12.)).child(SharedString::from(format!(
                        "channel: {}",
                        bookkeepy_build_info::CHANNEL
                    )))),
            )
            .into_any_element()
    }
}
