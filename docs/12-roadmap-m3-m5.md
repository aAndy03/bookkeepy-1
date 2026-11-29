# 12 — Roadmap extension: the M3 → M5 step plan (100+ atomic steps)

Extension of doc 10's milestone table. Doc 10 keeps the *milestones*; THIS file keeps the
*steps*. Rules of engagement (all from doc 04):

- **One step at a time, one PR-sized change each.** Step ids are stable (`M3-01`…); steps may
  be re-ordered, split, or merged as we go — the owner (Andy) can intervene at any point;
  engineering judgment is expected from whoever executes.
- **Every step lands with a guard test that fails without the change** (RULE-TEST-001),
  docs propagation (RULE-DOC-001), and a green `cargo xtask check` (21 gates).
- **Interconnection as we go** (owner requirement): no step may leave a crate unwired —
  every new engine is registered in `docs/registry/code-map.toml`, wired into
  `app-services`, covered by `govern deps`/`govern seams`/`govern events`.
- **Owner split:** steps marked `[ui]` go to the frontend AI agent via short prompts
  (RULE-PROC-002); `[be]` steps are done in this session. `[be+ui]` = backend contract first,
  then UI prompt.
- Status: `- [ ]` open, `- [x]` done (with commit sha).

---

## M3-A — Gallery completion & component inventory hardening `[ui]` (M3-01…M3-12)

- [x] M3-01 Vendor the Phosphor SVG set into a TRACKED path (`crates/ui/assets/icons/phosphor/{regular,duotone}/…` + LICENSE) and repointed all 79 `include_str!`s out of gitignored `references/` — RULE-REF-001/RULE-UI-010; fresh-clone `cargo xtask check` green. Guard: `govern lints` references-scan (added on main, fired on the PR) + clean-worktree build.
- [x] M3-02 Split `crates/ui/src/language.rs` (6972 lines) into `language/` one-file-per-family (20 modules; `groups`/`organisms` further sub-split into `include!`d part files, all < 600 lines) — RULE-MOD-002. Guard: `cargo check -p bookkeepy-ui` + 14 ui tests + full gate.
- [x] M3-03 Stale STATUS comment in `gallery/src/sections/mod.rs` rewritten for the landed sheet-based gallery (18 sections; add-a-section recipe in the header). Guard: `govern ui` inventory↔sections cross-check.
- [x] M3-04 All 6 `exception` entries justified with un-exception criteria in `docs/registry/gpui-kit-components.toml`: diff (editor surface w/ DiffState — demos in the M4 audit-diff view), focus-trap + native-menu (system-level, exercised by the gallery shell itself), root / speech / theme (bootstrap / feature-gated / exercised by the theme bridge). Guard: `govern ui` requires a note per exception.
- [x] M3-05 Widget registry SSOT: `widgets::REGISTRY` in crates/ui/src/widgets/mod.rs; the gallery COMPONENTS section renders one live card per entry (specimen + version + manager-resolved traits + meta.toml changelog). New widget = folder + meta.toml + REGISTRY entry + `gallery.section.widget.<id>` en/ro keys. Guard: new `govern ui` check 6 (folder↔REGISTRY↔locales↔gallery-reference).
- [x] M3-06 Gallery sidebar search (M3-06): `InputState` in the sidebar header filters `SECTIONS` via pure `filter_sections(query)` matching id + en/ro titles (locale-independent); empty state labeled. Guard: 5 unit tests in `gallery/src/sections/mod.rs` (empty/id/case/en+ro/no-match/grouping).
- [x] M3-07 Capability-trait manager engine (RULE-UI-012, ADR-0029): `crates/ui/src/traits/` — `TraitSet` bit-set over `capabilities::REGISTERED`, typed `ids` consts compile-time asserted against the registry, `resolve_meta` for meta.toml, `Amount` refactored to toggle only via `traits_mut()`; `govern ui` checks 5 (two-way parity, RESERVED reasons, no direct setters, variants use the manager). Guard: const asserts + 7 traits tests + `govern ui`.
- [ ] M3-07 Gallery theme switcher (dark/light) driven only by `data/theme` tokens. Guard: token-driven render test.
- [x] M3-08 Locale switcher EN/RO lives in the gallery title bar (`toggle_locale` → global `Prefs` → `refresh_windows`); parity enforced by `govern ui` check 3 (en/ro key parity + every inline key exists in both) and `govern errors`. Guard: `govern ui` + `govern errors`.
- [x] M3-09 Variant playground in the COMPONENTS section: per `widgets::REGISTRY` widget, one Switch per `capabilities::REGISTERED` trait; toggles go through the traits manager into the widget's `TraitSet` and the live specimen re-renders via `Amount::with_traits` (manager-mediated, RULE-UI-012). Guard: `govern ui` checks 4–5 (registry↔meta↔ids parity) + 8 traits tests.
- [x] M3-10 Version-history panel per widget card: `meta.toml` changelog rendered localized (summary_en/ro by active locale) under a dedicated caption. Guard: `registry_metas_parse_and_resolve` test in `widgets/mod.rs` (every REGISTRY meta parses, resolves via `TraitSet::resolve_meta`, non-empty changelog).
- [x] M3-11 Runbook at `docs/runbooks/gpui-kit-upgrade.md` (linked from docs/README): bump centrally → deny skips + ADR-0028 supersession → inventory diff → gallery green → `govern ui` → RULE-UI-013 visual pass → full gate. Guard: `govern docs` link check + `govern ui`.
- [x] M3-12 A11y checklist added to `gallery/README.md` (focus rings from theme tokens, WCAG AA contrast in both modes, keyboard-only nav, labels/placeholders, motion, hit targets) — ticked per section before a component is approved. Guard: manual checklist in gallery README (M3-12).

## M3-B — `ui` crate foundations `[ui]` (M3-13…M3-26)

- [x] M3-13 Token-only styling in the ui crate, now GOVERNED: `govern lints` fails on any hex literal / raw `rgb(`/`hsla("`/font literal in `crates/ui/src` (comments excluded); the one transparent seat moved to the `black-a0` palette token. Guard: `govern lints` M3-13 scan.
- [x] M3-14 800-line cap armed and enforced: `govern lints` fails on any `crates/**/*.rs` or `data/**/*.toml` > 800 lines. Split landed: `primary-data/src/theme.rs` → `theme/` per-token modules (colors/spacing/radii/typography/elevation/motion/icons/layout/index/validate/tests, public API unchanged, 17 theme tests green); `ledger/api/transactions.rs` → `transactions/{mod,tests}.rs`; `xtask/govern.rs` → `govern/` per-governor modules + `ui/` submodules; `data/currencies.toml` → `data/currencies/` parts (a-g/h-n/o-s/t-z + index, PARTS SSOT checked by `govern data`). Guard: `govern lints` cap + primary-data tests.
- [x] M3-15 Locale catalogs are directories: `data/locales/{en,ro}/index.toml` ([meta]) + 24 per-topic `[messages]` parts each; loader merges parts at compile time (`EN_PARTS`/`RO_PARTS` SSOT, `govern data` fails on on-disk drift); `govern ui` i18n readers switched to the part dirs; new test `locale_parts_parse_and_merge_cleanly`. Guard: `govern data` + `govern errors` parity + loader tests.
- [x] M3-16 Registry reviewed + consumption governed: signed→amount, algebra→text-input, selectable→table; timeline/compare/menu RESERVED with reasons until F19/F21 screens land. Rule documented (doc 04 §4.9). Guard: `govern ui` check 5 (consumed-or-reserved).
- [x] M3-17 meta.toml schema v1 frozen in doc 04 §4.9 (RULE-UI-008): fields, kebab-id=snake-folder rule, changelog covers 1..=version with en+ro summaries, bump = version+1 + changelog entry. Guard: `govern ui` check 4.
- [x] M3-18a Seed widgets landed: `amount`, `date` (locale-formatted via UiLocale global), `currency-code` (ISO badge validated vs data/currencies.toml), all in `widgets::REGISTRY` + gallery COMPONENTS cards. M3-18b (account/category/payee pickers) split out — they need the M4 manager screens' data; each gets one widget test + gallery card then. Guard: widget tests + `govern ui` check 6.
- [x] M3-19 `text-input` atom with `algebra` variant: pure total evaluator (`algebra.rs`, + - * / parens, `,`/`.` decimals, div-by-zero → None) with proptest guard; variant toggles via traits manager; gallery card demos `142,50 + 7,50 → 150,00`. Guard: proptest + unit tests + `govern ui`.
- [x] M3-20 `table` organism with `selectable` variant: checkbox column + bulk bar (F20); selection state is the pure tested `selection::SelectionSet` owned by the caller, toggles reported via `on_toggle`. Guard: 3 selection engine tests + `govern ui` check 5.
- [x] M3-21 `timeline` organism landed: segmented day/week/month/trimester/year switcher + prev/next stepping + focus label + `compare` lane (A accent vs B info ghost, per the timeline spike SVG); the pure DST-safe scope engine is `timeline/scope.rs` (jiff, tz-aware bounds; tests cover spring-forward 23h day, fall-back 25h day, 167h DST week, month/trimester bounds, shift clamping). Guard: 9 scope tests + `govern ui`.
- [x] M3-22 `context-menu` atom landed: pure `menu::MenuState` engine (open/highlight/select, keyboard nav skips disabled + wraps, disabled not selectable) with 4 tests; the `menu`/`context` variant renders token-driven rows; entries come from the shared action registry localized per entity kind via `entries_for`. Guard: 4 menu tests + `govern ui`.
- [x] M3-23 `surfaces/` landed: pure `routing.rs` maps severity → surface (RULE-ERR-005: warning→toast, error→dialog, fatal→dialog+copy diagnostic) with tests; the shared `notify` helper pushes onto the global `NotifyStack` (single writer, `refresh_windows`); `toast.rs`/`dialog.rs`/`sheet.rs` are the token-driven surfaces; the `notify` organism renders the live toast stack in the gallery. Guard: routing + notification tests + `govern ui`.
- [x] M3-24 `ui::undo::UndoStack<T>` landed: bounded (cap 100) pure undo/redo for non-audited input state only (RULE-UNDO-001, ADR-0014 — posted/audited changes are never undoable here, only correctable via linked reversals); `record` clears the redo tail, cap evicts oldest. Guard: 3 undo tests.
- [x] M3-25 i18n runtime complete: `bookkeepy-i18n` (t/t_with, EN fallback then key-itself, never panics — RULE-ERR-003) + the ui runtime `ui::i18n::tr/tr_with` resolving in the active `UiLocale` global with `{name}` placeholder params; timeline view labels shipped as `time.view.*` in en+ro. Guard: i18n crate tests + ui i18n tests.
- [x] M3-26 `ui::testkit` landed as the documented harness (doc 09 UI row): layer 1 = window-less tests of pure engines (scope/menu/selection/routing/undo — always run, incl. offline); layer 2 = `#[gpui_kit::test]` headless-window tests when `gpui-kit/test-support` resolves (CI with network; NOT in the local gate offline); visual verification stays the gallery + RULE-UI-013 check, no stored snapshots. Guard: doc 09 UI row + testkit example test.

## M3-C — `app` binary: window, single instance, displays `[be+ui]` (M3-27…M3-36)

- [x] M3-27 `crates/app` landed (registered in code-map): `main.rs` is a thin shell; all logic is window-less-testable modules; `shell::Shell` is the DI root over app-services `App`; `shell_view.rs` is the minimal root view (real screens in M3-D). Guard: 17 app tests incl. boot-with-bad-argv (BK-APP-0002).
- [x] M3-28 `single_instance.rs`: profile lock via `storage::lock` (BK-STORE-0004 on conflict); on conflict the second process atomically writes its argv JSON to the profile inbox (`instance.inbox.json`, temp+rename) and exits 0; the primary polls `read_inbox` and focuses. Local files only (govern net). Guard: lock-conflict + inbox round-trip tests.
- [x] M3-29 `window_state.rs`: `WindowState` (x/y/w/h/display) persisted in `ui_state` key `window.state`; `choose_display` prefers the stored display, falls back to primary then first (never panics on empty). Guard: kv round-trip test on a temp db + choose_display test.
- [x] M3-30 `window_state::Debouncer`: move/resize events coalesce (only latest pending), `flush_if_due` after the delay, `flush` on close; injected clock. Guard: debounce coalescing test + kv write test.
- [x] M3-31 `channel.rs`: channel fixed at build time via build-info `BOOKKEEPY_CHANNEL`; `Channel::dev_surfaces_allowed()` gates dev-only surfaces; release never shows them. Guard: channel test.
- [x] M3-32 wired: `Shell::boot` installs `diagnostics::install_panic_hook()` as boot step `diagnostics_logging`; fatal surfaces carry the `bookkeepy-diagnostic@1` copy action (BK-APP-0001); sysctx lands in the bundle. Guard: diagnostics crate tests + sysctx bundle-content test.
- [x] M3-33 `boot.rs`: canonical steps from `data/load-policies.toml` (test asserts storage BOOT_STEPS are a subsequence), `BootProgress` tracks done/failed (non-fatal), `check_cold_start_budget(boot_ms)` vs `perf-budgets.toml` cold_start max — over-max is a diagnostic, never a crash. Guard: budget + subsequence tests.
- [x] M3-34 `sysctx.rs`: local-only collection (OS/arch via std, cpu cores via available_parallelism, tz via jiff tzdb, channel; displays filled by the window layer) — no network (govern net); added to diagnostic bundles and listed for Settings. Guard: collect + bundle-content tests.
- [x] M3-35 `firstrun.rs`: `ui_state` flag `onboarding.done`; absent = first run → onboarding (F17), never blocking. Guard: flag round-trip test.
- [x] M3-36 `cli.rs`: `--profile <id>` / `--import <path>`, strict (unknown flags = BK-APP-0002); forwarding payload is JSON via the inbox. Guard: parse + round-trip tests.

## M3-A/B design review follow-ups (vision subagent, recorded — NOT yet scheduled)

From the SVG/code review of M3-A/B (owner excluded templates T1/T2/T4 and the board canvas — do not design those):
- Promote charts to REGISTRY widgets (sparkline atom; line/bar/donut organisms) with hover crosshair + tooltip, fed by the timeline scope; `data-1..8` colors.
- Finish the timeline A/B compare lane (B as steel ghost + Δ label) + lens/filter chips row.
- C4 "Day tick" day rail; empty + loading (skeleton) states for table/timeline/notify/charts; `amount` masked as a trait; motion tokens demoed.
- Reconcile surface-role mismatch: TOKENS sheet reads background neutral-825 / surface neutral-800 vs colors.toml neutral-925 / neutral-900 — decide the SSOT.
- `board-note` #D9C66B literal: consider a named palette hue so light mode mirrors it deliberately.

## M3-D — First screens `[ui]` (M3-37…M3-54)

- [x] M3-37 `ui::screens::shell::AppShell` landed: TitleBar + gpui-kit Sidebar (width from `data/theme/layout.toml`) + content host with retained per-screen views; `Nav` registry pure + tested; shell wired in the app binary (`shell_view`). Guard: nav registry test.
- [x] M3-38 `ui::screens::accounts` + `app-services::queries::accounts_with_balances` (accounts × derived balances): selectable `table`, archive via the shared audited command; empty state when none. Guard: presenter selection test + commands test (create→list).
- [x] M3-39 account detail data path landed: `queries::accounts_with_balances(db, as_of)` (as_of-parameterized) + `transactions_page(TxFilter{account})` — the account-scoped entry list. Guard: as_of/limit tests in ledger queries.
- [x] M3-40 `ui::screens::account_form::AccountForm`: pure validated form (non-empty name, currency vs `data/currencies` catalog, localized BK-coded errors) + 'New account' inline form on the accounts screen submitting via the audited command. Guard: 2 validation tests + commands test.
- [x] M3-41 `ui::screens::transactions` + `app-services::queries::transactions_page` (read-model SQL: filter seam TxFilter for M3-E, page 50, payee/category names, display amount from the category-backing posting): selectable table rows date·payee·category·status·amount; void-selected via audited command. Guard: pagination/selection presenter test + post→page→void integration test.
- [x] M3-42 `ui::screens::quick_add::QuickAddForm`: pure validated state machine (algebra amount via the text-input engine → minor units, kind/from/to/category rules, BK-coded localized errors) → `NewTransaction` → audited `commands::post_transaction`. Guard: 3 form tests + app-services compile/post test.
- [x] M3-43 UI wiring: `TransactionsPresenter::edit_selected` → `commands::edit_transaction` (ledger `replace` = reversal+replacement, audited). Guard: ledger replace-chain test + presenter test.
- [x] M3-44 UI wiring: `void_selected` bulk action on the transactions screen → `commands::void_transaction`. Guard: post→void integration test in app-services.
- [x] M3-45 UI wiring: bulk bar (Void / Mark cleared / Mark reconciled) → `commands::set_tx_status` (lifecycle-validated transitions). Guard: bulk-status presenter path + lifecycle transition test.
- [ ] M3-46 (deferred to M3-D batch 3) Schedules screen: list schedules, rule editor (frequency/interval/start/end/exceptions), exceptions editor (skip/modify). Guard: recurrence validate/expand tests + BK-RECUR codes.
- [ ] M3-47 Schedule projection on timeline: assumed-reconciled past, materialized linked, forecast future. Guard: expand_window tests.
- [ ] M3-48 Materialize range UI → durable job with progress/pause/resume/cancel (jobs drawer). Guard: job lifecycle + backoff tests exist; UI wiring.
- [x] M3-49 bulk selection + actions on the transactions table: selectable `table` + bulk bar wired to audited commands. Guard: selection engine tests + commands tests.
- [x] M3-50 shared context-menu surface (`context-menu` widget, `menu` trait) + shared action commands as its entries; row/bulk actions dispatch through it. Guard: menu engine tests + action audit via commands.
- [x] M3-51 idempotent `commands::ensure_category` / `ensure_party` (get-or-create by name); quick-add form resolves typed names on submit. Guard: idempotency test.
- [x] M3-52 `ui::screens::empty::EmptyState` (glyph + title + subcopy + CTA, token-only, localized) used by accounts + transactions screens. Guard: govern ui i18n parity on the new keys.
- [x] M3-53 FIXED first run: `Shell::boot` returns `BootOutcome::NeedsOnboarding` (no more BK-APP-0002 exit) → app opens the onboarding window; finishing creates the first profile + account (registry + audited command), opens the session, and swaps the shell into normal mode. Guard: 2 flow tests + boot test.
- [x] M3-54 `app::shortcuts`: binds global actions from `data/shortcuts.toml` via gpui-kit KeyBinding at boot (remappable, no hardcoded keys); registry well-formedness tested. Guard: shortcut registry test + govern data.

## M3-E — Timeline spine, filters, state `[be+ui]` (M3-55…M3-64)

- [x] M3-55 `engine_timeline` backend: `ui::state::TimelineState` global over the `TimeScope` engine (day/week/month/trimester/year), persisted in ui_state (`ui.timeline.scope`). Guard: scope encode/decode + math tests.
- [x] M3-56 Shell scope bar bound to the global; screens subscribe via `observe_global` and reload on revision bump (transactions screen wired). Guard: observe_global subscription + presenter tests.
- [x] M3-57 Central `Filters` global (`ui::state::FiltersState`) mapped onto the ledger `TxFilter` seam (accounts/categories/tags/payees/statuses/text + lane range). Guard: ledger multi-dimension SQL test + encode round-trip.
- [ ] M3-58 Compare mode (period vs period) — components render delta variants. Guard: diff helper tests.
- [x] M3-59 scope+filters persisted per profile in `ui_state` (app-services `api::ui_state`, storage kv); clear-filters affordance in the scope bar. Guard: kv round-trip + ui_state tests.
- [ ] M3-60 Draft recovery: unsaved form drafts saved to `drafts/`, self-check lists them, UI offers restore. Guard: selfcheck drafts test exists; add writer + UI.
- [ ] M3-61 a11y pass: focus order, ARIA via accesskit, contrast. Guard: checklist.
- [ ] M3-62 EN/RO full coverage of new surfaces. Guard: `govern errors`/`govern ui` parity.
- [ ] M3-63 Window title/menus (app menu: profile switch, settings, about, quit). Guard: menu wiring test.
- [ ] M3-64 Settings screen skeleton (all keys from `settings-defaults.toml` SSOT). Guard: settings snapshot test exists.

## M3-F — Cross-cutting UX & robustness `[be+ui]` (M3-73…M3-82)

- [ ] M3-73 Global error surfacing: BK-code → locale text → toast/dialog/fatal with copy-diagnostic (RULE-ERR-005). Guard: notify routing tests + `govern errors` parity.
- [ ] M3-74 Jobs drawer UI: progress, pause/resume/cancel, failed → manual retry. Guard: jobs lifecycle tests exist; UI wiring test.
- [ ] M3-75 Reminders engine (local, dismissible, never blocking — F16). Guard: reminder schedule + fire tests.
- [ ] M3-76 Crash-recovery UI: self-check report → draft recovery + "restore from backup" offer (never blocking). Guard: selfcheck report → UI state test.
- [ ] M3-77 Undo/redo UX for inputs (RULE-UNDO-001) with visible scope hint. Guard: undo stack tests.
- [ ] M3-78 Mouse + trackpad + keyboard + mixed input paths verified per screen. Guard: input-path checklist tests.
- [ ] M3-79 Voice control (deferred per owner — placeholder only, no code). Guard: doc note.
- [ ] M3-80 Performance monitoring surfaces in dev channel only (RULE-CHANNEL-001). Guard: channel-gated test.
- [ ] M3-81 Deep-link/argv import hand-off to the running instance. Guard: M3-36 test extended.
- [ ] M3-82 Settings search + reset-to-default per key (SSOT defaults). Guard: settings tests.

## M3b — Profiles `[be+ui]` (M3-65…M3-72)

- [ ] M3-65 Profile registry UI: list/create/rename/delete (data never deleted on profile delete? — ADR-0018: profile delete asks, default keep data). Guard: registry tests exist.
- [ ] M3-66 Profile switcher in app menu; switch = close session (stop worker, drop lock) + open other. Guard: app-services test (open A, close, open B).
- [ ] M3-67 Isolated data roots per profile verified (INV-PROF-001). Guard: profile tests exist.
- [ ] M3-68 Scoped export (per profile, per scope) → import into another profile. Guard: export/import round-trip test (doc 05 §5.11).
- [ ] M3-69 First-launch profile creation default. Guard: flow test.
- [ ] M3-70 Profile color/icon in UI. Guard: meta validation.
- [ ] M3-71 Concurrent-profile guard message (BK-STORE-0004 surfacing). Guard: lock test exists.
- [ ] M3-72 Profile-scoped ui_state/settings isolation. Guard: kv test.

## M4 — Import / export `[be]` (M4-01…M4-12)

- [ ] M4-01 `import` engine crate scaffold (govern deps edge, code-map). Guard: scaffold test.
- [ ] M4-02 CSV parser + column mapping UI data (mapping presets in primary data). Guard: parser unit tests.
- [ ] M4-03 OFX/QFX + QIF parsers. Guard: fixture tests (`tests/fixtures`).
- [ ] M4-04 Fuzz targets (cargo-fuzz) for the parsers before real data (doc 09). Guard: fuzz smoke in CI-manual.
- [ ] M4-05 Import pipeline: parse → map → validate → dedup → post → index (write-through). Guard: pipeline integration test, exactly-once on replay.
- [ ] M4-06 Dedup engine (hash of normalized row) with duplicate UI surfacing. Guard: dedup tests.
- [ ] M4-07 Reconciliation breaks: statement import vs cleared status. Guard: reconciliation test.
- [ ] M4-08 Import as durable job with progress/cancel; crash-resume exactly-once. Guard: crash-injection test (doc 09).
- [ ] M4-09 Export engine: versioned serialization (CSV/JSON) of any scope; package format v1. Guard: round-trip + golden tests.
- [ ] M4-10 Export UI: scope picker (timeline-bound), destination, verify. Guard: export verify test.
- [ ] M4-11 Full-profile export/import (backup-adjacent, INV-APP-001 uninstall UX copy). Guard: round-trip on fixtures.
- [ ] M4-12 Import/export i18n + error codes (BK-IMPORT-*). Guard: `govern errors`.

## M5 — Search (tantivy) `[be]` (M5-01…M5-10)

- [ ] M5-01 `search` engine crate: tantivy wrapper, 100% tantivy API (owner rule). Guard: scaffold + deps edge.
- [ ] M5-02 Persistent incremental index per profile (warm tier), write-through on every post via bus events. Guard: index-after-post test.
- [ ] M5-03 Query DSL (shared `query` helper) feeding tables + timeline filters. Guard: DSL parse/eval proptest.
- [ ] M5-04 Rebuild only on corruption or manual (ADR-0006); self-check detects corruption. Guard: corruption detection test.
- [ ] M5-05 Indexed fields: note, payee, category, tags, amount range, dates. Guard: search result tests.
- [ ] M5-06 Search UI: global search box (keyboard shortcut), results list, jump-to. Guard: ui wiring test.
- [ ] M5-07 Search perf budget registered (`search_query` already in perf-budgets) + bench. Guard: criterion bench + `govern perf`.
- [ ] M5-08 Index maintenance job (optimize/vacuum) as a job. Guard: job test.
- [ ] M5-09 Multi-profile index isolation. Guard: per-profile index dir test.
- [ ] M5-10 Search i18n + BK-SEARCH codes. Guard: `govern errors`.

---

## Standing policies while executing these steps (added 2026-11-24)

- RULE-REF-001 / RULE-UI-010 / RULE-DATA-005 (doc 04 §4.19): tracked build inputs only;
  assets by name via theme tokens; files split on growth.
- RULE-TEST-001: every step's guard test named in the step; `govern regressions` watches doc 10.
- RULE-SEAM-001: `govern seams` S1–S4 on every backend step; new engines register events in
  `data/events.toml` + `contracts::kinds` (govern events).
- Interconnection: new crates join the `govern deps` allowed map and the doc 03 direction
  line on the day they are scaffolded; wired into `app-services` before their UI lands.
