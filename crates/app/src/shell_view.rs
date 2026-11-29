// SPDX-License-Identifier: GPL-3.0-or-later
//! The app's root view (M3-37): the real shell — TitleBar + sidebar nav + content —
//! hosting the M3-D screens over the widget layer. Onboarding shows on first run
//! (M3-53 seam: the shell picks Nav::Onboarding when the profile is fresh).

use std::rc::Rc;

use bookkeepy_app_services::App as ServicesApp;
use bookkeepy_ui::api::screens::{AppShell, Nav};
use gpui_kit::{AppContext as _, Context, Entity, IntoElement, Render, Window};

/// The root view of the app window.
pub struct ShellView {
    /// The shell (chrome + nav + screens).
    pub shell: Entity<AppShell>,
}

impl ShellView {
    /// A new root view over the app services; first run → onboarding nav.
    pub fn new(services: Rc<ServicesApp>, first_run: bool, cx: &mut Context<'_, Self>) -> Self {
        let shell = cx.new(|cx| {
            let mut shell = AppShell::new(services, cx);
            if first_run {
                shell.nav = Nav::Onboarding;
            }
            shell
        });
        Self { shell }
    }
}

impl Render for ShellView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<'_, Self>) -> impl IntoElement {
        self.shell.clone()
    }
}
