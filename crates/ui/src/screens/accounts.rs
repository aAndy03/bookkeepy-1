// SPDX-License-Identifier: GPL-3.0-or-later
//! The accounts screen (M3-38): table of accounts (name / type / currency / balance).
//! The presenter is pure (rows + selection); the view renders the `table` widget with
//! the `selectable` trait. Rename/archive go through the shared action commands
//! (app-services), so the audit trail is identical to every other surface (F21).

use std::rc::Rc;

use bookkeepy_app_services::App as ServicesApp;
use bookkeepy_app_services::api::queries::{self, AccountBalanceRow};
use gpui_kit::base::{h_flex, v_flex};
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::component::Sizable as _;
use gpui_kit::component::button::ButtonVariants as _;
use gpui_kit::{
    Context, IntoElement, ParentElement as _, Render, SharedString, Styled as _, Window, div, px,
};

use super::account_form::{AccountForm, AccountFormError};
use super::empty::EmptyState;
use crate::i18n;
use crate::widgets::organisms::table::selection::SelectionSet;
use crate::widgets::organisms::table::{Table, TableRow};

/// Pure presenter state for the accounts screen (unit-tested without a window).
#[derive(Debug, Clone, Default)]
pub struct AccountsPresenter {
    /// Loaded rows.
    pub rows: Vec<AccountBalanceRow>,
    /// Bulk selection (F20).
    pub selection: SelectionSet,
    /// Last user-facing notice (surfaced via `notify` by the view layer).
    pub notice: Option<String>,
}

impl AccountsPresenter {
    /// Reload rows from the app services (call on open + after every command).
    pub fn reload(&mut self, services: &ServicesApp) -> Result<(), String> {
        self.rows =
            queries::accounts_with_balances(services.db(), None).map_err(|e| e.to_string())?;
        Ok(())
    }

    /// Toggle row selection (F20).
    pub fn toggle(&mut self, row: usize, checked: bool) {
        if self.selection.contains(row) != checked {
            self.selection.toggle(row);
        }
    }

    /// Archive the selected accounts via the shared command (audited).
    pub fn archive_selected(&mut self, services: &ServicesApp) -> Result<usize, String> {
        let mut n = 0;
        for i in self.selection.iter() {
            if let Some(row) = self.rows.get(i) {
                bookkeepy_app_services::api::commands::archive_account(
                    services.db(),
                    services.bus(),
                    &row.account,
                    "archive from accounts screen",
                )
                .map_err(|e| e.to_string())?;
                n += 1;
            }
        }
        self.selection.clear();
        self.reload(services)?;
        Ok(n)
    }
}

/// The accounts screen view.
pub struct AccountsScreen {
    services: Rc<ServicesApp>,
    /// The pure presenter.
    pub presenter: AccountsPresenter,
    /// The add-account form state (M3-40); `Some` while the inline form is open.
    pub form: Option<AccountForm>,
    /// Last form error (localized at render).
    pub form_error: Option<AccountFormError>,
}

impl AccountsScreen {
    /// The app services handle (for reloads after commands).
    pub fn services(&self) -> &Rc<ServicesApp> {
        &self.services
    }

    /// New screen over the app services.
    pub fn new(services: Rc<ServicesApp>) -> Self {
        let mut presenter = AccountsPresenter::default();
        let _ = presenter.reload(&services);
        Self {
            services,
            presenter,
            form: None,
            form_error: None,
        }
    }

    /// Submit the open account form through the audited command (M3-40).
    pub fn submit_form(&mut self) -> Result<(), String> {
        let Some(form) = &self.form else {
            return Err("no form open".into());
        };
        match form.validate() {
            Err(e) => {
                self.form_error = Some(e);
                Err("invalid".into())
            }
            Ok(cur) => {
                self.form_error = None;
                let r = bookkeepy_app_services::api::commands::create_account(
                    self.services.db(),
                    self.services.bus(),
                    form.name.trim(),
                    form.ty,
                    cur.as_str(),
                    "accounts screen: new account",
                )
                .map(|_| ())
                .map_err(|e| e.to_string());
                if r.is_ok() {
                    self.form = None;
                    let _ = self.presenter.reload(&self.services);
                }
                r
            }
        }
    }
}

impl Render for AccountsScreen {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let theme = cx.theme();
        let title = i18n::tr(cx, "screen.accounts.title");
        if self.presenter.rows.is_empty() {
            return EmptyState::new(
                "◎",
                i18n::tr(cx, "screen.accounts.empty.title"),
                i18n::tr(cx, "screen.accounts.empty.sub"),
                Some((
                    i18n::tr(cx, "screen.accounts.empty.cta"),
                    "action.account.create",
                )),
            )
            .into_any_element();
        }
        let rows: Vec<TableRow> = self
            .presenter
            .rows
            .iter()
            .map(|r| {
                let bal = r
                    .balance
                    .as_ref()
                    .map(|m| format!("{} {}", m.amount_minor(), m.currency().as_str()))
                    .unwrap_or_else(|| "—".into());
                TableRow {
                    label: SharedString::from(format!(
                        "{} · {} · {} · {}",
                        r.account.name,
                        r.account.ty.as_str(),
                        r.account.currency.as_str(),
                        bal
                    )),
                }
            })
            .collect();
        let selection = self.presenter.selection.clone();
        let mut body = v_flex().gap_3().w_full().child(
            h_flex()
                .items_center()
                .child(
                    div()
                        .text_size(px(18.))
                        .text_color(theme.foreground)
                        .child(title),
                )
                .child(
                    gpui_kit::component::button::Button::new("accounts-new")
                        .label(i18n::tr(cx, "screen.accounts.new"))
                        .ghost()
                        .small()
                        .on_click(cx.listener(|this: &mut Self, _e, _w, cx| {
                            this.form = Some(AccountForm::default());
                            cx.notify();
                        })),
                ),
        );
        if self.form.is_some() {
            body = body.child(
                div()
                    .text_size(px(12.))
                    .text_color(theme.muted_foreground)
                    .child(i18n::tr(cx, "screen.accounts.form.name.placeholder")),
            );
            if let Some(e) = &self.form_error {
                body = body.child(
                    div()
                        .text_size(px(12.))
                        .text_color(theme.danger)
                        .child(i18n::tr(cx, e.key())),
                );
            }
        }
        let this = cx.weak_entity();
        let table = Table::new(rows)
            .selectable()
            .with_selection(&selection)
            .on_toggle(move |row: usize, checked: bool, _window, cx| {
                if let Some(this) = this.upgrade() {
                    this.update(cx, |this, cx| {
                        this.presenter.toggle(row, checked);
                        cx.notify();
                    });
                }
            });
        body = body.child(table);
        body = body.child(
            h_flex().gap_2().child(
                div()
                    .text_size(px(12.))
                    .text_color(theme.muted_foreground)
                    .child(SharedString::from(format!(
                        "{} {}",
                        self.presenter.selection.len(),
                        i18n::tr(cx, "screen.accounts.selected")
                    ))),
            ),
        );
        body.into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presenter_selection_and_reload_shape() {
        let mut p = AccountsPresenter::default();
        assert!(p.rows.is_empty());
        p.toggle(0, true);
        p.toggle(2, true);
        p.toggle(0, false);
        assert_eq!(p.selection.iter().collect::<Vec<_>>(), vec![2]);
        p.selection.clear();
        assert!(p.selection.is_empty());
    }
}
