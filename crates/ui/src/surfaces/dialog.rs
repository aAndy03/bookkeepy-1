// SPDX-License-Identifier: GPL-3.0-or-later
//! The dialog surface (M3-23, RULE-ERR-005): `error` → this dialog (app continues);
//! `fatal` → the same surface with a Copy-diagnostic action producing a
//! `bookkeepy-diagnostic@1` bundle (wired by the app via `on_copy_diagnostic`).
//! Token-driven chrome (M3-13).

use std::rc::Rc;

use gpui_kit::base::{h_flex, v_flex};
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::component::button::Button;
use gpui_kit::{
    App, IntoElement, ParentElement as _, RenderOnce, SharedString, Styled as _, Window, div, px,
};

use super::routing::Severity;

/// Dismiss callback (OK).
pub type DismissHandler = Rc<dyn Fn(&mut Window, &mut App)>;
/// Copy-diagnostic callback (fatal route): the app fills in the bundle producer.
pub type CopyDiagnosticHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// A dialog surface over one notification.
#[derive(IntoElement)]
pub struct DialogSurface {
    title: SharedString,
    message: SharedString,
    code: Option<&'static str>,
    severity: Severity,
    on_dismiss: Option<DismissHandler>,
    on_copy_diagnostic: Option<CopyDiagnosticHandler>,
}

impl DialogSurface {
    /// An error/fatal dialog for a message (localized by the caller).
    pub fn new(severity: Severity, code: Option<&'static str>, message: impl Into<String>) -> Self {
        let title = match severity {
            Severity::Warning => "Warning",
            Severity::Error => "Error",
            Severity::Fatal => "Fatal error",
        };
        Self {
            title: SharedString::from(title),
            message: SharedString::from(message.into()),
            code,
            severity,
            on_dismiss: None,
            on_copy_diagnostic: None,
        }
    }

    /// Dismiss action (OK).
    pub fn on_dismiss(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_dismiss = Some(Rc::new(f));
        self
    }

    /// Copy-diagnostic action (fatal route only).
    pub fn on_copy_diagnostic(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_copy_diagnostic = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for DialogSurface {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let color = match self.severity {
            Severity::Warning => theme.warning,
            Severity::Error | Severity::Fatal => theme.danger,
        };
        let mut actions = h_flex().gap_2();
        if self.severity == Severity::Fatal
            && let Some(f) = &self.on_copy_diagnostic
        {
            let f = f.clone();
            actions = actions.child(
                Button::new("dialog-copy-diagnostic")
                    .label("Copy diagnostic")
                    .on_click(move |_ev, window, cx| f(window, cx)),
            );
        }
        if let Some(f) = &self.on_dismiss {
            let f = f.clone();
            actions = actions.child(
                Button::new("dialog-ok")
                    .label("OK")
                    .on_click(move |_ev, window, cx| f(window, cx)),
            );
        }
        let code = self
            .code
            .map(|c| SharedString::from(format!("{c} · ")))
            .unwrap_or_default();
        v_flex()
            .w(px(420.))
            .gap_3()
            .p_4()
            .rounded(px(16.))
            .border_1()
            .border_color(color)
            .bg(theme.popover)
            .child(div().text_size(px(15.)).text_color(color).child(self.title))
            .child(
                div()
                    .text_size(px(13.))
                    .text_color(theme.foreground)
                    .child(code)
                    .child(self.message),
            )
            .child(actions)
    }
}
