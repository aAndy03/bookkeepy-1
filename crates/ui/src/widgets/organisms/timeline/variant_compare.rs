// SPDX-License-Identifier: GPL-3.0-or-later
//! The `compare` capability variant of the `timeline` organism (M3-21, F19 compare
//! mode): the second lane rendered under the main one — `A · <main> vs B · <compare>`
//! with the design-language lane colors (A = accent orange, B = info cyan, ghosted),
//! per the timeline spike. The compare mode itself is the `compare` trait's variant
//! (day-vs-period / period-vs-period), selected only through the traits manager.

use gpui_kit::base::h_flex;
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::{App, ParentElement as _, SharedString, Styled as _, div, px};

use super::scope::{CompareMode, TimeScope, TimelineView, range_label};
use super::source::Timeline;
use crate::traits::{TraitSet, ids};

impl Timeline {
    /// Toggle the `compare` capability trait on: the compare lane renders (F19).
    /// The toggle goes through the traits manager (RULE-UI-012), never a direct write.
    pub fn compare(mut self) -> Self {
        self.traits_mut().enable(ids::COMPARE);
        self
    }
}

/// Render the compare lane for `scope` (only called when the `compare` trait is on).
pub fn compare_lane(scope: &TimeScope, traits: &TraitSet, cx: &App) -> gpui_kit::Div {
    let accent = cx.theme().accent;
    let info = cx.theme().info;
    let muted = cx.theme().muted_foreground;

    let mode = traits
        .variant_of(ids::COMPARE)
        .and_then(CompareMode::from_variant_id)
        .unwrap_or(CompareMode::PeriodVsPeriod);

    // The compare lane's own label: day-vs-period compares a day; period-vs-period
    // compares another period at the main view's granularity.
    let compare_label = scope.compare.as_ref().map(|c| {
        let lane_view = match c.mode {
            CompareMode::DayVsPeriod => TimelineView::Day,
            CompareMode::PeriodVsPeriod => scope.view,
        };
        let mut lane = scope.clone();
        lane.view = lane_view;
        lane.focus = c.focus;
        lane.compare = None;
        range_label(&lane)
    });

    let main = range_label(scope);
    h_flex()
        .items_center()
        .gap_2()
        .text_size(px(12.))
        .child(dot(accent))
        .child(SharedString::from(format!("A · {main}")))
        .child(div().text_color(muted).child("vs"))
        .child(dot(info))
        .child(
            div()
                .text_color(info)
                .child(SharedString::from(compare_label.unwrap_or_default())),
        )
        .child(div().text_color(muted).child(mode.id()))
}

/// A small lane-color dot (design language: colored label pill marker).
fn dot(color: gpui_kit::Hsla) -> gpui_kit::Div {
    div().w(px(8.)).h(px(8.)).rounded_full().bg(color)
}
