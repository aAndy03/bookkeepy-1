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
}
