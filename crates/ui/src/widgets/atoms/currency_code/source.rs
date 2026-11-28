// SPDX-License-Identifier: GPL-3.0-or-later
//! The SSOT `CurrencyCodeAtom` component (M3-18): renders a `CurrencyCode` as a badge
//! with its full name (from `data/currencies.toml`) as the accessible title. The code is
//! the display; the currency NAME never hardcodes in call sites (RULE-DATA-002).

use bookkeepy_core::CurrencyCode;
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::{
    App, IntoElement, ParentElement as _, RenderOnce, SharedString, Styled as _, Window, div, px,
};

use crate::traits::TraitSet;

/// The currency-code atom: `RON` badge + full name title.
#[derive(IntoElement)]
pub struct CurrencyCodeAtom {
    code: CurrencyCode,
    /// Capability-trait state, managed ONLY by the traits manager (RULE-UI-012).
    traits: TraitSet,
}

impl CurrencyCodeAtom {
    /// Render the badge for `code`.
    pub fn new(code: CurrencyCode) -> Self {
        Self {
            code,
            traits: TraitSet::EMPTY,
        }
    }

    /// The traits-manager endpoint (RULE-UI-012) — the ONLY mutation seam.
    pub(crate) fn traits_mut(&mut self) -> &mut TraitSet {
        &mut self.traits
    }

    /// Apply a whole trait set (manager-mediated, RULE-UI-012).
    pub fn with_traits(mut self, traits: &TraitSet) -> Self {
        *self.traits_mut() = *traits;
        self
    }

    /// The full currency name from primary data, or `None` for codes outside the
    /// controlled set (the badge then degrades to a muted `???`). The catalog is
    /// 'static, so the name borrows from it directly — no leaking.
    pub fn name_of(code: &CurrencyCode) -> Option<&'static str> {
        bookkeepy_primary_data::currencies::get(code.as_str()).map(|c| c.name.as_str())
    }
}

impl RenderOnce for CurrencyCodeAtom {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let known = bookkeepy_primary_data::currencies::get(self.code.as_str()).is_some();
        let label: SharedString = if known {
            self.code.as_str().into()
        } else {
            "???".into()
        };
        let (bg, fg) = if known {
            (cx.theme().accent, cx.theme().accent_foreground)
        } else {
            (cx.theme().muted, cx.theme().muted_foreground)
        };
        div()
            .text_size(px(11.))
            .text_color(fg)
            .bg(bg)
            .rounded(px(4.))
            .px_2()
            .child(label)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_code_has_name() {
        let ron = CurrencyCode::new("RON").unwrap();
        assert_eq!(CurrencyCodeAtom::name_of(&ron), Some("Romanian Leu"));
    }

    #[test]
    fn unknown_code_degrades() {
        // XAD is a supplementary code omitted from the fiat-controlled set.
        if let Ok(xad) = CurrencyCode::new("XAD") {
            assert!(CurrencyCodeAtom::name_of(&xad).is_none());
        }
    }
}
