// SPDX-License-Identifier: GPL-3.0-or-later
//! The SSOT `DateAtom` component (M3-18): renders one `jiff::civil::Date` in the active
//! locale's numeric format. Variants extend it only by registered capability-trait
//! toggles through the traits manager (RULE-UI-012) — see `crate::widgets` for the pattern.

use bookkeepy_i18n::Locale;
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::{
    App, IntoElement, ParentElement as _, RenderOnce, SharedString, Styled as _, Window, div, px,
};

use crate::traits::TraitSet;

/// The date atom: one civil date, locale-formatted.
#[derive(IntoElement)]
pub struct DateAtom {
    date: jiff::civil::Date,
    /// Capability-trait state, managed ONLY by the traits manager (RULE-UI-012).
    traits: TraitSet,
}

impl DateAtom {
    /// Render `date` in the active locale's format.
    pub fn new(date: jiff::civil::Date) -> Self {
        Self {
            date,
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

    /// The formatted text for `date` under `locale` (en: `MM/DD/YYYY`, ro: `DD.MM.YYYY`).
    pub fn format_for(date: jiff::civil::Date, locale: Locale) -> SharedString {
        let (m, d, y) = (date.month(), date.day(), date.year());
        match locale {
            Locale::En => SharedString::from(format!("{m:02}/{d:02}/{y:04}")),
            Locale::Ro => SharedString::from(format!("{d:02}.{m:02}.{y:04}")),
        }
    }
}

impl RenderOnce for DateAtom {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        // The `date` text style from data/theme/typography.toml if defined, else the
        // body style — corrupted tokens degrade, never panic (RULE-DATA-001/003).
        let style = bookkeepy_primary_data::theme::style("date")
            .or_else(|| bookkeepy_primary_data::theme::style("body"));
        let locale = crate::widgets::active_locale(cx);
        let text = Self::format_for(self.date, locale);
        let mut el = div().text_color(cx.theme().foreground).child(text);
        if let Some(s) = style {
            el = el
                .text_size(px(s.size_px as f32))
                .line_height(px(s.line_height_px as f32));
        }
        el
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_per_locale() {
        let d = jiff::civil::date(2026, 1, 5);
        assert_eq!(DateAtom::format_for(d, Locale::En).as_ref(), "01/05/2026");
        assert_eq!(DateAtom::format_for(d, Locale::Ro).as_ref(), "05.01.2026");
    }
}
