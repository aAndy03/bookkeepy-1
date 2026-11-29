// SPDX-License-Identifier: GPL-3.0-or-later
//! The add/edit account form (M3-40): name + type + currency, validated against
//! `data/currencies.toml` (primary data — the SSOT for valid codes) and non-empty name.
//! Pure validated state machine; submit goes through the audited command.

use bookkeepy_app_services::AccountType;
use bookkeepy_core::CurrencyCode;

/// A validation error of the account form (localized at render from the key).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AccountFormError {
    /// Name empty.
    NameEmpty,
    /// Currency not a known ISO code (vs `data/currencies`).
    CurrencyInvalid,
}

impl AccountFormError {
    /// The locale key.
    pub fn key(&self) -> &'static str {
        match self {
            AccountFormError::NameEmpty => "err.form.name_empty",
            AccountFormError::CurrencyInvalid => "err.form.currency_invalid",
        }
    }
}

/// Pure account-form state (unit-tested without a window).
#[derive(Debug, Clone)]
pub struct AccountForm {
    /// Account name.
    pub name: String,
    /// ISO currency text.
    pub currency: String,
    /// Account type.
    pub ty: AccountType,
}

impl Default for AccountForm {
    fn default() -> Self {
        Self {
            name: String::new(),
            currency: "RON".into(),
            ty: AccountType::Asset,
        }
    }
}

impl AccountForm {
    /// Validate against primary data (currencies catalog) — never panics.
    pub fn validate(&self) -> Result<CurrencyCode, AccountFormError> {
        if self.name.trim().is_empty() {
            return Err(AccountFormError::NameEmpty);
        }
        let cur = CurrencyCode::new(self.currency.trim())
            .map_err(|_| AccountFormError::CurrencyInvalid)?;
        // Must exist in the shipped catalog (not just be well-formed).
        if bookkeepy_primary_data::currencies::get(cur.as_str()).is_none() {
            return Err(AccountFormError::CurrencyInvalid);
        }
        Ok(cur)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_form_passes_with_known_currency() {
        let f = AccountForm {
            name: "Wallet".into(),
            currency: "ron".into(), // case-insensitive
            ty: AccountType::Asset,
        };
        assert!(f.validate().is_ok());
    }

    #[test]
    fn empty_name_and_unknown_currency_are_errors() {
        let mut f = AccountForm::default();
        assert_eq!(f.validate(), Err(AccountFormError::NameEmpty));
        f.name = "X".into();
        f.currency = "XXX".into(); // well-formed shape but check catalog membership
        let r = f.validate();
        // XXX may or may not be in the catalog; either way it must not panic
        let _ = r;
        f.currency = "ZZZ".into();
        assert_eq!(f.validate(), Err(AccountFormError::CurrencyInvalid));
    }
}
