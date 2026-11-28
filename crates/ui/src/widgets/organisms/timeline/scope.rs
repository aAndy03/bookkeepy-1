// SPDX-License-Identifier: GPL-3.0-or-later
//! The pure time-scope engine behind the `timeline` widget (RULE-TL-001, ADR-0019,
//! F19). No gpui types here — every computation is DST-safe via jiff civil dates in
//! the profile timezone (RULE-TIME-001: instants are UTC `Timestamp`s; the tz is only
//! used to define the local day/period boundaries). Guarded by the tests at the bottom
//! (DST spring-forward / fall-back, month-length clamping, trimester math).

use jiff::civil::Date;
use jiff::tz::TimeZone;
use jiff::{Span, Timestamp};

/// One timeline granularity (F19). The `id()` values are the SSOT variant ids of the
/// `timeline` capability trait (`capabilities::REGISTERED_VARIANTS`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimelineView {
    /// A single local day.
    Day,
    /// An ISO week, Monday…Sunday.
    Week,
    /// A calendar month.
    Month,
    /// A calendar trimester (Jan–Mar, Apr–Jun, Jul–Sep, Oct–Dec).
    Trimester,
    /// A calendar year.
    Year,
}

impl TimelineView {
    /// All views, in segmented-control order.
    pub const ALL: [TimelineView; 5] = [
        TimelineView::Day,
        TimelineView::Week,
        TimelineView::Month,
        TimelineView::Trimester,
        TimelineView::Year,
    ];

    /// The trait-variant id (SSOT with `REGISTERED_VARIANTS`).
    pub fn id(self) -> &'static str {
        match self {
            TimelineView::Day => "day",
            TimelineView::Week => "week",
            TimelineView::Month => "month",
            TimelineView::Trimester => "trimester",
            TimelineView::Year => "year",
        }
    }

    /// Resolve a trait-variant id back to a view.
    pub fn from_variant_id(id: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|v| v.id() == id)
    }
}

/// Compare-mode variant (F19): the `compare` trait's SSOT variant ids.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompareMode {
    /// Compare a day against a period.
    DayVsPeriod,
    /// Compare a period against another period.
    PeriodVsPeriod,
}

impl CompareMode {
    /// The trait-variant id (SSOT with `REGISTERED_VARIANTS`).
    pub fn id(self) -> &'static str {
        match self {
            CompareMode::DayVsPeriod => "day-vs-period",
            CompareMode::PeriodVsPeriod => "period-vs-period",
        }
    }

    /// Resolve a trait-variant id back to a mode.
    pub fn from_variant_id(id: &str) -> Option<Self> {
        match id {
            "day-vs-period" => Some(CompareMode::DayVsPeriod),
            "period-vs-period" => Some(CompareMode::PeriodVsPeriod),
            _ => None,
        }
    }
}

/// The second (compare) scope: its own focus; the granularity follows the mode.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompareScope {
    /// Compare-mode variant.
    pub mode: CompareMode,
    /// The focus of the compare lane (a day for `DayVsPeriod`, a period focus otherwise).
    pub focus: Date,
}

/// The single source of truth for "what time the app is showing" (RULE-TL-001):
/// one view granularity + one focus date, an optional compare scope, and the
/// include-future toggle. Persisted in `ui_state` by the app shell; the widget here
/// only renders a snapshot and reports changes through `on_change`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimeScope {
    /// Active granularity.
    pub view: TimelineView,
    /// The focused day (the period containing it is what the view shows).
    pub focus: Date,
    /// Whether future-dated (forecast/scheduled) items are included.
    pub include_future: bool,
    /// Optional compare lane (the `compare` trait being on).
    pub compare: Option<CompareScope>,
    /// Profile timezone defining local period boundaries (never stored as local time).
    pub tz: TimeZone,
}

impl TimeScope {
    /// A scope for `focus` in `tz`, month view, no compare.
    pub fn new(focus: Date, tz: TimeZone) -> Self {
        Self {
            view: TimelineView::Month,
            focus,
            include_future: true,
            compare: None,
            tz,
        }
    }

    /// The main lane's [start, end) instants (UTC), DST-safe.
    pub fn range(&self) -> (Timestamp, Timestamp) {
        let (s, e) = bounds(self.view, self.focus);
        (start_ts(s, &self.tz), start_ts(e, &self.tz))
    }

    /// The compare lane's [start, end) instants, if compare mode is on.
    pub fn compare_range(&self) -> Option<(Timestamp, Timestamp)> {
        let c = self.compare.as_ref()?;
        let (s, e) = match c.mode {
            CompareMode::DayVsPeriod => bounds(TimelineView::Day, c.focus),
            CompareMode::PeriodVsPeriod => bounds(self.view, c.focus),
        };
        Some((start_ts(s, &self.tz), start_ts(e, &self.tz)))
    }

    /// A copy with the focus shifted by `delta` units of the current view
    /// (clamped: Jan 31 + 1 month = Feb 28).
    pub fn shifted(&self, delta: i32) -> Self {
        let span = match self.view {
            TimelineView::Day => Span::new().days(delta as i64),
            TimelineView::Week => Span::new().weeks(delta as i64),
            TimelineView::Month => Span::new().months(delta as i64),
            TimelineView::Trimester => Span::new().months(3 * delta as i64),
            TimelineView::Year => Span::new().years(delta as i64),
        };
        let mut s = self.clone();
        s.focus = self.focus.saturating_add(span);
        s
    }

    /// A copy with another view (focus kept; the shown period changes accordingly).
    pub fn with_view(&self, view: TimelineView) -> Self {
        let mut s = self.clone();
        s.view = view;
        s
    }

    /// A copy with compare mode set/cleared.
    pub fn with_compare(&self, compare: Option<CompareScope>) -> Self {
        let mut s = self.clone();
        s.compare = compare;
        s
    }
}

/// Local [start, end) civil dates of the period `view`+`focus` denotes.
fn bounds(view: TimelineView, focus: Date) -> (Date, Date) {
    match view {
        TimelineView::Day => (focus, focus.saturating_add(Span::new().days(1))),
        TimelineView::Week => {
            let ws = week_start(focus);
            (ws, ws.saturating_add(Span::new().weeks(1)))
        }
        TimelineView::Month => {
            let s = first_of_month(focus);
            (s, add_months(s, 1))
        }
        TimelineView::Trimester => {
            let q = (focus.month() - 1) / 3; // 0-based trimester
            let s = Date::new(focus.year(), q * 3 + 1, 1)
                .unwrap_or_else(|_| unreachable!("first of trimester is a valid date"));
            (s, add_months(s, 3))
        }
        TimelineView::Year => (
            Date::new(focus.year(), 1, 1).unwrap_or_else(|_| unreachable!("Jan 1 is a valid date")),
            Date::new(focus.year() + 1, 1, 1)
                .unwrap_or_else(|_| unreachable!("next Jan 1 is a valid date")),
        ),
    }
}

/// Local midnight of `d` in `tz` as a UTC instant (RULE-TIME-001). Falls back to UTC
/// if the tz name is unavailable (system tz without IANA name) — never panics.
fn start_ts(d: Date, tz: &TimeZone) -> Timestamp {
    let name = tz.iana_name().unwrap_or("UTC");
    d.in_tz(name).map(|z| z.timestamp()).unwrap_or_default()
}

/// Monday of the ISO week containing `d`.
fn week_start(d: Date) -> Date {
    let monday_one = d.weekday().to_monday_one_offset(); // 1 = Monday … 7 = Sunday
    d.saturating_add(Span::new().days(-(monday_one as i64 - 1)))
}

/// First day of `d`'s month.
fn first_of_month(d: Date) -> Date {
    Date::new(d.year(), d.month(), 1)
        .unwrap_or_else(|_| unreachable!("first of month is a valid date"))
}

/// First of the month `n` months after `d` (always day 1, so no clamping needed).
fn add_months(d: Date, n: i32) -> Date {
    let total = d.year() as i32 * 12 + (d.month() as i32 - 1) + n;
    let y = total.div_euclid(12) as i16;
    let m = (total.rem_euclid(12) + 1) as i8;
    Date::new(y, m, 1).unwrap_or_else(|_| unreachable!("first of month is a valid date"))
}

/// A short human label of the main lane, e.g. `29 Mar 2026`, `23–29 Mar 2026`,
/// `Mar 2026`, `Q1 2026`, `2026` (English month abbreviations; localized labels are
/// an M4 concern — the label engine is the SSOT here).
pub fn range_label(scope: &TimeScope) -> String {
    let (s, e) = bounds(scope.view, scope.focus);
    let name = scope.tz.iana_name().unwrap_or("UTC");
    let sz = s.in_tz(name).unwrap_or_else(|_| {
        s.in_tz("UTC")
            .unwrap_or_else(|_| unreachable!("UTC always resolves"))
    });
    let ez = e
        .saturating_add(Span::new().days(-1))
        .in_tz(name)
        .unwrap_or_else(|_| {
            e.in_tz("UTC")
                .unwrap_or_else(|_| unreachable!("UTC always resolves"))
        });
    match scope.view {
        TimelineView::Day => sz.strftime("%d %b %Y").to_string(),
        TimelineView::Week => format!("{} – {}", sz.strftime("%d %b"), ez.strftime("%d %b %Y")),
        TimelineView::Month => sz.strftime("%b %Y").to_string(),
        TimelineView::Trimester => format!("Q{} {}", (s.month() - 1) / 3 + 1, s.year()),
        TimelineView::Year => format!("{}", s.year()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::SignedDuration;

    fn bucharest() -> TimeZone {
        TimeZone::get("Europe/Bucharest")
            .unwrap_or_else(|_| unreachable!("tzdb ships Europe/Bucharest"))
    }

    fn day(y: i16, m: i8, d: i8) -> Date {
        Date::new(y, m, d).unwrap_or_else(|_| unreachable!("valid test date"))
    }

    #[test]
    fn day_range_is_24h_normally() {
        let tz = bucharest();
        let s = TimeScope::new(day(2026, 6, 10), tz.clone()).with_view(TimelineView::Day);
        let (a, b) = s.range();
        assert_eq!(b - a, SignedDuration::from_hours(24));
        let _ = tz;
    }

    #[test]
    fn day_range_across_spring_forward_is_23h() {
        // Europe/Bucharest springs forward on 2026-03-29 (03:00 → 04:00).
        let s = TimeScope::new(day(2026, 3, 29), bucharest()).with_view(TimelineView::Day);
        let (a, b) = s.range();
        assert_eq!(b - a, SignedDuration::from_hours(23));
    }

    #[test]
    fn day_range_across_fall_back_is_25h() {
        // Europe/Bucharest falls back on 2026-10-25 (04:00 → 03:00).
        let s = TimeScope::new(day(2026, 10, 25), bucharest()).with_view(TimelineView::Day);
        let (a, b) = s.range();
        assert_eq!(b - a, SignedDuration::from_hours(25));
    }

    #[test]
    fn week_range_spans_monday_to_monday_and_handles_dst() {
        // Week of Mon 2026-03-23 contains the spring forward → 167 h, not 168.
        let s = TimeScope::new(day(2026, 3, 25), bucharest()).with_view(TimelineView::Week);
        let (a, b) = s.range();
        assert_eq!(b - a, SignedDuration::from_hours(167));
        // 2026-03-25 is a Wednesday; the week starts Monday 2026-03-23 local.
        let tz = bucharest();
        let start = start_ts(day(2026, 3, 23), &tz);
        assert_eq!(a, start);
    }

    #[test]
    fn month_range_covers_the_whole_month() {
        // March 2026 has 31 days and loses one hour to DST → 31*24 − 1.
        let s = TimeScope::new(day(2026, 3, 15), bucharest()).with_view(TimelineView::Month);
        let (a, b) = s.range();
        assert_eq!(b - a, SignedDuration::from_hours(31 * 24 - 1));
    }

    #[test]
    fn trimester_bounds_are_calendar_quarters() {
        let tz = bucharest();
        for (focus, q) in [
            (day(2026, 1, 1), 1),
            (day(2026, 3, 31), 1),
            (day(2026, 4, 1), 2),
            (day(2026, 7, 4), 3),
            (day(2026, 12, 31), 4),
        ] {
            let s = TimeScope::new(focus, tz.clone()).with_view(TimelineView::Trimester);
            let (a, _b) = s.range();
            let start = start_ts(day(2026, (q - 1) * 3 + 1, 1), &tz);
            assert_eq!(a, start, "Q{q} must start at its first day");
        }
    }

    #[test]
    fn shift_clamps_month_overflow() {
        let tz = TimeZone::UTC;
        let s = TimeScope::new(day(2026, 1, 31), tz).with_view(TimelineView::Month);
        assert_eq!(s.shifted(1).focus, day(2026, 2, 28));
        assert_eq!(s.shifted(-1).focus, day(2025, 12, 31));
    }

    #[test]
    fn shift_year_clamps_leap_day() {
        let s = TimeScope::new(day(2024, 2, 29), TimeZone::UTC).with_view(TimelineView::Year);
        assert_eq!(s.shifted(1).focus, day(2025, 2, 28));
    }

    #[test]
    fn compare_ranges_follow_the_mode() {
        let tz = bucharest();
        let mut s = TimeScope::new(day(2026, 10, 19), tz.clone()).with_view(TimelineView::Month);
        assert!(s.compare_range().is_none());
        s = s.with_compare(Some(CompareScope {
            mode: CompareMode::PeriodVsPeriod,
            focus: day(2025, 10, 1),
        }));
        let (a, b) = s.compare_range().expect("compare range present");
        // October 2025 has 31 days → 31*24 h (no DST inside October 2025 after the 25th? fall-back is in the month → 31*24+1).
        assert_eq!(b - a, SignedDuration::from_hours(31 * 24 + 1));
        s = s
            .with_view(TimelineView::Day)
            .with_compare(Some(CompareScope {
                mode: CompareMode::DayVsPeriod,
                focus: day(2026, 3, 29),
            }));
        let (a, b) = s.compare_range().expect("day-vs-period compare range");
        assert_eq!(b - a, SignedDuration::from_hours(23));
    }

    #[test]
    fn variant_ids_match_the_registered_ssot() {
        // The ids here must be exactly the `timeline`/`compare` variants registered in
        // capabilities::REGISTERED_VARIANTS (govern ui checks the registry side).
        for v in TimelineView::ALL {
            assert_eq!(TimelineView::from_variant_id(v.id()), Some(v));
        }
        assert_eq!(
            CompareMode::from_variant_id("day-vs-period"),
            Some(CompareMode::DayVsPeriod)
        );
        assert_eq!(
            CompareMode::from_variant_id("period-vs-period"),
            Some(CompareMode::PeriodVsPeriod)
        );
        assert_eq!(TimelineView::from_variant_id("nope"), None);
    }

    #[test]
    fn labels_render_per_view() {
        let tz = TimeZone::UTC;
        let s = TimeScope::new(day(2026, 3, 29), tz.clone()).with_view(TimelineView::Day);
        assert_eq!(range_label(&s), "29 Mar 2026");
        let s = s.with_view(TimelineView::Month);
        assert_eq!(range_label(&s), "Mar 2026");
        let s = s.with_view(TimelineView::Trimester);
        assert_eq!(range_label(&s), "Q1 2026");
        let s = s.with_view(TimelineView::Year);
        assert_eq!(range_label(&s), "2026");
    }
}
