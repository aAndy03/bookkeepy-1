// SPDX-License-Identifier: GPL-3.0-or-later
//! The quick-add transaction form (M3-42): amount (algebra input via the `text-input`
//! widget's `algebra` trait), kind, from/to accounts, category, payee, tags, note, value
//! date. The form is a PURE state machine (validated in tests); submission compiles to
//! a `NewTransaction` and goes through the audited command (app-services). Validation
//! failures surface as BK-coded, localized errors — never panics.

use std::rc::Rc;

use bookkeepy_app_services::App as ServicesApp;
use bookkeepy_app_services::{NewTransaction, TxKind, TxStatus};
use bookkeepy_core::{CurrencyCode, EntityId, Money};
use gpui_kit::base::v_flex;
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::{
    Context, IntoElement, ParentElement as _, Render, SharedString, Styled as _, Window, div, px,
};

use crate::i18n;
use crate::widgets::atoms::text_input::algebra;

/// A validation error of the form (localized at render from the BK code).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FormError {
    /// Amount empty or not parseable.
    AmountInvalid,
    /// Amount evaluates to zero.
    AmountZero,
    /// Expense/transfer without a source account.
    MissingFrom,
    /// Income/transfer without a destination account.
    MissingTo,
    /// Expense/income without a category.
    MissingCategory,
}

impl FormError {
    /// The BK-coded locale key.
    pub fn key(&self) -> &'static str {
        match self {
            FormError::AmountInvalid => "err.form.amount_invalid",
            FormError::AmountZero => "err.form.amount_zero",
            FormError::MissingFrom => "err.form.missing_from",
            FormError::MissingTo => "err.form.missing_to",
            FormError::MissingCategory => "err.form.missing_category",
        }
    }
}

/// Pure quick-add form state (unit-tested without a window).
#[derive(Debug, Clone)]
pub struct QuickAddForm {
    /// Raw amount text (may be an algebra expression).
    pub amount_text: String,
    /// Kind.
    pub kind: TxKind,
    /// Source account.
    pub from: Option<EntityId>,
    /// Destination account.
    pub to: Option<EntityId>,
    /// Category (picked id, or free text to quick-create — M3-51).
    pub category_id: Option<EntityId>,
    /// Category name typed (resolved/created on submit).
    pub category_name: String,
    /// Payee (picked id, or free text to quick-create — M3-51).
    pub payee_id: Option<EntityId>,
    /// Payee name typed (resolved/created on submit).
    pub payee_name: String,
    /// Note.
    pub note: String,
    /// Value date (civil, profile tz applied at submit).
    pub value_date: Option<jiff::civil::Date>,
    /// Currency of the amount (from the from-account).
    pub currency: Option<CurrencyCode>,
}

impl Default for QuickAddForm {
    fn default() -> Self {
        Self::new()
    }
}

impl QuickAddForm {
    /// A fresh form defaults to an expense.
    pub fn new() -> Self {
        Self {
            amount_text: String::new(),
            kind: TxKind::Expense,
            from: None,
            to: None,
            category_id: None,
            category_name: String::new(),
            payee_id: None,
            payee_name: String::new(),
            note: String::new(),
            value_date: None,
            currency: None,
        }
    }

    /// Evaluate the amount text (algebra) to minor units (×100, rounded).
    pub fn amount_minor(&self) -> Option<i64> {
        algebra::eval(&self.amount_text).map(|v| (v * 100.0).round() as i64)
    }

    /// Validate; returns the first error if any.
    pub fn validate(&self) -> Result<(), FormError> {
        let Some(minor) = self.amount_minor() else {
            return Err(FormError::AmountInvalid);
        };
        if minor == 0 {
            return Err(FormError::AmountZero);
        }
        match self.kind {
            TxKind::Expense => {
                if self.from.is_none() {
                    return Err(FormError::MissingFrom);
                }
                if self.category_id.is_none() {
                    return Err(FormError::MissingCategory);
                }
            }
            TxKind::Income => {
                if self.to.is_none() {
                    return Err(FormError::MissingTo);
                }
                if self.category_id.is_none() {
                    return Err(FormError::MissingCategory);
                }
            }
            TxKind::Transfer => {
                if self.from.is_none() {
                    return Err(FormError::MissingFrom);
                }
                if self.to.is_none() {
                    return Err(FormError::MissingTo);
                }
            }
        }
        Ok(())
    }

    /// Compile to a `NewTransaction` (the audited command consumes this). Amount sign
    /// comes from the kind — the form stores a positive magnitude.
    pub fn to_new_transaction(&self) -> Result<NewTransaction, FormError> {
        self.validate()?;
        let minor = self.amount_minor().unwrap_or(0);
        let currency = self.currency.clone().ok_or(FormError::AmountInvalid)?;
        Ok(NewTransaction {
            kind: self.kind,
            amount: Money::new(minor.abs(), currency),
            from: self.from,
            to: self.to,
            category_id: self.category_id,
            payee_id: self.payee_id,
            tag_ids: vec![],
            note: if self.note.is_empty() {
                None
            } else {
                Some(self.note.clone())
            },
            value_ts: self
                .value_date
                .map(|d| {
                    d.in_tz("UTC")
                        .map(|z| z.timestamp())
                        .unwrap_or_else(|_| jiff::Timestamp::now())
                })
                .unwrap_or_else(jiff::Timestamp::now),
            status: TxStatus::Cleared,
            schedule_id: None,
            occurrence_date: self.value_date,
        })
    }
}

/// The quick-add sheet view (thin projection over the form).
pub struct QuickAddScreen {
    services: Rc<ServicesApp>,
    /// The pure form state.
    pub form: QuickAddForm,
    /// Last validation error (rendered localized).
    pub error: Option<FormError>,
}

impl QuickAddScreen {
    /// New quick-add over the app services.
    pub fn new(services: Rc<ServicesApp>) -> Self {
        Self {
            services,
            form: QuickAddForm::new(),
            error: None,
        }
    }

    /// Submit through the audited command (M3-42 guard: compile + post). Free-text
    /// category/payee names are resolved-or-created idempotently (M3-51).
    pub fn submit(&mut self) -> Result<(), String> {
        // Resolve quick-create names first (audited creates).
        if self.form.category_id.is_none() && !self.form.category_name.trim().is_empty() {
            match bookkeepy_app_services::api::commands::ensure_category(
                self.services.db(),
                self.services.bus(),
                self.form.category_name.trim(),
                bookkeepy_app_services::AccountType::Expense,
                "quick add: category",
            ) {
                Ok(id) => self.form.category_id = Some(id),
                Err(e) => return Err(e.to_string()),
            }
        }
        if self.form.payee_id.is_none() && !self.form.payee_name.trim().is_empty() {
            match bookkeepy_app_services::api::commands::ensure_party(
                self.services.db(),
                self.services.bus(),
                self.form.payee_name.trim(),
                "quick add: payee",
            ) {
                Ok(id) => self.form.payee_id = Some(id),
                Err(e) => return Err(e.to_string()),
            }
        }
        match self.form.to_new_transaction() {
            Err(e) => {
                self.error = Some(e);
                Err("invalid".into())
            }
            Ok(new) => {
                self.error = None;
                bookkeepy_app_services::api::commands::post_transaction(
                    self.services.db(),
                    self.services.bus(),
                    new,
                    "quick add",
                )
                .map(|_| ())
                .map_err(|e| e.to_string())
            }
        }
    }
}

impl Render for QuickAddScreen {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let theme = cx.theme();
        let mut col = v_flex().gap_3().w_full().p_4().child(
            div()
                .text_size(px(16.))
                .text_color(theme.foreground)
                .child(i18n::tr(cx, "screen.quick_add.title")),
        );
        col = col.child(
            div()
                .text_size(px(13.))
                .text_color(theme.muted_foreground)
                .child(SharedString::from(self.form.amount_text.clone())),
        );
        if let Some(e) = &self.error {
            col = col.child(
                div()
                    .text_size(px(12.))
                    .text_color(theme.danger)
                    .child(i18n::tr(cx, e.key())),
            );
        }
        col.into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cur() -> CurrencyCode {
        CurrencyCode::new("RON").expect("RON")
    }

    #[test]
    fn algebra_amount_parses_and_validates() {
        let mut f = QuickAddForm::new();
        f.amount_text = "142,50 + 7,50".into();
        f.currency = Some(cur());
        assert_eq!(f.validate(), Err(FormError::MissingFrom));
        f.from = Some(EntityId::new());
        assert_eq!(f.validate(), Err(FormError::MissingCategory));
        f.category_id = Some(EntityId::new());
        assert!(f.validate().is_ok());
        let n = f.to_new_transaction().expect("compiles");
        assert_eq!(n.amount, Money::new(15000, cur()));
        assert_eq!(n.kind, TxKind::Expense);
    }

    #[test]
    fn invalid_and_zero_amounts_are_errors_not_panics() {
        let mut f = QuickAddForm::new();
        f.amount_text = "abc".into();
        f.currency = Some(cur());
        assert_eq!(f.validate(), Err(FormError::AmountInvalid));
        f.amount_text = "5 - 5".into();
        assert_eq!(f.validate(), Err(FormError::AmountZero));
        f.amount_text = "10 / 0".into(); // div by zero → None → invalid
        assert_eq!(f.validate(), Err(FormError::AmountInvalid));
    }

    #[test]
    fn transfer_requires_both_accounts() {
        let mut f = QuickAddForm::new();
        f.kind = TxKind::Transfer;
        f.amount_text = "100".into();
        f.currency = Some(cur());
        assert_eq!(f.validate(), Err(FormError::MissingFrom));
        f.from = Some(EntityId::new());
        assert_eq!(f.validate(), Err(FormError::MissingTo));
        f.to = Some(EntityId::new());
        assert!(f.validate().is_ok());
    }
}
