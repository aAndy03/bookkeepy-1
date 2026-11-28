// SPDX-License-Identifier: GPL-3.0-or-later
//! The capability-trait **manager** (RULE-UI-012, ADR-0029): the single choke point
//! between widget endpoints and the capability registry. Trait state is NEVER a bare
//! field a variant file flips directly (`self.signed = true`); it lives in a
//! [`TraitSet`] that only this manager mutates, via a widget's `traits_mut()` endpoint.
//!
//! Drift protection (the reason this engine exists): the typed ids in [`ids`] are
//! compile-time asserted against `capabilities::REGISTERED` (the SSOT), so removing a
//! trait from the registry breaks the build, not a variant at runtime;
//! `cargo xtask govern ui` checks the reverse direction (every registered id has a
//! typed const) plus that every variant file toggles traits only through
//! `traits_mut()` — endpoints and traits can never silently diverge.

pub mod ids;
#[cfg(test)]
mod tests;

use std::fmt;

use crate::capabilities;

/// A capability-trait identifier. Construct typed ids via [`ids`] (compile-time bound to
/// `capabilities::REGISTERED`); the runtime-checked [`TraitId::registered`] is for
/// parsing data (widget `meta.toml`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TraitId(&'static str);

impl TraitId {
    /// Const constructor for the typed ids in [`ids`].
    pub const fn new(id: &'static str) -> Self {
        Self(id)
    }

    /// The trait's kebab-case id, as used in `meta.toml` and `capabilities::REGISTERED`.
    pub const fn as_str(self) -> &'static str {
        self.0
    }

    /// Runtime lookup: `Some(id)` when `id` is registered in `capabilities::REGISTERED`.
    pub fn registered(id: &str) -> Option<Self> {
        // Only 'static ids can be represented; registry ids are 'static, so find + leak
        // is avoided by mapping through the registry's own 'static str.
        capabilities::REGISTERED
            .iter()
            .find(|c| c.id == id)
            .map(|c| Self(c.id))
    }
}

/// Const-comparable string equality (no `PartialEq` in const contexts).
const fn str_eq(a: &str, b: &str) -> bool {
    let (ab, bb) = (a.as_bytes(), b.as_bytes());
    if ab.len() != bb.len() {
        return false;
    }
    let mut i = 0;
    while i < ab.len() {
        if ab[i] != bb[i] {
            return false;
        }
        i += 1;
    }
    true
}

/// A capability-trait VARIANT identifier: (trait id, variant id), bound at compile time
/// to `capabilities::REGISTERED_VARIANTS` via the consts in [`ids`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct VariantId {
    trait_id: &'static str,
    id: &'static str,
}

impl VariantId {
    /// Const constructor for the typed variant ids in [`ids`].
    pub const fn new(trait_id: &'static str, id: &'static str) -> Self {
        Self { trait_id, id }
    }

    /// The trait this variant belongs to.
    pub const fn trait_id(&self) -> &'static str {
        self.trait_id
    }

    /// The variant id.
    pub const fn as_str(&self) -> &'static str {
        self.id
    }

    /// Runtime lookup: `Some(v)` when (trait, variant) is in `capabilities::REGISTERED_VARIANTS`.
    pub fn registered(trait_id: &str, id: &str) -> Option<Self> {
        capabilities::REGISTERED_VARIANTS
            .iter()
            .find(|v| v.trait_id == trait_id && v.id == id)
            .map(|v| Self {
                trait_id: v.trait_id,
                id: v.id,
            })
    }
}

/// The set of capability traits enabled on one widget instance. Bits index into
/// `capabilities::REGISTERED`, so a [`TraitSet`] can never reference an unregistered
/// trait (unknown ids are ignored by mutation, rejected by [`TraitSet::resolve_meta`]).
/// `variant_bits` indexes `capabilities::REGISTERED_VARIANTS` — the selected variant of
/// each enabled trait (traits have variants too; same SSOT discipline, RULE-UI-012).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TraitSet {
    bits: u64,
    variant_bits: u64,
}

impl TraitSet {
    /// The empty set (source component's nominal look).
    pub const EMPTY: Self = Self {
        bits: 0,
        variant_bits: 0,
    };

    /// Bit index of `id` in the registry, if registered (const — usable in asserts).
    pub const fn bit_of(id: &str) -> Option<u32> {
        let mut i = 0usize;
        while i < capabilities::REGISTERED.len() {
            if str_eq(capabilities::REGISTERED[i].id, id) {
                return Some(i as u32);
            }
            i += 1;
        }
        None
    }

    /// Bit index of the variant (`trait_id`, `id`) in the variant registry, if registered.
    pub const fn variant_bit_of(trait_id: &str, id: &str) -> Option<u32> {
        let mut i = 0usize;
        while i < capabilities::REGISTERED_VARIANTS.len() {
            let v = &capabilities::REGISTERED_VARIANTS[i];
            if str_eq(v.trait_id, trait_id) && str_eq(v.id, id) {
                return Some(i as u32);
            }
            i += 1;
        }
        None
    }

    /// The empty set.
    pub fn empty() -> Self {
        Self::EMPTY
    }

    /// Enable a trait. The ONLY mutation seam (RULE-UI-012) — widget endpoints call
    /// this via `traits_mut()`; unregistered ids are ignored here and caught by
    /// `govern ui` / the const asserts on [`ids`]. Enabling also selects the trait's
    /// DEFAULT variant (its first entry in `capabilities::REGISTERED_VARIANTS`).
    pub fn enable(&mut self, id: TraitId) {
        if let Some(b) = Self::bit_of(id.as_str()) {
            self.bits |= 1u64 << b;
            // default variant = first registered variant of this trait
            let mut i = 0usize;
            while i < capabilities::REGISTERED_VARIANTS.len() {
                let v = &capabilities::REGISTERED_VARIANTS[i];
                if str_eq(v.trait_id, id.as_str()) {
                    self.variant_bits |= 1u64 << i as u32;
                    break;
                }
                i += 1;
            }
        }
    }

    /// Disable a trait (back to the nominal look).
    pub fn disable(&mut self, id: TraitId) {
        if let Some(b) = Self::bit_of(id.as_str()) {
            self.bits &= !(1u64 << b);
        }
    }

    /// Flip a trait (the variant-playground toggle, M3-09).
    pub fn toggle(&mut self, id: TraitId) {
        if self.has(id) {
            self.disable(id);
        } else {
            self.enable(id);
        }
    }

    /// Is `id` enabled?
    pub fn has(&self, id: TraitId) -> bool {
        Self::bit_of(id.as_str()).is_some_and(|b| self.bits & (1u64 << b) != 0)
    }

    /// Select the variant of an enabled trait (traits have variants too — same SSOT:
    /// the variant must be registered AND belong to `id`). Replaces any previously
    /// selected variant of that trait. Errors are coded (BK-UI-TRAIT-003).
    pub fn set_variant(&mut self, id: TraitId, variant: VariantId) -> Result<(), TraitError> {
        if variant.trait_id() != id.as_str() {
            return Err(TraitError::UnknownVariant {
                trait_id: id.as_str().to_string(),
                id: variant.as_str().to_string(),
            });
        }
        let Some(b) = Self::variant_bit_of(id.as_str(), variant.as_str()) else {
            return Err(TraitError::UnknownVariant {
                trait_id: id.as_str().to_string(),
                id: variant.as_str().to_string(),
            });
        };
        // clear other variants of the same trait, then set this one
        let mut i = 0usize;
        while i < capabilities::REGISTERED_VARIANTS.len() {
            let v = &capabilities::REGISTERED_VARIANTS[i];
            if str_eq(v.trait_id, id.as_str()) {
                self.variant_bits &= !(1u64 << i as u32);
            }
            i += 1;
        }
        self.variant_bits |= 1u64 << b;
        Ok(())
    }

    /// The selected variant id of `id`, if the trait is enabled and has a variant set.
    pub fn variant_of(&self, id: TraitId) -> Option<&'static str> {
        if !self.has(id) {
            return None;
        }
        capabilities::REGISTERED_VARIANTS
            .iter()
            .enumerate()
            .find(|(i, v)| {
                v.trait_id == id.as_str() && self.variant_bits & (1u64 << *i as u32) != 0
            })
            .map(|(_, v)| v.id)
    }

    /// Is no trait enabled?
    pub fn is_empty(&self) -> bool {
        self.bits == 0
    }

    /// The enabled trait ids, in registry order.
    pub fn iter(&self) -> impl Iterator<Item = &'static str> + '_ {
        capabilities::REGISTERED
            .iter()
            .enumerate()
            .filter(move |(i, _)| self.bits & (1u64 << *i as u32) != 0)
            .map(|(_, c)| c.id)
    }

    /// Union of `sets`.
    pub fn union(sets: impl IntoIterator<Item = TraitSet>) -> Self {
        let mut out = Self::EMPTY;
        for s in sets {
            out.bits |= s.bits;
            out.variant_bits |= s.variant_bits;
        }
        out
    }

    /// Resolve the trait set a widget's `meta.toml` declares ([widget].traits) — used by
    /// the gallery's version-history panel and by `govern ui`-equivalent runtime checks.
    /// Unknown ids are an error (BK-UI-TRAIT-001), never silently dropped.
    pub fn resolve_meta(widget: &str, meta_toml: &str) -> Result<Self, TraitError> {
        let table: toml::Table =
            meta_toml
                .parse::<toml::Table>()
                .map_err(|e| TraitError::MetaParse {
                    widget: widget.to_string(),
                    detail: e.to_string(),
                })?;
        let mut out = Self::EMPTY;
        if let Some(traits) = table
            .get("widget")
            .and_then(|w| w.as_table())
            .and_then(|w| w.get("traits"))
            .and_then(|t| t.as_array())
        {
            for t in traits {
                let id = t.as_str().ok_or_else(|| TraitError::UnknownTrait {
                    widget: widget.to_string(),
                    id: t.to_string(),
                })?;
                let Some(tid) = TraitId::registered(id) else {
                    return Err(TraitError::UnknownTrait {
                        widget: widget.to_string(),
                        id: id.to_string(),
                    });
                };
                out.enable(tid);
            }
        }
        Ok(out)
    }
}

impl fmt::Display for TraitSet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let ids: Vec<&str> = self.iter().collect();
        write!(f, "[{}]", ids.join(", "))
    }
}

/// Errors surfaced by the traits manager — each has a stable code AND a readable message
/// (RULE-ERR-001): copyable by the user, reported to the developer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TraitError {
    /// BK-UI-TRAIT-001: a `meta.toml` (or caller) names a trait that is not in
    /// `capabilities::REGISTERED`.
    UnknownTrait {
        /// Widget whose meta declared the trait.
        widget: String,
        /// The unregistered trait id.
        id: String,
    },
    /// BK-UI-TRAIT-002: the widget `meta.toml` did not parse.
    MetaParse {
        /// Widget whose meta failed to parse.
        widget: String,
        /// The parser's detail.
        detail: String,
    },
    /// BK-UI-TRAIT-003: a variant that is not registered for the given trait.
    UnknownVariant {
        /// The trait the variant was requested for.
        trait_id: String,
        /// The unregistered (or misattributed) variant id.
        id: String,
    },
}

impl fmt::Display for TraitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownTrait { widget, id } => write!(
                f,
                "BK-UI-TRAIT-001: widget {widget:?} declares unregistered capability trait {id:?} (add it to capabilities::REGISTERED + traits::ids first)"
            ),
            Self::MetaParse { widget, detail } => {
                write!(
                    f,
                    "BK-UI-TRAIT-002: widget {widget:?} meta.toml does not parse: {detail}"
                )
            }
            Self::UnknownVariant { trait_id, id } => write!(
                f,
                "BK-UI-TRAIT-003: variant {id:?} is not registered for trait {trait_id:?} (add it to capabilities::REGISTERED_VARIANTS + traits::ids first)"
            ),
        }
    }
}

impl std::error::Error for TraitError {}
