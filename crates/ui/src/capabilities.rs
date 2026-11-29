// SPDX-License-Identifier: GPL-3.0-or-later
//! Capability-trait registry (RULE-UI-007, ADR-0017): the SSOT list of capability traits.
//! Variants are built ONLY by enabling/disabling traits from this registry on the source
//! component; a widget `meta.toml` may not declare a trait that is not registered here
//! (`cargo xtask govern ui` enforces it).

/// One registered capability trait: the id referenced by widget `meta.toml` `traits` lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Capability {
    /// Kebab-case trait id, as used in `meta.toml`.
    pub id: &'static str,
    /// What enabling the trait changes on the source component.
    pub doc: &'static str,
}

/// The complete capability-trait registry (SSOT). New traits are ADDED here first, then
/// enabled per widget in its `meta.toml` (and toggled in code by the widget's builder).
pub const REGISTERED: &[Capability] = &[
    Capability {
        id: "algebra",
        doc: "Input evaluates arithmetic expressions (+ − × ÷); amount fields only.",
    },
    Capability {
        id: "signed",
        doc: "Amount displays an explicit +/- sign, framing debits and credits as pairs.",
    },
    Capability {
        id: "selectable",
        doc: "Table gains a checkbox column + bulk action bar (F20).",
    },
    Capability {
        id: "timeline",
        doc: "Component renders per the global time scope (RULE-TL-001) and gains a compare variant (F19).",
    },
    Capability {
        id: "compare",
        doc: "Comparison variant bound to the global time scope (enabled with `timeline`).",
    },
    Capability {
        id: "menu",
        doc: "Component hosts the shared context-menu surface (right-click / long-press / menu key, F21).",
    },
];

/// Is `id` a registered capability trait?
pub fn is_registered(id: &str) -> bool {
    REGISTERED.iter().any(|c| c.id == id)
}

/// One registered VARIANT of a capability trait (RULE-UI-012 addendum, ADR-0029): traits
/// can have variants too, and they respect the same SSOT — a variant belongs to exactly
/// one registered trait, is declared here, gets a typed const in `traits::ids`, and is
/// selected only through the traits manager (`TraitSet::set_variant`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TraitVariant {
    /// The registered trait this variant belongs to (`REGISTERED` id).
    pub trait_id: &'static str,
    /// Variant id, unique per trait, kebab-case.
    pub id: &'static str,
    /// What selecting this variant changes.
    pub doc: &'static str,
}

/// The complete trait-variant registry (SSOT, second half). The default variant of a
/// trait is its FIRST entry here.
pub const REGISTERED_VARIANTS: &[TraitVariant] = &[
    TraitVariant {
        trait_id: "signed",
        id: "plus-minus",
        doc: "Explicit +/- prefixes (the current signed look).",
    },
    TraitVariant {
        trait_id: "algebra",
        id: "basic",
        doc: "+ − × ÷ evaluation in the input.",
    },
    TraitVariant {
        trait_id: "selectable",
        id: "checkbox",
        doc: "Checkbox column + bulk action bar.",
    },
    TraitVariant {
        trait_id: "timeline",
        id: "day",
        doc: "Timeline scope: day (F19).",
    },
    TraitVariant {
        trait_id: "timeline",
        id: "week",
        doc: "Timeline scope: week (F19).",
    },
    TraitVariant {
        trait_id: "timeline",
        id: "month",
        doc: "Timeline scope: month (F19).",
    },
    TraitVariant {
        trait_id: "timeline",
        id: "trimester",
        doc: "Timeline scope: trimester (F19).",
    },
    TraitVariant {
        trait_id: "timeline",
        id: "year",
        doc: "Timeline scope: year (F19).",
    },
    TraitVariant {
        trait_id: "compare",
        id: "day-vs-period",
        doc: "Compare a day against a period (F19 compare mode).",
    },
    TraitVariant {
        trait_id: "compare",
        id: "period-vs-period",
        doc: "Compare a period against another period (F19 compare mode).",
    },
    TraitVariant {
        trait_id: "menu",
        id: "context",
        doc: "Right-click / long-press / menu key context menu (F21).",
    },
];

/// Variants of `trait_id`, in registry order (the first is the default).
pub fn variants_of(trait_id: &str) -> impl Iterator<Item = &'static TraitVariant> {
    REGISTERED_VARIANTS
        .iter()
        .filter(move |v| v.trait_id == trait_id)
}
