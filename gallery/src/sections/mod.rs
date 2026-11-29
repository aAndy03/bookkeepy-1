// SPDX-License-Identifier: GPL-3.0-or-later
//! Gallery section registry (RULE-UI-006, ADR-0017). `cargo xtask govern ui` reads THIS
//! file for the `section!(...)` ids and cross-checks them against
//! `docs/registry/gpui-kit-components.toml`, so the registry lives here even while the
//! section implementations are being rebuilt.
//!
//! STATUS (M3-03): the sheet-based rebuild has landed — the sections below are the live
//! M3 gallery; the inventory's remaining `exception` entries are components that are
//! system-level or feature-gated, each with a justified note in
//! `docs/registry/gpui-kit-components.toml` (M3-04). To add a section: one
//! `section!(module, "id", Layer)` line below + the `gallery.section.<id>` keys in
//! data/locales/{en,ro}.toml + (for gpui-kit components) flip the registry entry to
//! `covered`; for a new Bookkeepy widget: a folder under crates/ui/src/widgets + a
//! `widgets::REGISTRY` entry (M3-05) + `gallery.section.widget.<id>` keys.

use gpui_kit::{Context, Window};

use crate::app::Gallery;

mod atoms_badge_avatar;
mod atoms_button;
mod atoms_choice;
mod atoms_feedback;
mod atoms_input;
mod atoms_media;
pub(crate) mod kit;
mod molecules_calendar;
mod molecules_groups;
mod molecules_nav;
mod molecules_pickers;
mod molecules_popups;
mod molecules_structure;
mod organisms_overlay;
mod organisms_shell;
mod organisms_table;
mod organisms_workspaces;
mod ours;
mod ours_board;
mod viz;

/// Top-level sidebar group — mirrors the design language's sheet families
/// (references/designlanguage): ATOMS · 01–04, MOLECULES · 01–03, ORGANISMS · 01–02,
/// CHARTS, TEMPLATES, SYSTEM, TOKENS, and bookkeepy's custom COMPONENTS.
// Variants/macro are unused only while SECTIONS is empty during the rebuild.
#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layer {
    /// ATOMS · 01–04 sheets.
    Atoms,
    /// MOLECULES · 01–03 sheets.
    Molecules,
    /// ORGANISMS · 01–02 sheets.
    Organisms,
    /// CHARTS sheet (RULE-UI-009).
    Viz,
    /// TEMPLATES · shell, board, places.
    Templates,
    /// SYSTEM · root, theme, motion, history, selection, focus trap, popup.
    System,
    /// TOKENS sheet — the data/theme tokens rendered live.
    Tokens,
    /// COMPONENTS · bookkeepy custom + widget version history (RULE-UI-008).
    Ours,
}

impl Layer {
    /// Sidebar group title i18n key (`data/locales`).
    pub fn title_key(self) -> &'static str {
        match self {
            Layer::Atoms => "gallery.layer.atoms",
            Layer::Molecules => "gallery.layer.molecules",
            Layer::Organisms => "gallery.layer.organisms",
            Layer::Viz => "gallery.layer.viz",
            Layer::Templates => "gallery.layer.templates",
            Layer::System => "gallery.layer.system",
            Layer::Tokens => "gallery.layer.tokens",
            Layer::Ours => "gallery.layer.ours",
        }
    }
}

/// One gallery section spec: what renders in the content area when selected.
pub struct SectionSpec {
    /// Stable section id (the i18n key base for its title).
    pub id: &'static str,
    /// Sidebar group.
    pub layer: Layer,
    /// Section title i18n key (`data/locales`).
    pub title_key: &'static str,
    /// Creates the section view (lazy — created on first selection, state retained).
    pub new: fn(&mut Window, &mut Context<'_, Gallery>) -> gpui_kit::AnyView,
}

// Unused only while SECTIONS is empty during the rebuild.
#[allow(unused_macros)]
macro_rules! section {
    ($module:ident, $id:literal, $layer:ident) => {
        SectionSpec {
            id: $id,
            layer: Layer::$layer,
            title_key: concat!("gallery.section.", $id),
            new: $module::view,
        }
    };
}

/// The gallery's section list — rebuilt sheet-by-sheet from the design language.
/// Add sections here; `govern ui` validates the ids against the component inventory.
pub const SECTIONS: &[SectionSpec] = &[
    section!(atoms_button, "atoms-button", Atoms),
    section!(atoms_badge_avatar, "atoms-badge-avatar", Atoms),
    section!(atoms_choice, "atoms-choice", Atoms),
    section!(atoms_input, "atoms-input", Atoms),
    section!(atoms_feedback, "atoms-feedback", Atoms),
    section!(atoms_media, "atoms-media", Atoms),
    section!(molecules_popups, "molecules-popups", Molecules),
    section!(molecules_pickers, "molecules-pickers", Molecules),
    section!(molecules_structure, "molecules-structure", Molecules),
    section!(molecules_groups, "molecules-groups", Molecules),
    section!(molecules_nav, "molecules-nav", Molecules),
    section!(molecules_calendar, "molecules-calendar", Molecules),
    section!(organisms_shell, "organisms-shell", Organisms),
    section!(organisms_overlay, "organisms-overlay", Organisms),
    section!(organisms_table, "organisms-table", Organisms),
    section!(organisms_workspaces, "organisms-workspaces", Organisms),
    section!(viz, "viz", Viz),
    section!(ours, "ours", Ours),
    section!(ours_board, "ours-board", Ours),
];

/// Group a (possibly filtered) spec list into sidebar layer groups, preserving order.
pub fn group_by_layer(specs: &[&'static SectionSpec]) -> Vec<(Layer, Vec<&'static SectionSpec>)> {
    let mut out: Vec<(Layer, Vec<&'static SectionSpec>)> = Vec::new();
    for spec in specs {
        match out.last_mut() {
            Some((layer, specs)) if *layer == spec.layer => specs.push(spec),
            _ => out.push((spec.layer, vec![spec])),
        }
    }
    out
}

/// M3-06 — gallery search/filter across sections: match the query (case-insensitive)
/// against the section id AND its title in BOTH locales, so filtering is
/// locale-independent. Empty query returns everything.
pub fn filter_sections(query: &str) -> Vec<&'static SectionSpec> {
    let q = query.trim().to_lowercase();
    SECTIONS
        .iter()
        .filter(|spec| {
            q.is_empty()
                || spec.id.to_lowercase().contains(&q)
                || bookkeepy_i18n::t(bookkeepy_i18n::Locale::En, spec.title_key)
                    .to_lowercase()
                    .contains(&q)
                || bookkeepy_i18n::t(bookkeepy_i18n::Locale::Ro, spec.title_key)
                    .to_lowercase()
                    .contains(&q)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_query_returns_all_sections() {
        assert_eq!(filter_sections("").len(), SECTIONS.len());
        assert_eq!(filter_sections("   ").len(), SECTIONS.len());
    }

    #[test]
    fn matches_by_id_case_insensitively() {
        let hits = filter_sections("ORGANISMS-TABLE");
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].id, "organisms-table");
    }

    #[test]
    fn matches_localized_titles_in_both_locales() {
        for locale in [bookkeepy_i18n::Locale::En, bookkeepy_i18n::Locale::Ro] {
            let title = bookkeepy_i18n::t(locale, "gallery.section.organisms-table");
            assert!(
                filter_sections(&title)
                    .iter()
                    .any(|s| s.id == "organisms-table"),
                "title in {locale:?} must match"
            );
        }
    }

    #[test]
    fn no_match_returns_empty() {
        assert!(filter_sections("zzz-no-such-section").is_empty());
    }

    #[test]
    fn grouping_accounts_for_all_specs() {
        let all: Vec<&'static SectionSpec> = SECTIONS.iter().collect();
        let groups = group_by_layer(&all);
        let total: usize = groups.iter().map(|(_, v)| v.len()).sum();
        assert_eq!(total, SECTIONS.len());
        // Filtering then grouping must account for exactly the filtered specs.
        let hits = filter_sections("atoms");
        let grouped = group_by_layer(&hits);
        let grouped_total: usize = grouped.iter().map(|(_, v)| v.len()).sum();
        assert_eq!(grouped_total, hits.len());
    }
}
