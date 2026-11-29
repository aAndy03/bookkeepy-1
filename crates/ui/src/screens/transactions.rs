// SPDX-License-Identifier: GPL-3.0-or-later
//! The transactions screen (M3-41): table rows/columns — date, payee, category, note,
//! status pill, amount via the `amount` widget. Bulk selection + context-menu actions
//! (M3-49/50) ride on the table's `selectable`/`menu` traits and the shared commands.
//! Presenter is pure and unit-tested; the view is a thin projection.

use std::rc::Rc;

use bookkeepy_app_services::App as ServicesApp;
use bookkeepy_app_services::TxStatus;
use bookkeepy_app_services::api::queries::{self, TxFilter, TxListRow};
use gpui_kit::base::{h_flex, v_flex};
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::{
    App, Context, IntoElement, ParentElement as _, Render, SharedString, Styled as _, Window, div,
    px,
};

use super::empty::EmptyState;
use crate::i18n;
use crate::widgets::organisms::table::selection::SelectionSet;
use crate::widgets::organisms::table::{Table, TableRow};

/// Page size per `data/load-policies.toml` on_navigate (50).
pub const PAGE_SIZE: i64 = 50;

/// Pure presenter state for the transactions screen.
#[derive(Debug, Clone, Default)]
pub struct TransactionsPresenter {
    /// Loaded page of rows.
    pub rows: Vec<TxListRow>,
    /// The filter the current page was loaded with (timeline scope + central filters,
    /// M3-55/M3-57).
    pub filter: TxFilter,
    /// Current page offset.
    pub offset: i64,
    /// Bulk selection (F20).
    pub selection: SelectionSet,
}

impl TransactionsPresenter {
    /// Reload the current page from app services under the current filter.
    pub fn reload(&mut self, services: &ServicesApp) -> Result<(), String> {
        let filter = self.filter.clone();
        self.rows = queries::transactions_page(services.db(), &filter, PAGE_SIZE, self.offset)
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    /// Next / previous page (pagination per load-policies).
    pub fn page(&mut self, delta: i64) -> i64 {
        self.offset = (self.offset + delta * PAGE_SIZE).max(0);
        self.offset
    }

    /// Toggle row selection (F20).
    pub fn toggle(&mut self, row: usize, checked: bool) {
        if self.selection.contains(row) != checked {
            self.selection.toggle(row);
        }
    }

    /// Set the status of the selected transactions (M3-45; transition-validated).
    pub fn set_status_selected(
        &mut self,
        services: &ServicesApp,
        status: TxStatus,
    ) -> Result<usize, String> {
        let mut n = 0;
        for i in self.selection.iter() {
            if let Some(row) = self.rows.get(i) {
                bookkeepy_app_services::api::commands::set_tx_status(
                    services.db(),
                    services.bus(),
                    row.tx.id,
                    status,
                    "transactions screen: bulk status",
                )
                .map_err(|e| e.to_string())?;
                n += 1;
            }
        }
        self.selection.clear();
        self.reload(services)?;
        Ok(n)
    }

    /// Edit the first selected transaction via reversal+replacement (M3-43, audited).
    pub fn edit_selected(
        &mut self,
        services: &ServicesApp,
        new: bookkeepy_app_services::NewTransaction,
    ) -> Result<bool, String> {
        let Some(i) = self.selection.iter().next() else {
            return Ok(false);
        };
        let Some(row) = self.rows.get(i) else {
            return Ok(false);
        };
        bookkeepy_app_services::api::commands::edit_transaction(
            services.db(),
            services.bus(),
            row.tx.id,
            new,
            "transactions screen: edit",
        )
        .map_err(|e| e.to_string())?;
        self.selection.clear();
        self.reload(services)?;
        Ok(true)
    }

    /// Void the selected transactions via the shared command (audited; M3-44/49).
    pub fn void_selected(&mut self, services: &ServicesApp) -> Result<usize, String> {
        let mut n = 0;
        for i in self.selection.iter() {
            if let Some(row) = self.rows.get(i) {
                bookkeepy_app_services::api::commands::void_transaction(
                    services.db(),
                    services.bus(),
                    row.tx.id,
                    "void from transactions screen",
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

/// The transactions screen view.
pub struct TransactionsScreen {
    services: Rc<ServicesApp>,
    /// The pure presenter.
    pub presenter: TransactionsPresenter,
    _subs: Vec<gpui_kit::Subscription>,
}

impl TransactionsScreen {
    /// The app services handle (for reloads after commands).
    pub fn services(&self) -> &Rc<ServicesApp> {
        &self.services
    }

    /// New screen over the app services; subscribes to the timeline-scope and filters
    /// globals so the page reloads whenever the spine changes (M3-56).
    pub fn new(services: Rc<ServicesApp>, cx: &mut Context<'_, Self>) -> Self {
        let mut presenter = TransactionsPresenter::default();
        // Initial page under the persisted spine (scope lane + central filters).
        {
            let (from, to) = cx.global::<crate::state::TimelineState>().scope.range();
            let filters = cx.global::<crate::state::FiltersState>().filters.clone();
            presenter.filter = filters.to_tx_filter(Some(from), Some(to));
        }
        let _ = presenter.reload(&services);
        let sub_scope = cx.observe_global::<crate::state::TimelineState>(|this, cx| {
            this.reload_from_globals(cx);
            cx.notify();
        });
        let sub_filters = cx.observe_global::<crate::state::FiltersState>(|this, cx| {
            this.reload_from_globals(cx);
            cx.notify();
        });
        Self {
            services,
            presenter,
            _subs: vec![sub_scope, sub_filters],
        }
    }

    /// Rebuild the filter from the global timeline scope (lane range) + central filters
    /// (M3-55/M3-57) and reload the page.
    pub fn reload_from_globals(&mut self, cx: &mut App) {
        let (from, to) = cx.global::<crate::state::TimelineState>().scope.range();
        let filters = cx.global::<crate::state::FiltersState>().filters.clone();
        self.presenter.filter = filters.to_tx_filter(Some(from), Some(to));
        self.presenter.offset = 0;
        let _ = self.presenter.reload(&self.services);
    }
}

impl Render for TransactionsScreen {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let theme = cx.theme();
        if self.presenter.rows.is_empty() {
            return EmptyState::new(
                "⇄",
                i18n::tr(cx, "screen.transactions.empty.title"),
                i18n::tr(cx, "screen.transactions.empty.sub"),
                Some((
                    i18n::tr(cx, "screen.transactions.empty.cta"),
                    "action.tx.create",
                )),
            )
            .into_any_element();
        }
        let mut body = v_flex().gap_3().w_full().child(
            div()
                .text_size(px(18.))
                .text_color(theme.foreground)
                .child(i18n::tr(cx, "screen.transactions.title")),
        );
        // Rows: date · payee · category · status pill · amount (right-aligned, signed).
        let mut rows: Vec<TableRow> = Vec::new();
        for r in &self.presenter.rows {
            let date =
                r.tx.value_ts
                    .to_zoned_datetime(jiff::tz::TimeZone::system());
            let date_s = date.strftime("%d %b %Y").to_string();
            // Amount as a signed string (the `amount` widget renders it rich in M3-E
            // when the table gains an amount column).
            let amount = r
                .amount
                .as_ref()
                .map(|m| format!("{} {}", m.amount_minor(), m.currency().as_str()))
                .unwrap_or_else(|| "—".into());
            let label = SharedString::from(format!(
                "{date_s} · {} · {} · {} · {}",
                r.payee.clone().unwrap_or_else(|| "—".into()),
                r.category.clone().unwrap_or_else(|| "—".into()),
                r.tx.status.as_str(),
                amount,
            ));
            rows.push(TableRow { label });
        }
        let selection = self.presenter.selection.clone();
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
        let n_sel = self.presenter.selection.len();
        let mut bar = h_flex().gap_2().items_center().child(
            div()
                .text_size(px(12.))
                .text_color(theme.muted_foreground)
                .child(SharedString::from(format!(
                    "{n_sel} {} ({})",
                    i18n::tr(cx, "screen.transactions.selected"),
                    i18n::tr(cx, "screen.transactions.bulk")
                ))),
        );
        if n_sel > 0 {
            use gpui_kit::component::Sizable as _;
            use gpui_kit::component::button::{Button, ButtonVariants as _};
            for (id, key, status) in [
                ("bulk-void", "action.tx.void", TxStatus::Voided),
                ("bulk-cleared", "action.tx.cleared", TxStatus::Cleared),
                (
                    "bulk-reconciled",
                    "action.tx.reconciled",
                    TxStatus::Reconciled,
                ),
            ] {
                let this = cx.weak_entity();
                bar = bar.child(
                    Button::new(id)
                        .label(i18n::tr(cx, key))
                        .ghost()
                        .small()
                        .on_click(move |_e, _w, cx| {
                            if let Some(this) = this.upgrade() {
                                this.update(cx, |this, _cx| {
                                    let _ = this
                                        .presenter
                                        .set_status_selected(&this.services.clone(), status);
                                });
                            }
                        }),
                );
            }
        }
        body = body.child(bar);
        body.into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presenter_pagination_and_selection() {
        let mut p = TransactionsPresenter::default();
        assert_eq!(p.page(1), PAGE_SIZE);
        assert_eq!(p.page(1), 2 * PAGE_SIZE);
        assert_eq!(p.page(-1), PAGE_SIZE);
        assert_eq!(p.page(-99), 0, "never negative");
        p.toggle(3, true);
        p.toggle(3, true); // idempotent
        assert!(p.selection.contains(3));
        assert_eq!(p.selection.len(), 1);
    }
}
