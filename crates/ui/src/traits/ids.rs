// SPDX-License-Identifier: GPL-3.0-or-later
//! Typed capability-trait ids (RULE-UI-012, ADR-0029). Every const here is
//! **compile-time asserted** against `capabilities::REGISTERED` — delete a trait from
//! the registry and this file fails to compile; add one to the registry and
//! `cargo xtask govern ui` fails until a const (and consumer/reservation) exists here.
//! The two directions can never drift silently.

use super::{TraitId, TraitSet, VariantId};

/// `algebra` — input evaluates arithmetic expressions (amount fields; F-inputs).
pub const ALGEBRA: TraitId = TraitId::new("algebra");
/// `signed` — amount displays an explicit +/- sign (debit/credit pair framing).
pub const SIGNED: TraitId = TraitId::new("signed");
/// `selectable` — table gains a checkbox column + bulk action bar (F20).
pub const SELECTABLE: TraitId = TraitId::new("selectable");
/// `timeline` — component renders per the global time scope (RULE-TL-001, F19).
pub const TIMELINE: TraitId = TraitId::new("timeline");
/// `compare` — comparison variant bound to the global time scope (F19, with `timeline`).
pub const COMPARE: TraitId = TraitId::new("compare");
/// `menu` — component hosts the shared context-menu surface (F21).
pub const MENU: TraitId = TraitId::new("menu");

// Compile-time binding to the registry (SSOT): each typed id MUST be registered.
const _: () = assert!(
    TraitSet::bit_of(ALGEBRA.as_str()).is_some(),
    "traits::ids::ALGEBRA must exist in capabilities::REGISTERED"
);
const _: () = assert!(
    TraitSet::bit_of(SIGNED.as_str()).is_some(),
    "traits::ids::SIGNED must exist in capabilities::REGISTERED"
);
const _: () = assert!(
    TraitSet::bit_of(SELECTABLE.as_str()).is_some(),
    "traits::ids::SELECTABLE must exist in capabilities::REGISTERED"
);
const _: () = assert!(
    TraitSet::bit_of(TIMELINE.as_str()).is_some(),
    "traits::ids::TIMELINE must exist in capabilities::REGISTERED"
);
const _: () = assert!(
    TraitSet::bit_of(COMPARE.as_str()).is_some(),
    "traits::ids::COMPARE must exist in capabilities::REGISTERED"
);
const _: () = assert!(
    TraitSet::bit_of(MENU.as_str()).is_some(),
    "traits::ids::MENU must exist in capabilities::REGISTERED"
);

/// Registered traits not yet consumed by any widget `meta.toml`, each with the reason it
/// is reserved (checked by `govern ui`: every registered id is either consumed by a
/// widget meta or listed here with a reason — nothing dangles).
pub const RESERVED: &[(&str, &str)] = &[
    (
        "algebra",
        "lands with the amount-input molecule (roadmap M3-xx); input algebra per RULE-INPUT-002",
    ),
    (
        "selectable",
        "lands with the ledger table organism (F20 bulk selection)",
    ),
    (
        "timeline",
        "bound when the first timeline-aware screen lands (F19, RULE-TL-001)",
    ),
    (
        "compare",
        "bound together with `timeline` (compare mode of F19)",
    ),
    ("menu", "lands with the shared context-menu atom (F21)"),
];

// Reserved ids must also be registered.
const _: () = {
    let mut i = 0usize;
    while i < RESERVED.len() {
        assert!(
            TraitSet::bit_of(RESERVED[i].0).is_some(),
            "traits::ids::RESERVED entry must be a registered trait"
        );
        i += 1;
    }
};

// ── Typed variant ids (trait variants share the SSOT: REGISTERED_VARIANTS) ──

/// `signed` / `plus-minus` — explicit +/- prefixes.
pub const SIGNED_PLUS_MINUS: VariantId = VariantId::new("signed", "plus-minus");
/// `algebra` / `basic` — + − × ÷ evaluation.
pub const ALGEBRA_BASIC: VariantId = VariantId::new("algebra", "basic");
/// `selectable` / `checkbox` — checkbox column + bulk bar.
pub const SELECTABLE_CHECKBOX: VariantId = VariantId::new("selectable", "checkbox");
/// `timeline` / `day` scope.
pub const TIMELINE_DAY: VariantId = VariantId::new("timeline", "day");
/// `timeline` / `week` scope.
pub const TIMELINE_WEEK: VariantId = VariantId::new("timeline", "week");
/// `timeline` / `month` scope.
pub const TIMELINE_MONTH: VariantId = VariantId::new("timeline", "month");
/// `timeline` / `trimester` scope.
pub const TIMELINE_TRIMESTER: VariantId = VariantId::new("timeline", "trimester");
/// `timeline` / `year` scope.
pub const TIMELINE_YEAR: VariantId = VariantId::new("timeline", "year");
/// `compare` / `day-vs-period` mode.
pub const COMPARE_DAY_VS_PERIOD: VariantId = VariantId::new("compare", "day-vs-period");
/// `compare` / `period-vs-period` mode.
pub const COMPARE_PERIOD_VS_PERIOD: VariantId = VariantId::new("compare", "period-vs-period");
/// `menu` / `context` — the shared context menu.
pub const MENU_CONTEXT: VariantId = VariantId::new("menu", "context");

const VARIANTS: &[VariantId] = &[
    SIGNED_PLUS_MINUS,
    ALGEBRA_BASIC,
    SELECTABLE_CHECKBOX,
    TIMELINE_DAY,
    TIMELINE_WEEK,
    TIMELINE_MONTH,
    TIMELINE_TRIMESTER,
    TIMELINE_YEAR,
    COMPARE_DAY_VS_PERIOD,
    COMPARE_PERIOD_VS_PERIOD,
    MENU_CONTEXT,
];

// Compile-time binding of every typed variant to the variant registry (SSOT).
const _: () = {
    let mut i = 0usize;
    while i < VARIANTS.len() {
        assert!(
            TraitSet::variant_bit_of(VARIANTS[i].trait_id(), VARIANTS[i].as_str()).is_some(),
            "traits::ids variant const must exist in capabilities::REGISTERED_VARIANTS"
        );
        i += 1;
    }
};
