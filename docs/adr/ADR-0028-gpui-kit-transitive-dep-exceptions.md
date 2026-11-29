# ADR-0028 — gpui-kit 0.11.0 transitive dependency exceptions (deny.toml skips)

- **Status:** accepted
- **Date:** 2026-11-25
- **Deciders:** Andy (product) + Vibe (engineering)
- **Context:** pulling in gpui-kit 0.11.0 (ADR-0007) adds the gpui/resvg/zbus/windows
  stack, which pins its own versions of 56 common crates (base64, bitflags, windows-*,
  hashbrown, itertools, rand_core, …) and includes 5 unmaintained transitive crates
  (instant, paste, ttf-parser, rustybuzz, zvariant). `cargo deny check` failed on the
  M3-UI PR branch: bans (duplicates) + advisories (unmaintained).
- **Decision:** keep `bans.multiple-versions = "deny"` and `wildcards = "deny"` for OUR
  direct dependencies (RULE-DEP-001 — every workspace dep stays pinned to one latest
  version), and add `[[bans.skip]]` entries for exactly the 56 crates the gpui-kit tree
  duplicates, listed in `deny.toml` with a comment. Set `advisories.unmaintained =
  "workspace"` — unmaintained lint applies to our direct deps (all maintained); the 5
  unmaintained transitive crates are named here and in deny.toml. `yanked = "deny"` and
  RUSTSEC vulnerabilities still fail by default; licenses stay strict (allow-list only).
- **Consequences:** the deny gate is green with gpui-kit in the tree; the skip list is the
  audit surface for "why is this crate duplicated" — **re-evaluated at every dependency
  bump (Renovate)**: when gpui-kit converges a duplicate, remove its skip entry. If a
  RUSTSEC advisory appears in the gpui tree, it still fails the gate (only the
  *unmaintained* scope is workspace-limited).
- **Alternatives considered:** `multiple-versions = "warn"` globally (rejected — weakens
  the bloat/audit guard for our own deps); forking/patching gpui-kit (rejected — ADR-0007
  forbids forking the UI stack).
