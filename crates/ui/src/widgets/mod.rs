// SPDX-License-Identifier: GPL-3.0-or-later
//! Widget layers (Atomic Design, ADR-0017): `atoms` = our wrappers over gpui-kit styled
//! components; `molecules` = composed controls; `organisms` = feature blocks.
//! Every component folder carries a `meta.toml` (id, version, capability traits,
//! variants, edge cases, changelog — RULE-UI-008) and the gallery renders the version
//! history. Variants are `variant_*.rs` files extending the source — never copies.

pub mod atoms;
pub mod molecules;
pub mod organisms;

/// One registered Bookkeepy widget — the SSOT list the gallery's COMPONENTS section
/// iterates (M3-05, RULE-UI-006): a new widget folder is not "landed" until it has a
/// `meta.toml` AND an entry here; `cargo xtask govern ui` fails otherwise.
#[derive(Debug, Clone, Copy)]
pub struct WidgetEntry {
    /// Widget id (= folder name = `[widget].id` in its `meta.toml`).
    pub id: &'static str,
    /// Atomic layer: `atoms` | `molecules` | `organisms`.
    pub layer: &'static str,
    /// The embedded `meta.toml` (version registry, RULE-UI-008).
    pub meta_toml: &'static str,
}

/// The active UI locale for locale-aware widgets (the `date` atom). The app/gallery
/// shell sets this global at startup and on every locale switch (single writer).
pub struct UiLocale(pub bookkeepy_i18n::Locale);

impl gpui_kit::Global for UiLocale {}

/// The active UI locale (reference locale `en` until the shell sets the global).
pub fn active_locale(cx: &gpui_kit::App) -> bookkeepy_i18n::Locale {
    cx.try_global::<UiLocale>()
        .map(|g| g.0)
        .unwrap_or(bookkeepy_i18n::Locale::En)
}

/// The widget registry — every Bookkeepy widget that exists. The gallery renders one
/// live specimen + version history per entry (gallery-first, RULE-UI-006).
pub const REGISTRY: &[WidgetEntry] = &[
    WidgetEntry {
        id: "amount",
        layer: "atoms",
        meta_toml: atoms::amount::META_TOML,
    },
    WidgetEntry {
        id: "date",
        layer: "atoms",
        meta_toml: atoms::date::META_TOML,
    },
    WidgetEntry {
        id: "currency-code",
        layer: "atoms",
        meta_toml: atoms::currency_code::META_TOML,
    },
    WidgetEntry {
        id: "text-input",
        layer: "atoms",
        meta_toml: atoms::text_input::META_TOML,
    },
    WidgetEntry {
        id: "context-menu",
        layer: "atoms",
        meta_toml: atoms::context_menu::META_TOML,
    },
    WidgetEntry {
        id: "table",
        layer: "organisms",
        meta_toml: organisms::table::META_TOML,
    },
    WidgetEntry {
        id: "timeline",
        layer: "organisms",
        meta_toml: organisms::timeline::META_TOML,
    },
    WidgetEntry {
        id: "notify",
        layer: "organisms",
        meta_toml: organisms::notify::META_TOML,
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::capabilities;
    use crate::traits::TraitSet;

    /// M3-10 guard: every REGISTRY entry's `meta.toml` parses, resolves through the
    /// traits manager, and declares only registered traits (RULE-UI-008/012).
    #[test]
    fn registry_metas_parse_and_resolve() {
        assert!(!REGISTRY.is_empty());
        for entry in REGISTRY {
            let set = TraitSet::resolve_meta(entry.id, entry.meta_toml)
                .unwrap_or_else(|e| panic!("{}: {e}", entry.id));
            for t in set.iter() {
                assert!(
                    capabilities::REGISTERED.iter().any(|c| c.id == t),
                    "{}: trait {t} not registered",
                    entry.id
                );
            }
            // The changelog must exist (govern ui checks versions; here: non-empty).
            let meta: toml::Table = entry.meta_toml.parse().expect("meta parses");
            assert!(
                meta.get("changelog")
                    .and_then(|c| c.as_array())
                    .is_some_and(|c| !c.is_empty()),
                "{}: changelog non-empty",
                entry.id
            );
        }
    }
}
