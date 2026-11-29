# Runbook — upgrading gpui-kit (M3-11)

The ONE UI dependency (ADR-0007). Upgrades are deliberate, gated, and governor-checked.

1. **Bump centrally** (RULE-DEP-001): one `gpui-kit = "<ver>"` in the workspace
   `Cargo.toml`; `cargo update -p gpui-kit --precise <ver>`; run
   `PATH=… cargo deny check` — new transitive duplicates of our pinned crates need
   `[[bans.skip]]` entries in `deny.toml` with a comment, documented in a superseding
   ADR to ADR-0028 (remove skips when the gpui tree converges them).
2. **Inventory diff:** refresh `docs/registry/gpui-kit-components.toml` — added/removed/
   renamed components vs the published list at gpui-kit.com/component/.
3. **Fix the gallery until green:** `cargo run -p bookkeepy-gallery --bin gallery`, walk
   every section, fix compile errors section-by-section; then
   `cargo xtask govern ui` — every inventory `covered` entry must point at a live
   section, every `exception` needs a justified note; flip entries as sections land.
4. **Restyle parity:** re-check each section against its `references/designlanguage`
   sheet (RULE-UI-013 — visual check with vision on rendered output); adjust only through
   the theme bridge (`crates/ui/src/theme.rs`) or `language/` presets, never at call sites.
5. **Traits/registry parity:** new/changed components may add capability traits — add to
   `capabilities::REGISTERED` + `traits::ids` (const asserts) + `meta.toml` of the widget
   that consumes them; `govern ui` checks 4–6 must stay green.
6. **Full gate before merge:** `cargo xtask check` (fmt, clippy -D warnings, tests,
   govern, bench, deny) — all local; GitHub Actions only on releases (RULE-CI-001).
7. **Record:** CHANGELOG entry + ADR if the upgrade changed any decision (ADR-0007/0028
   supersession pattern).
