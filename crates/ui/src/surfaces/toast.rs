// SPDX-License-Identifier: GPL-3.0-or-later
//! The toast surface (M3-23, RULE-ERR-005): renders the warning items of the global
//! `NotifyStack` as a bottom-corner stack; each toast has a dismiss affordance that
//! calls `notify::dismiss`. Token-driven chrome (M3-13); severity color from tokens.

use gpui_kit::base::v_flex;
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::component::Sizable as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::{
    App, IntoElement, ParentElement as _, RenderOnce, SharedString, Styled as _, Window, div, px,
};

use super::notify::{self, NotifyStack};

/// The toast overlay: renders all toast-routed notifications of the global stack.
#[derive(IntoElement)]
pub struct ToastOverlay;

impl RenderOnce for ToastOverlay {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let items: Vec<_> = cx
            .try_global::<NotifyStack>()
            .map(|s| s.toasts().cloned().collect())
            .unwrap_or_default();
        let mut stack = v_flex().gap_2().w(px(320.));
        for (i, n) in items.iter().enumerate() {
            let color = match n.severity {
                super::routing::Severity::Warning => theme.warning,
                super::routing::Severity::Error => theme.danger,
                super::routing::Severity::Fatal => theme.danger,
            };
            let code = n
                .code
                .map(|c| SharedString::from(format!("{c} · ")))
                .unwrap_or_default();
            stack = stack.child(
                div()
                    .w_full()
                    .p_3()
                    .rounded(px(8.))
                    .border_1()
                    .border_color(color)
                    .bg(theme.popover)
                    .child(
                        div()
                            .text_size(px(13.))
                            .text_color(theme.foreground)
                            .child(code)
                            .child(SharedString::from(n.message.clone())),
                    )
                    .child(
                        Button::new(format!("toast-dismiss-{i}"))
                            .label("×")
                            .ghost()
                            .small()
                            .on_click(move |_ev, _window, cx| notify::dismiss(cx, i)),
                    ),
            );
        }
        stack
    }
}
