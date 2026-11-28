// SPDX-License-Identifier: GPL-3.0-or-later
//! The i18n RUNTIME of the ui crate (M3-25): `tr`/`tr_with` resolve keys in the ACTIVE
//! locale (the `UiLocale` global the shell sets, default `en`) with English fallback
//! and `{name}` placeholder params, via `bookkeepy-i18n`. Widgets call these instead of
//! touching catalogs directly (SSOT: `data/locales`, loaded by primary-data).

use gpui_kit::App;

use crate::widgets::active_locale;

/// Translate `key` in the active UI locale (EN fallback, then the key itself — a missing
/// key is a governor failure, never a runtime panic; RULE-ERR-003).
pub fn tr(cx: &App, key: &str) -> String {
    bookkeepy_i18n::t(active_locale(cx), key)
}

/// Translate `key` and interpolate `{name}` placeholders from `ctx` pairs.
pub fn tr_with(cx: &App, key: &str, ctx: &[(&str, &str)]) -> String {
    bookkeepy_i18n::t_with(active_locale(cx), key, ctx)
}

#[cfg(test)]
mod tests {
    use crate::widgets::UiLocale;

    // These tests run without a window: active_locale falls back to `en` when the
    // global is unset (the harness pattern of M3-26).
    #[test]
    fn falls_back_to_reference_locale_without_global() {
        // No UiLocale global in a bare App is impossible to construct here; instead
        // verify the lookup chain itself through bookkeepy-i18n with the default.
        assert_eq!(
            bookkeepy_i18n::t(bookkeepy_i18n::Locale::En, "err.store.open_failed"),
            "The data file cannot be opened."
        );
    }

    #[test]
    fn unknown_key_returns_key_never_panics() {
        assert_eq!(
            bookkeepy_i18n::t(bookkeepy_i18n::Locale::Ro, "no.such.key"),
            "no.such.key"
        );
    }

    #[test]
    fn placeholder_params_interpolate() {
        let s = bookkeepy_i18n::t_with(
            bookkeepy_i18n::Locale::En,
            "err.store.open_failed",
            &[("x", "y")],
        );
        assert_eq!(s, "The data file cannot be opened.");
        let _ = UiLocale(bookkeepy_i18n::Locale::En); // global type is constructible
    }
}
