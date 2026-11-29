// SPDX-License-Identifier: GPL-3.0-or-later
//! The app shell (M3-37): TitleBar + sidebar nav + content area, following the
//! design-language shell pattern (sidebar width from `data/theme/layout.toml`,
//! token-only colors). Nav is a pure registry-driven enum (tested); the view swaps the
//! retained child screen views. First run (no profile) → onboarding mode: the shell
//! holds no services until onboarding creates the first profile (M3-53).

use std::rc::Rc;

use bookkeepy_app_services::App as ServicesApp;
use gpui_kit::base::{h_flex, v_flex};
use gpui_kit::component::sidebar::{Sidebar, SidebarGroup, SidebarMenuItem};
use gpui_kit::component::{ActiveTheme as _, Side, TitleBar};
use gpui_kit::{
    AnyView, AppContext as _, Context, IntoElement, ParentElement as _, Render, SharedString,
    Styled as _, Window, div, px,
};

use super::accounts::AccountsScreen;
use super::onboarding::{FinishHandler, OnboardingScreen};
use super::transactions::TransactionsScreen;
use crate::i18n;

/// The app's screens (nav registry — new screens register here, M3-37).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Nav {
    /// Onboarding (first run).
    Onboarding,
    /// Accounts screen.
    Accounts,
    /// Transactions screen.
    Transactions,
}

impl Nav {
    /// All nav entries in sidebar order (onboarding hidden once a profile exists).
    pub const ALL: [Nav; 2] = [Nav::Accounts, Nav::Transactions];

    /// The locale key of the screen title.
    pub fn title_key(self) -> &'static str {
        match self {
            Nav::Onboarding => "onboarding.welcome",
            Nav::Accounts => "screen.accounts.title",
            Nav::Transactions => "screen.transactions.title",
        }
    }
}

/// The app shell view: chrome + nav + content. In onboarding mode (first run) the
/// services handle is absent and only the onboarding screen renders.
pub struct AppShell {
    services: Option<Rc<ServicesApp>>,
    /// Current nav.
    pub nav: Nav,
    onboarding: AnyView,
    accounts: Option<AnyView>,
    transactions: Option<AnyView>,
}

impl AppShell {
    /// Build the shell over the app services (first run → onboarding nav).
    pub fn new(
        services: Rc<ServicesApp>,
        first_run: bool,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) -> Self {
        crate::state::init(cx, services.clone()); // M3-55/M3-59: load persisted spine
        let accounts = cx.new(|_cx| AccountsScreen::new(services.clone())).into();
        let transactions = cx
            .new(|cx| TransactionsScreen::new(services.clone(), cx))
            .into();
        let onboarding = cx.new(|cx| OnboardingScreen::new(window, cx)).into();
        Self {
            services: Some(services),
            nav: if first_run {
                Nav::Onboarding
            } else {
                Nav::Accounts
            },
            onboarding,
            accounts: Some(accounts),
            transactions: Some(transactions),
        }
    }

    /// Build the ONBOARDING-only shell (first run, no profile yet): on finish the app
    /// creates the profile + first account, opens the session, and calls `enter_shell`.
    pub fn onboarding(
        on_finish: FinishHandler,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) -> Self {
        let onboarding = cx
            .new(|cx| OnboardingScreen::new(window, cx).with_finish(on_finish))
            .into();
        Self {
            services: None,
            nav: Nav::Onboarding,
            onboarding,
            accounts: None,
            transactions: None,
        }
    }

    /// Enter the shell with an open session (called by the app after onboarding).
    pub fn enter_shell(&mut self, services: Rc<ServicesApp>, cx: &mut Context<'_, Self>) {
        crate::state::init(cx, services.clone());
        self.accounts = Some(cx.new(|_cx| AccountsScreen::new(services.clone())).into());
        self.transactions = Some(
            cx.new(|cx| TransactionsScreen::new(services.clone(), cx))
                .into(),
        );
        self.services = Some(services);
        self.nav = Nav::Accounts;
    }
}

impl Render for AppShell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let theme = cx.theme();
        let sidebar_w = bookkeepy_primary_data::theme::layout().sidebar_expanded_px;
        let onboarding_mode = self.services.is_none();
        let active = self.nav;

        let mut sidebar = Sidebar::new("app-sidebar").side(Side::Left);
        if !onboarding_mode {
            let mut group = SidebarGroup::new(i18n::tr(cx, "nav.group.money"));
            for nav in Nav::ALL {
                let label = i18n::tr(cx, nav.title_key());
                let item = SidebarMenuItem::new(label)
                    .h(px(24.))
                    .active(nav == active)
                    .on_click(cx.listener(move |this: &mut Self, _ev, _w, cx| {
                        this.nav = nav;
                        cx.notify();
                    }));
                group = group.child(item);
            }
            sidebar = sidebar.child(group);
        }

        let content: AnyView = match self.nav {
            Nav::Onboarding => self.onboarding.clone(),
            Nav::Accounts => self
                .accounts
                .clone()
                .unwrap_or_else(|| self.onboarding.clone()),
            Nav::Transactions => self
                .transactions
                .clone()
                .unwrap_or_else(|| self.onboarding.clone()),
        };
        let _ = window;

        // The timeline spine bar (M3-55/M3-56): segmented view, prev/next, range label,
        // compare toggle, and the active-filters chip with its clear affordance (M3-59).
        let mut shell = v_flex()
            .size_full()
            .child(TitleBar::new().child(SharedString::from(i18n::tr(cx, self.nav.title_key()))));
        if !onboarding_mode {
            use crate::state::{self, FiltersState, TimelineState};
            use crate::widgets::organisms::timeline::scope::range_label;
            use crate::widgets::organisms::timeline::{CompareMode, TimelineView};
            use gpui_kit::component::Sizable as _;
            use gpui_kit::component::button::{Button, ButtonVariants as _};

            let scope = cx.global::<TimelineState>().scope.clone();
            let filters = cx.global::<FiltersState>().filters.clone();
            let mut bar = h_flex()
                .gap_2()
                .items_center()
                .px_4()
                .h(px(36.))
                .border_b_1()
                .border_color(theme.border);
            bar = bar
                .child(
                    Button::new("scope-prev")
                        .label("‹")
                        .ghost()
                        .small()
                        .on_click(move |_e, _w, cx| state::shift(cx, -1)),
                )
                .child(
                    Button::new("scope-next")
                        .label("›")
                        .ghost()
                        .small()
                        .on_click(move |_e, _w, cx| state::shift(cx, 1)),
                );
            for view in TimelineView::ALL {
                let active = view == scope.view;
                let key = match view {
                    TimelineView::Day => "scope.view.day",
                    TimelineView::Week => "scope.view.week",
                    TimelineView::Month => "scope.view.month",
                    TimelineView::Trimester => "scope.view.trimester",
                    TimelineView::Year => "scope.view.year",
                };
                let b = Button::new(format!("scope-view-{}", view.id()))
                    .label(i18n::tr(cx, key))
                    .small()
                    .on_click(move |_e, _w, cx| state::set_view(cx, view));
                bar = bar.child(if active { b } else { b.ghost() });
            }
            bar = bar.child(
                div()
                    .text_size(px(12.))
                    .text_color(theme.muted_foreground)
                    .child(SharedString::from(range_label(&scope))),
            );
            bar = bar.child(
                Button::new("scope-compare")
                    .label(i18n::tr(cx, "scope.compare"))
                    .ghost()
                    .small()
                    .on_click(move |_e, _w, cx| {
                        state::toggle_compare(cx, CompareMode::PeriodVsPeriod)
                    }),
            );
            if !filters.is_empty() {
                bar = bar.child(
                    Button::new("filters-clear")
                        .label(format!(
                            "{} · {}",
                            i18n::tr(cx, "filters.active"),
                            i18n::tr(cx, "filters.clear")
                        ))
                        .ghost()
                        .small()
                        .on_click(move |_e, _w, cx| state::clear_filters(cx)),
                );
            }
            shell = shell.child(bar);
        }
        shell
            .child(
                h_flex().flex_1().min_h_0().child(
                    div()
                        .w(px(sidebar_w as f32))
                        .border_r_1()
                        .border_color(theme.border)
                        .child(sidebar),
                ),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .p_4()
                    .bg(theme.background)
                    .child(content),
            )
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nav_registry_is_stable_and_titles_resolve() {
        assert_eq!(Nav::ALL.len(), 2);
        for n in Nav::ALL {
            assert!(!n.title_key().is_empty());
        }
        assert_eq!(Nav::Accounts.title_key(), "screen.accounts.title");
    }
}
