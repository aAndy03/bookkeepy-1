// SPDX-License-Identifier: GPL-3.0-or-later
//! The shared empty state (M3-52): centered icon + title + subcopy + CTA, per the
//! design language's "empty" molecule. Every screen uses this instead of a blank area.
//! Token-only styling (M3-13); all copy comes from locale keys (RULE-UI-005).

use gpui_kit::base::{h_flex, v_flex};
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::component::Sizable as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::{
    App, IntoElement, ParentElement as _, RenderOnce, SharedString, Styled as _, Window, div, px,
};

/// CTA click handler.
pub type CtaHandler = std::rc::Rc<dyn Fn(&mut Window, &mut App)>;

/// One empty state: icon-ish glyph + title + subcopy + optional CTA.
#[derive(IntoElement)]
pub struct EmptyState {
    glyph: SharedString,
    title: SharedString,
    subcopy: SharedString,
    cta: Option<(SharedString, String)>,
    on_cta: Option<CtaHandler>,
}

impl EmptyState {
    /// Build from localized strings; `cta` = (label, action id) reported on click.
    pub fn new(
        glyph: impl Into<SharedString>,
        title: impl Into<SharedString>,
        subcopy: impl Into<SharedString>,
        cta: Option<(impl Into<SharedString>, impl Into<String>)>,
    ) -> Self {
        Self {
            glyph: glyph.into(),
            title: title.into(),
            subcopy: subcopy.into(),
            cta: cta.map(|(l, a)| (l.into(), a.into())),
            on_cta: None,
        }
    }

    /// CTA click handler.
    pub fn on_cta(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_cta = Some(std::rc::Rc::new(f));
        self
    }
}

impl RenderOnce for EmptyState {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let mut col = v_flex()
            .w_full()
            .items_center()
            .gap_2()
            .py_10()
            .child(
                div()
                    .text_size(px(28.))
                    .text_color(theme.muted_foreground)
                    .child(self.glyph),
            )
            .child(
                div()
                    .text_size(px(15.))
                    .text_color(theme.foreground)
                    .child(self.title),
            )
            .child(
                div()
                    .text_size(px(13.))
                    .text_color(theme.muted_foreground)
                    .child(self.subcopy),
            );
        if let Some((label, _action)) = self.cta {
            let mut b = Button::new("empty-cta").label(label).ghost().small();
            if let Some(f) = self.on_cta {
                b = b.on_click(move |_ev, window, cx| f(window, cx));
            }
            col = col.child(h_flex().pt_2().child(b));
        }
        col
    }
}
