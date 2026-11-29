// SPDX-License-Identifier: GPL-3.0-or-later
//! The `signed` variant of [`Amount`] (ADR-0017): a variant is NEVER a copy — it is the
//! source component with one registered capability trait toggled (see
//! `capabilities::REGISTERED`, id `signed`; `meta.toml` declares the link, `govern ui`
//! enforces it). Signed framing gives debits and credits the same visual weight:
//! positives gain an explicit `+` sign instead of reading as "unsigned leftovers".

use gpui_kit::SharedString;

use super::source::{Amount, decimal_value, with_currency};
use crate::traits::{TraitSet, ids};

impl Amount {
    /// Toggle the `signed` capability trait on: explicit `+`/`-` framing, so balanced
    /// pairs (`+59.00` / `-59.00`) scan as an algebraic pair (RULE-UI-007). The toggle
    /// goes through the traits manager endpoint (RULE-UI-012) — never a direct field
    /// write, so the registry, the meta and the code cannot drift apart.
    pub fn signed(mut self) -> Self {
        self.traits_mut().enable(ids::SIGNED);
        self
    }
}

/// The display text for `money` under the widget's trait set: plain decimals when
/// `signed` is off; explicit `+`/`-` prefixes (minus from `to_decimal_string`) when on.
/// The zero edge case never gains a sign (see `edge_case_zero.rs`).
pub(crate) fn display_text(money: &bookkeepy_core::Money, traits: &TraitSet) -> SharedString {
    let text = with_currency(decimal_value(money), money);
    if traits.has(ids::SIGNED) && !money.is_zero() && !money.is_negative() {
        SharedString::from(format!("+{text}"))
    } else {
        text
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bookkeepy_core::{CurrencyCode, Money};

    #[test]
    fn signed_prefixes_positive_and_keeps_negative() {
        let pos = Money::new(500, CurrencyCode::new("EUR").unwrap());
        let neg = Money::new(-500, CurrencyCode::new("EUR").unwrap());
        let mut on = TraitSet::EMPTY;
        on.enable(ids::SIGNED);
        assert_eq!(display_text(&pos, &on).as_ref(), "+5.00 EUR");
        assert_eq!(display_text(&neg, &on).as_ref(), "-5.00 EUR");
    }

    #[test]
    fn unsigned_never_prefixes() {
        let pos = Money::new(500, CurrencyCode::new("EUR").unwrap());
        assert_eq!(display_text(&pos, &TraitSet::EMPTY).as_ref(), "5.00 EUR");
    }
}
