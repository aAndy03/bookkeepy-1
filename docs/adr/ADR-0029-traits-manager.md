# ADR-0029 — capability-trait manager engine (RULE-UI-012)

- **Status:** accepted
- **Date:** 2026-11-25
- **Deciders:** Andy (product) + Vibe (engineering)
- **Context:** RULE-UI-011 made every widget surface a builder endpoint, and RULE-UI-007/008
  made variants = toggles of registered capability traits. The remaining drift risk: a
  variant file flipping a bare field (`self.signed = true`) directly, so the registry
  (`capabilities::REGISTERED`), the widget `meta.toml`, and the code can diverge without
  anything noticing — e.g. an endpoint updated while its trait declaration is forgotten.
  Traits must not interact with code directly; they need a manager / third party.
- **Decision:** a traits-manager engine in `crates/ui/src/traits/` is the ONLY mutation path
  for trait state:
  - `TraitSet` (bit set over `capabilities::REGISTERED`) is the only trait-state type a
    widget holds; widgets expose `pub(crate) fn traits_mut()` as the single endpoint, and
    variant files toggle via `self.traits_mut().enable(traits::ids::SIGNED)`.
  - `traits::ids` holds one typed `TraitId` const per registered trait, each **compile-time
    asserted** against `capabilities::REGISTERED` — removing a trait from the registry
    breaks the build; adding one without a typed const fails `govern ui`.
  - `TraitSet::resolve_meta(widget, meta_toml)` resolves a widget's declared traits at
    runtime (gallery version-history panel), rejecting unknown ids with coded errors
    (BK-UI-TRAIT-001/002, RULE-ERR-001).
  - `govern ui` gained two checks: (5) two-way registry↔ids parity, every registered trait
    consumed by ≥1 widget meta OR listed in `traits::ids::RESERVED` with a reason, variant
    files must call `.traits_mut()` and no `fn set_*` direct setter may exist in a widget
    folder; (6) every widget folder has a `widgets::REGISTRY` entry + gallery coverage
    (`gallery.section.widget.<id>` in en+ro + referenced from gallery sources).
  - Backend analog (already the pattern, now stated as policy): engines expose one
    `api/` function per operation; behavior/traits attach at those endpoints only.
- **Consequences:** endpoints and traits cannot drift — the compiler catches registry→ids
  drift, `govern ui` catches the reverse + unmanaged mutation, and tests pin the manager's
  behavior (RULE-TEST-001). Cost: one indirection (`traits_mut()`) per toggle.
- **Alternatives considered:** macro-generated setters per trait (rejected — hides the
  choke point, harder to govern); runtime-only validation (rejected — drift should fail
  at compile time where possible).
