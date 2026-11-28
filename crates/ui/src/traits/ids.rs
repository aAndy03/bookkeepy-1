// SPDX-License-Identifier: GPL-3.0-or-later
//! Typed capability-trait ids (RULE-UI-012, ADR-0029). Every const here is
//! **compile-time asserted** against `capabilities::REGISTERED` — delete a trait from
//! the registry and this file fails to compile; add one to the registry and
//! `cargo xtask govern ui` fails until a const (and consumer/reservation) exists here.
//! The two directions can never drift silently.

use super::{TraitId, TraitSet};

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
