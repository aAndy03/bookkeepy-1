// SPDX-License-Identifier: GPL-3.0-or-later
//! The `timeline` capability variant of the `timeline` organism (M3-21, F19): the
//! segmented day/week/month/trimester/year view switcher (active segment = raised
//! accent pill, per the timeline spike). The toggle goes through the traits manager
//! (RULE-UI-012), never a direct write.

use gpui_kit::base::h_flex;
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::component::Sizable as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::{App, ParentElement as _, SharedString, Styled as _, div, px};

use super::scope::{TimeScope, TimelineView};
use super::source::{ScopeHandler, Timeline};
use crate::i18n;
use crate::traits::ids;

impl Timeline {
    /// Toggle the `timeline` capability trait on (timeline-aware rendering, RULE-TL-001).
    pub fn timeline(mut self) -> Self {
        self.traits_mut().enable(ids::TIMELINE);
        self
    }
}

/// The segmented view switcher: one segment per `TimelineView`, the active one raised.
/// Clicks report a scope with the new view through `on_change` (the shell owns state).
pub fn view_switcher(
    scope: &TimeScope,
    view: TimelineView,
    on_change: &Option<ScopeHandler>,
    cx: &mut App,
) -> gpui_kit::Div {
    let accent = cx.theme().accent;
    let mut segments = h_flex().items_center().gap_1();
    for v in TimelineView::ALL {
        let label: SharedString = match v {
            TimelineView::Day => i18n::tr(cx, "time.view.day").into(),
            TimelineView::Week => i18n::tr(cx, "time.view.week").into(),
            TimelineView::Month => i18n::tr(cx, "time.view.month").into(),
            TimelineView::Trimester => i18n::tr(cx, "time.view.trimester").into(),
            TimelineView::Year => i18n::tr(cx, "time.view.year").into(),
        };
        if v == view {
            segments = segments.child(
                div()
                    .px_3()
                    .py_1()
                    .rounded(px(13.))
                    .bg(accent)
                    .text_size(px(12.))
                    .child(label),
            );
        } else {
            let on_change = on_change.clone();
            let base = scope.clone();
            segments = segments.child(
                Button::new(format!("tl-view-{}", v.id()))
                    .label(label)
                    .ghost()
                    .small()
                    .on_click(move |_ev, window, cx| {
                        let next = base.with_view(v);
                        if let Some(f) = &on_change {
                            f(&next, window, cx);
                        }
                    }),
            );
        }
    }
    segments
}
