// SPDX-License-Identifier: GPL-3.0-or-later
//! The SSOT `Timeline` organism (M3-21, F19, RULE-TL-001, ADR-0019): a toolbar that
//! renders the global time scope — segmented view switcher (day/week/month/trimester/
//! year), prev/next stepping, the focused-period label, and (with the `compare`
//! capability trait, `variant_compare.rs`) the compare lane. The widget owns NO time
//! state of its own beyond the snapshot it is given: every interaction is reported
//! through `on_change` and the app shell owns the single `TimeScope`.

use std::rc::Rc;

use gpui_kit::base::{h_flex, v_flex};
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::component::Sizable as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::{App, IntoElement, ParentElement as _, RenderOnce, Styled as _, Window, div, px};

use super::scope::{TimeScope, TimelineView, range_label};
use super::{variant_compare, variant_timeline};
use crate::traits::{TraitSet, ids};

/// Scope-change callback: the app shell applies the new scope (RULE-TL-001).
pub type ScopeHandler = Rc<dyn Fn(&TimeScope, &mut Window, &mut App)>;

/// The timeline organism: view switcher + stepping + focus label (+ compare lane).
#[derive(IntoElement)]
pub struct Timeline {
    scope: TimeScope,
    /// Capability-trait state, managed ONLY by the traits manager (RULE-UI-012).
    traits: TraitSet,
    on_change: Option<ScopeHandler>,
}

impl Timeline {
    /// A timeline rendering `scope` (plain, no traits yet).
    pub fn new(scope: TimeScope) -> Self {
        Self {
            scope,
            traits: TraitSet::EMPTY,
            on_change: None,
        }
    }

    /// The traits-manager endpoint (RULE-UI-012) — the ONLY mutation seam.
    pub(crate) fn traits_mut(&mut self) -> &mut TraitSet {
        &mut self.traits
    }

    /// Apply a whole trait set (manager-mediated, RULE-UI-012).
    pub fn with_traits(mut self, traits: &TraitSet) -> Self {
        *self.traits_mut() = *traits;
        self
    }

    /// Render under a new scope snapshot (the shell pushes updates down).
    pub fn with_scope(mut self, scope: &TimeScope) -> Self {
        self.scope = scope.clone();
        self
    }

    /// Report scope-change requests (segment click / prev / next).
    pub fn on_change(mut self, f: impl Fn(&TimeScope, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    /// The view the current trait variant selects (default: the trait's first variant).
    fn view(&self) -> TimelineView {
        self.traits
            .variant_of(ids::TIMELINE)
            .and_then(TimelineView::from_variant_id)
            .unwrap_or(TimelineView::Day)
    }
}

impl RenderOnce for Timeline {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let view = self.view();
        let shown = self.scope.with_view(view);
        let compare_on = self.traits.has(ids::COMPARE);

        // Segmented view switcher (the `timeline` trait variant, variant_timeline.rs).
        let segments = variant_timeline::view_switcher(&self.scope, view, &self.on_change, cx);

        // Prev / next stepping (design language: chevrons step one unit of the view).
        let mut bar = h_flex().items_center().gap_2().w_full();
        for (id, delta) in [("tl-prev", -1), ("tl-next", 1)] {
            let on_change = self.on_change.clone();
            let base = self.scope.clone();
            bar = bar.child(
                Button::new(id)
                    .label(if delta < 0 { "‹" } else { "›" })
                    .ghost()
                    .small()
                    .on_click(move |_ev, window, cx| {
                        let next = base.shifted(delta);
                        if let Some(f) = &on_change {
                            f(&next, window, cx);
                        }
                    }),
            );
        }
        bar = bar.child(segments).child(
            div()
                .text_size(px(13.))
                .text_color(cx.theme().muted_foreground)
                .child(range_label(&shown)),
        );

        let mut body = v_flex().gap_2().w_full().child(bar);
        if compare_on {
            body = body.child(variant_compare::compare_lane(&self.scope, &self.traits, cx));
        }
        body
    }
}
