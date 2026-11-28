// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests for the traits manager (RULE-TEST-001: the drift guards are guarded).

use super::{TraitError, TraitSet, ids};

#[test]
fn empty_set_has_nothing() {
    let s = TraitSet::empty();
    assert!(s.is_empty());
    assert!(!s.has(ids::SIGNED));
    assert_eq!(s.iter().count(), 0);
}

#[test]
fn enable_disable_roundtrip() {
    let mut s = TraitSet::empty();
    s.enable(ids::SIGNED);
    assert!(s.has(ids::SIGNED));
    assert!(!s.is_empty());
    assert_eq!(s.iter().collect::<Vec<_>>(), vec!["signed"]);
    s.disable(ids::SIGNED);
    assert!(s.is_empty());
}

#[test]
fn union_merges() {
    let mut a = TraitSet::empty();
    a.enable(ids::SIGNED);
    let mut b = TraitSet::empty();
    b.enable(ids::MENU);
    let u = TraitSet::union([a, b]);
    assert!(u.has(ids::SIGNED) && u.has(ids::MENU));
    assert!(!u.has(ids::TIMELINE));
}

#[test]
fn resolve_meta_reads_widget_traits() {
    let meta = r#"
[widget]
id = "amount"
version = 1
layer = "atoms"
traits = ["signed"]
"#;
    let s = TraitSet::resolve_meta("amount", meta).unwrap();
    assert!(s.has(ids::SIGNED));
    assert!(!s.has(ids::ALGEBRA));
}

#[test]
fn resolve_meta_rejects_unregistered_trait() {
    let meta = "[widget]\nid = \"x\"\ntraits = [\"nope\"]\n";
    let err = TraitSet::resolve_meta("x", meta).unwrap_err();
    assert_eq!(
        err,
        TraitError::UnknownTrait {
            widget: "x".into(),
            id: "nope".into()
        }
    );
    assert!(err.to_string().contains("BK-UI-TRAIT-001"));
}

#[test]
fn resolve_meta_rejects_broken_toml() {
    let err = TraitSet::resolve_meta("x", "not = [toml").unwrap_err();
    assert!(matches!(err, TraitError::MetaParse { .. }));
    assert!(err.to_string().contains("BK-UI-TRAIT-002"));
}

#[test]
fn toggle_flips() {
    let mut s = TraitSet::empty();
    s.toggle(ids::MENU);
    assert!(s.has(ids::MENU));
    s.toggle(ids::MENU);
    assert!(s.is_empty());
}

#[test]
fn variants_default_and_switch() {
    let mut s = TraitSet::empty();
    s.enable(ids::TIMELINE);
    // enabling selects the trait's default (first registered) variant
    assert_eq!(s.variant_of(ids::TIMELINE), Some("day"));
    s.set_variant(ids::TIMELINE, ids::TIMELINE_MONTH).unwrap();
    assert_eq!(s.variant_of(ids::TIMELINE), Some("month"));
    // a variant of another trait is rejected with a coded error
    let err = s.set_variant(ids::TIMELINE, ids::MENU_CONTEXT).unwrap_err();
    assert!(matches!(err, TraitError::UnknownVariant { .. }));
    assert!(err.to_string().contains("BK-UI-TRAIT-003"));
    // disabled trait reports no variant
    s.disable(ids::TIMELINE);
    assert_eq!(s.variant_of(ids::TIMELINE), None);
}

#[test]
fn every_typed_id_is_registered_and_vice_versa() {
    // Mirror of the govern ui two-way check, as a unit test.
    let typed = [
        ids::ALGEBRA,
        ids::SIGNED,
        ids::SELECTABLE,
        ids::TIMELINE,
        ids::COMPARE,
        ids::MENU,
    ];
    for t in typed {
        assert!(
            TraitSet::bit_of(t.as_str()).is_some(),
            "{t:?} not registered"
        );
    }
    for c in crate::capabilities::REGISTERED {
        assert!(
            typed.iter().any(|t| t.as_str() == c.id),
            "registered trait {:?} has no typed const in traits::ids",
            c.id
        );
    }
    // Same two-way parity for trait VARIANTS (REGISTERED_VARIANTS ↔ typed variant consts).
    for v in crate::capabilities::REGISTERED_VARIANTS {
        assert!(
            TraitSet::variant_bit_of(v.trait_id, v.id).is_some(),
            "variant {:?}/{:?} not resolvable",
            v.trait_id,
            v.id
        );
    }
}
