// SPDX-License-Identifier: GPL-3.0-or-later
//! The app's root view (M3-37 + M3-53): hosts `ui::screens::AppShell`. In two modes:
//! - normal: an open session exists → shell with nav.
//! - first run (no profile): onboarding-only shell; its finish handler creates the
//!   first profile + account (profile registry + audited command), opens the session,
//!   and swaps the shell into normal mode.

use std::rc::Rc;

use bookkeepy_app_services::App as ServicesApp;
use bookkeepy_profile::{Registry, app_data_dir};
use bookkeepy_ui::api::screens::{AppShell, OnboardingResult};
use gpui_kit::{AppContext as _, Context, Entity, IntoElement, Render, Window};

/// The root view of the app window.
pub struct ShellView {
    /// The shell (chrome + nav + screens).
    pub shell: Entity<AppShell>,
}

impl ShellView {
    /// Normal mode: an open session exists.
    pub fn new(
        services: Rc<ServicesApp>,
        first_run: bool,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) -> Self {
        let shell = cx.new(|cx| AppShell::new(services, first_run, window, cx));
        Self { shell }
    }

    /// First-run mode: onboarding only; finishing creates profile + account + session.
    pub fn onboarding(window: &mut Window, cx: &mut Context<'_, Self>) -> Self {
        let this = cx.weak_entity();
        let data_dir = app_data_dir();
        let on_finish =
            move |result: OnboardingResult, _window: &mut Window, cx: &mut gpui_kit::App| {
                match create_first_profile(&data_dir, &result) {
                    Ok((_id, services)) => {
                        if let Some(this) = this.upgrade() {
                            let services = Rc::new(services);
                            this.update(cx, |view, cx| {
                                view.shell.update(cx, |shell, cx| {
                                    shell.enter_shell(services, cx);
                                });
                            });
                        }
                    }
                    Err(e) => {
                        eprintln!("bookkeepy: onboarding failed: {} ({})", e, e.code());
                        bookkeepy_ui::api::surfaces::notify(
                            cx,
                            bookkeepy_ui::api::surfaces::Notification::error(
                                "BK-APP-0001",
                                e.to_string(),
                            ),
                        );
                    }
                }
            };
        let shell = cx.new(|cx| AppShell::onboarding(Rc::new(on_finish), window, cx));
        Self { shell }
    }
}

/// Create the first profile + its first account, then open the session (M3-53 wiring).
fn create_first_profile(
    data_dir: &std::path::Path,
    result: &OnboardingResult,
) -> Result<(bookkeepy_core::EntityId, ServicesApp), crate::error::AppError> {
    let mut registry = Registry::load(data_dir)?;
    // The onboarding color step supplies a real `#rrggbb` from the theme hue palette;
    // the registry validates the format (BK-PROFILE-0001 rejects token names).
    let profile = registry.create_profile(data_dir, &result.profile_name, &result.profile_color)?;
    let services = ServicesApp::open(data_dir, profile.id)?;
    bookkeepy_app_services::api::commands::create_account(
        services.db(),
        services.bus(),
        &result.account_name,
        bookkeepy_app_services::AccountType::Asset,
        &result.account_currency,
        "onboarding: first account",
    )?;
    Ok((profile.id, services))
}

impl Render for ShellView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<'_, Self>) -> impl IntoElement {
        self.shell.clone()
    }
}
