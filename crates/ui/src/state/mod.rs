// SPDX-License-Identifier: GPL-3.0-or-later
//! The app's global UI state (M3-E spine): the timeline scope (M3-55) and the central
//! filter set (M3-57), both held in gpui `Global`s so every timeline-aware surface
//! re-renders when they change (M3-56), and both persisted to the profile's `ui_state`
//! table through app-services (M3-59, RULE-STATE-001) so they survive restarts.
//!
//! Mutation only through the free functions in this module: they bump the global's
//! `revision` (screens compare it to detect change), persist, and `refresh_windows()`.
//! Encodings are versioned (`v1|…`) and corruption degrades to defaults, never panics.

use std::rc::Rc;

use bookkeepy_app_services::App as ServicesApp;
use bookkeepy_app_services::TxStatus;
use bookkeepy_app_services::api::queries::TxFilter;
use bookkeepy_app_services::api::ui_state;
use bookkeepy_core::EntityId;
use gpui_kit::{App, Global};
use jiff::civil::Date;
use jiff::tz::TimeZone;

use crate::widgets::organisms::timeline::{CompareMode, CompareScope, TimeScope, TimelineView};

/// The central filter set (M3-57): accounts / categories / tags / payees / statuses /
/// free text. Empty = "no restriction" on that dimension. Pure data — unit-tested.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Filters {
    /// Selected accounts.
    pub accounts: Vec<EntityId>,
    /// Selected categories.
    pub categories: Vec<EntityId>,
    /// Selected tags.
    pub tags: Vec<EntityId>,
    /// Selected payees.
    pub payees: Vec<EntityId>,
    /// Selected statuses.
    pub statuses: Vec<TxStatus>,
    /// Free-text search.
    pub text: String,
}

impl Filters {
    /// No restriction at all (the "clear" state, M3-59 affordance).
    pub fn is_empty(&self) -> bool {
        self.accounts.is_empty()
            && self.categories.is_empty()
            && self.tags.is_empty()
            && self.payees.is_empty()
            && self.statuses.is_empty()
            && self.text.trim().is_empty()
    }

    /// Toggle membership of `id` in `list`.
    fn toggle_id(list: &mut Vec<EntityId>, id: EntityId) {
        if let Some(i) = list.iter().position(|x| *x == id) {
            list.remove(i);
        } else {
            list.push(id);
        }
    }

    /// Toggle membership of `s` in `list`.
    fn toggle_in(list: &mut Vec<TxStatus>, s: TxStatus) {
        if let Some(i) = list.iter().position(|x| *x == s) {
            list.remove(i);
        } else {
            list.push(s);
        }
    }

    /// Toggle an account filter.
    pub fn toggle_account(&mut self, id: EntityId) {
        Self::toggle_id(&mut self.accounts, id);
    }

    /// Toggle a category filter.
    pub fn toggle_category(&mut self, id: EntityId) {
        Self::toggle_id(&mut self.categories, id);
    }

    /// Toggle a tag filter.
    pub fn toggle_tag(&mut self, id: EntityId) {
        Self::toggle_id(&mut self.tags, id);
    }

    /// Toggle a payee filter.
    pub fn toggle_payee(&mut self, id: EntityId) {
        Self::toggle_id(&mut self.payees, id);
    }

    /// Toggle a status filter.
    pub fn toggle_status(&mut self, s: TxStatus) {
        Self::toggle_in(&mut self.statuses, s);
    }

    /// Set the free-text search (trimmed; empty clears).
    pub fn set_text(&mut self, text: &str) {
        self.text = text.trim().to_string();
    }

    /// Clear everything (the M3-59 clear affordance).
    pub fn clear(&mut self) {
        *self = Filters::default();
    }

    /// Map onto the ledger read-model seam, with the timeline lane as the time range.
    pub fn to_tx_filter(
        &self,
        from: Option<jiff::Timestamp>,
        to: Option<jiff::Timestamp>,
    ) -> TxFilter {
        TxFilter {
            accounts: self.accounts.clone(),
            from_ts: from,
            to_ts: to,
            statuses: self.statuses.clone(),
            payees: self.payees.clone(),
            categories: self.categories.clone(),
            tags: self.tags.clone(),
            text: if self.text.is_empty() {
                None
            } else {
                Some(self.text.clone())
            },
        }
    }

    /// `v1|acc=…|cat=…|tag=…|pay=…|st=…|text=…` — `\` and `|` escaped inside values.
    pub fn encode(&self) -> String {
        fn esc(s: &str) -> String {
            s.replace('\\', "\\\\").replace('|', "\\p")
        }
        fn ids(list: &[EntityId]) -> String {
            list.iter()
                .map(|i| i.to_string())
                .collect::<Vec<_>>()
                .join(",")
        }
        let mut parts = vec!["v1".to_string()];
        if !self.accounts.is_empty() {
            parts.push(format!("acc={}", esc(&ids(&self.accounts))));
        }
        if !self.categories.is_empty() {
            parts.push(format!("cat={}", esc(&ids(&self.categories))));
        }
        if !self.tags.is_empty() {
            parts.push(format!("tag={}", esc(&ids(&self.tags))));
        }
        if !self.payees.is_empty() {
            parts.push(format!("pay={}", esc(&ids(&self.payees))));
        }
        if !self.statuses.is_empty() {
            parts.push(format!(
                "st={}",
                self.statuses
                    .iter()
                    .map(|s| s.as_str())
                    .collect::<Vec<_>>()
                    .join(",")
            ));
        }
        if !self.text.is_empty() {
            parts.push(format!("text={}", esc(&self.text)));
        }
        parts.join("|")
    }

    /// Parse [`Filters::encode`]; unknown/corrupt → default (never panics).
    pub fn decode(s: &str) -> Filters {
        fn unesc(s: &str) -> String {
            s.replace("\\p", "|").replace("\\\\", "\\")
        }
        let mut f = Filters::default();
        let mut parts = s.split('|');
        if parts.next() != Some("v1") {
            return f;
        }
        for part in parts {
            let Some((k, v)) = part.split_once('=') else {
                continue;
            };
            match k {
                "acc" => f.accounts = v.split(',').filter_map(|x| unesc(x).parse().ok()).collect(),
                "cat" => {
                    f.categories = v.split(',').filter_map(|x| unesc(x).parse().ok()).collect()
                }
                "tag" => f.tags = v.split(',').filter_map(|x| unesc(x).parse().ok()).collect(),
                "pay" => f.payees = v.split(',').filter_map(|x| unesc(x).parse().ok()).collect(),
                "st" => f.statuses = v.split(',').filter_map(parse_status).collect(),
                "text" => f.text = unesc(v),
                _ => {}
            }
        }
        f
    }
}

/// The global timeline scope state (M3-55): the single "what time is the app showing".
pub struct TimelineState {
    /// The current scope (pure engine from the timeline widget — RULE-TL-001).
    pub scope: TimeScope,
    /// Bumped on every mutation; screens compare to detect change (M3-56).
    pub revision: u64,
    services: Option<Rc<ServicesApp>>,
}

impl TimelineState {
    fn new(scope: TimeScope) -> Self {
        Self {
            scope,
            revision: 0,
            services: None,
        }
    }
}

impl Global for TimelineState {}

/// The global central filter state (M3-57).
pub struct FiltersState {
    /// The active filters.
    pub filters: Filters,
    /// Bumped on every mutation.
    pub revision: u64,
    services: Option<Rc<ServicesApp>>,
}

impl FiltersState {
    fn new(filters: Filters) -> Self {
        Self {
            filters,
            revision: 0,
            services: None,
        }
    }
}

impl Global for FiltersState {}

/// The profile timezone: the `timezone` setting (SSOT defaults in
/// `data/settings-defaults.toml`), empty = UTC (RULE-TIME-001; system-tz resolution is
/// an app-layer concern — the ui layer stays deterministic).
fn profile_tz(services: &ServicesApp) -> TimeZone {
    let default = bookkeepy_primary_data::settings::default_value("timezone").unwrap_or_default();
    let name = ui_state::settings_resolve(services.db(), "timezone", &default)
        .ok()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "UTC".to_string());
    TimeZone::get(&name).unwrap_or(TimeZone::UTC)
}

/// Today in the profile tz as a civil date.
fn today_in(tz: &TimeZone) -> Date {
    jiff::Timestamp::now().to_zoned_datetime(tz.clone()).date()
}

/// Initialize both globals for a session: load persisted scope/filters from `ui_state`
/// (corrupt/missing → defaults), attach the services handle for future persistence.
/// Call once when the shell enters (M3-55/M3-59).
pub fn init(cx: &mut App, services: Rc<ServicesApp>) {
    let tz = profile_tz(&services);
    let scope = ui_state::ui_get(services.db(), ui_state::keys::TIMELINE_SCOPE)
        .ok()
        .flatten()
        .and_then(|s| decode_scope(&s))
        .unwrap_or_else(|| TimeScope::new(today_in(&tz), tz));
    let filters = ui_state::ui_get(services.db(), ui_state::keys::FILTERS)
        .ok()
        .flatten()
        .map(|s| Filters::decode(&s))
        .unwrap_or_default();
    let mut tl = TimelineState::new(scope);
    tl.services = Some(services.clone());
    let mut fs = FiltersState::new(filters);
    fs.services = Some(services);
    cx.set_global(tl);
    cx.set_global(fs);
}

/// Persist the timeline scope to `ui_state` (best-effort; a failure degrades to
/// session-only state, surfaced nowhere — it is not user data).
fn persist_scope(cx: &mut App) {
    let (encoded, services) = {
        let g = cx.global::<TimelineState>();
        (encode_scope(&g.scope), g.services.clone())
    };
    if let Some(s) = services {
        let _ = ui_state::ui_set(s.db(), ui_state::keys::TIMELINE_SCOPE, &encoded);
    }
}

/// Persist the filters to `ui_state` (best-effort, same policy as the scope).
fn persist_filters(cx: &mut App) {
    let (encoded, services) = {
        let g = cx.global::<FiltersState>();
        (g.filters.encode(), g.services.clone())
    };
    if let Some(s) = services {
        let _ = ui_state::ui_set(s.db(), ui_state::keys::FILTERS, &encoded);
    }
}

/// Replace the scope (M3-55): bumps revision, persists, refreshes all windows (M3-56).
pub fn set_scope(cx: &mut App, scope: TimeScope) {
    let g = cx.global_mut::<TimelineState>();
    g.scope = scope;
    g.revision += 1;
    persist_scope(cx);
    cx.refresh_windows();
}

/// Shift the focus by `delta` units of the current view (prev/next chevrons).
pub fn shift(cx: &mut App, delta: i32) {
    let next = cx.global::<TimelineState>().scope.shifted(delta);
    set_scope(cx, next);
}

/// Change the granularity (segmented control).
pub fn set_view(cx: &mut App, view: TimelineView) {
    let next = cx.global::<TimelineState>().scope.with_view(view);
    set_scope(cx, next);
}

/// Toggle compare mode on/off (M3-58 seam): on → compare lane focused one year back.
pub fn toggle_compare(cx: &mut App, mode: CompareMode) {
    let cur = cx.global::<TimelineState>().scope.clone();
    let next = if cur.compare.is_some() {
        cur.with_compare(None)
    } else {
        let focus = cur.focus.saturating_add(jiff::Span::new().years(-1));
        cur.with_compare(Some(CompareScope { mode, focus }))
    };
    set_scope(cx, next);
}

/// Toggle one filter dimension (M3-57): bumps revision, persists, refreshes (M3-56).
pub fn toggle_filter(cx: &mut App, f: impl FnOnce(&mut Filters)) {
    {
        let g = cx.global_mut::<FiltersState>();
        f(&mut g.filters);
        g.revision += 1;
    }
    persist_filters(cx);
    cx.refresh_windows();
}

/// Clear all filters (M3-59 clear affordance).
pub fn clear_filters(cx: &mut App) {
    toggle_filter(cx, |f| f.clear());
}

/// `v1|view=month|focus=2026-10-19|future=1|tz=Europe/Bucharest[|cmp=period-vs-period@2025-10-01]`.
pub fn encode_scope(scope: &TimeScope) -> String {
    let mut parts = vec![
        "v1".to_string(),
        format!("view={}", scope.view.id()),
        format!("focus={}", scope.focus),
        format!("future={}", u8::from(scope.include_future)),
        format!("tz={}", scope.tz.iana_name().unwrap_or("UTC")),
    ];
    if let Some(c) = &scope.compare {
        parts.push(format!("cmp={}@{}", c.mode.id(), c.focus));
    }
    parts.join("|")
}

/// Parse [`encode_scope`]; corrupt → `None` (caller falls back to default scope).
pub fn decode_scope(s: &str) -> Option<TimeScope> {
    let mut parts = s.split('|');
    if parts.next() != Some("v1") {
        return None;
    }
    let mut view = None;
    let mut focus = None;
    let mut future = true;
    let mut tz = TimeZone::UTC;
    let mut cmp = None;
    for part in parts {
        let (k, v) = part.split_once('=')?;
        match k {
            "view" => view = TimelineView::from_variant_id(v),
            "focus" => focus = v.parse().ok(),
            "future" => future = v != "0",
            "tz" => tz = TimeZone::get(v).unwrap_or(TimeZone::UTC),
            "cmp" => {
                let (m, f) = v.split_once('@')?;
                cmp = Some(CompareScope {
                    mode: CompareMode::from_variant_id(m)?,
                    focus: f.parse().ok()?,
                });
            }
            _ => {}
        }
    }
    Some(TimeScope {
        view: view?,
        focus: focus?,
        include_future: future,
        compare: cmp,
        tz,
    })
}

// Parse the ledger's `TxStatus` wire format (`as_str`) back — the SSOT stays in the
// ledger; this is a pure inverse used by the filter decoder.
fn parse_status(s: &str) -> Option<TxStatus> {
    match s {
        "pending" => Some(TxStatus::Pending),
        "cleared" => Some(TxStatus::Cleared),
        "reconciled" => Some(TxStatus::Reconciled),
        "voided" => Some(TxStatus::Voided),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scope() -> TimeScope {
        TimeScope::new(
            Date::new(2026, 10, 19).unwrap(),
            TimeZone::get("Europe/Bucharest").unwrap(),
        )
    }

    #[test]
    fn scope_encode_decode_round_trip() {
        let s = scope().with_view(TimelineView::Week);
        let back = decode_scope(&encode_scope(&s)).expect("decodes");
        assert_eq!(back, s);

        let s = s.with_compare(Some(CompareScope {
            mode: CompareMode::PeriodVsPeriod,
            focus: Date::new(2025, 10, 1).unwrap(),
        }));
        let back = decode_scope(&encode_scope(&s)).expect("decodes");
        assert_eq!(back, s);
    }

    #[test]
    fn scope_decode_corrupt_returns_none() {
        assert!(decode_scope("v1|view=month").is_none());
        assert!(decode_scope("v2|view=month|focus=2026-10-19").is_none());
        assert!(decode_scope("v1|view=nope|focus=2026-10-19").is_none());
        assert!(decode_scope("garbage").is_none());
    }

    #[test]
    fn filters_round_trip_with_escapes() {
        let mut f = Filters::default();
        f.toggle_account(EntityId::new());
        f.toggle_status(TxStatus::Cleared);
        f.toggle_status(TxStatus::Pending);
        f.set_text("coffee | tea \\ out");
        let back = Filters::decode(&f.encode());
        assert_eq!(back, f);
    }

    #[test]
    fn filters_decode_corrupt_is_empty() {
        assert_eq!(Filters::decode("v2|acc=x"), Filters::default());
        assert!(Filters::decode("v1|acc=not-a-uuid").is_empty());
    }

    #[test]
    fn filters_toggle_and_clear() {
        let mut f = Filters::default();
        assert!(f.is_empty());
        let a = EntityId::new();
        f.toggle_account(a);
        f.toggle_account(a);
        assert!(f.is_empty(), "double toggle = off");
        f.set_text("  ");
        assert!(f.is_empty(), "blank text = empty");
        f.set_text("rent");
        assert!(!f.is_empty());
        f.clear();
        assert!(f.is_empty());
    }

    #[test]
    fn filters_map_to_tx_filter_with_range() {
        let mut f = Filters::default();
        f.toggle_status(TxStatus::Voided);
        f.set_text("x");
        let from: jiff::Timestamp = "2026-10-01T00:00:00Z".parse().unwrap();
        let to: jiff::Timestamp = "2026-11-01T00:00:00Z".parse().unwrap();
        let t = f.to_tx_filter(Some(from), Some(to));
        assert_eq!(t.statuses, vec![TxStatus::Voided]);
        assert_eq!(t.text.as_deref(), Some("x"));
        assert_eq!(t.from_ts, Some(from));
        assert_eq!(t.to_ts, Some(to));
        let t = Filters::default().to_tx_filter(None, None);
        assert!(t.text.is_none() && t.from_ts.is_none() && t.statuses.is_empty());
    }
}
