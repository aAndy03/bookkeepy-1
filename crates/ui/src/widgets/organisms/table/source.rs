// SPDX-License-Identifier: GPL-3.0-or-later
//! The SSOT `Table` organism (M3-20): a simple rows table. With the `selectable`
//! capability trait (toggled in `variant_selectable.rs` via the traits manager) each
//! row gains a checkbox and a bulk action bar appears; selection state is the caller's
//! `SelectionSet` snapshot, and toggles are reported through `on_toggle`.

use std::rc::Rc;

use gpui_kit::base::{h_flex, v_flex};
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::{
    App, IntoElement, ParentElement as _, RenderOnce, SharedString, Styled as _, Window, px,
};

use super::selection::SelectionSet;
use crate::traits::{TraitSet, ids};

/// Row-toggle callback (selectable trait): (row index, requested checked, window, app).
pub type ToggleHandler = Rc<dyn Fn(usize, bool, &mut Window, &mut App)>;

/// One row: a label (the cell content is the caller's; the widget owns the row chrome).
pub struct TableRow {
    /// Row label rendered in the row.
    pub label: SharedString,
}

/// The table organism: header + rows, optionally selectable (F20).
#[derive(IntoElement)]
pub struct Table {
    rows: Vec<TableRow>,
    selection: SelectionSet,
    on_toggle: Option<ToggleHandler>,
    /// Capability-trait state, managed ONLY by the traits manager (RULE-UI-012).
    traits: TraitSet,
}

impl Table {
    /// A table over `rows` (plain, non-selectable look).
    pub fn new(rows: Vec<TableRow>) -> Self {
        Self {
            rows,
            selection: SelectionSet::new(),
            on_toggle: None,
            traits: TraitSet::EMPTY,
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

    /// Provide the caller-owned selection snapshot (selectable rendering reads it).
    pub fn with_selection(mut self, selection: &SelectionSet) -> Self {
        self.selection = selection.clone();
        self
    }

    /// Report row-toggle requests (selectable trait).
    pub fn on_toggle(mut self, f: impl Fn(usize, bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_toggle = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Table {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let selectable = self.traits.has(ids::SELECTABLE);
        let mut body = v_flex().gap_1().w_full();
        if selectable {
            // Bulk action bar (F20): selection count + select-all state.
            let count = self.selection.len();
            body = body.child(
                h_flex()
                    .items_center()
                    .gap_2()
                    .text_size(px(12.))
                    .text_color(cx.theme().muted_foreground)
                    .child(SharedString::from(format!("{count} selected"))),
            );
        }
        for (i, row) in self.rows.into_iter().enumerate() {
            let mut r = h_flex().items_center().gap_2().w_full().child(row.label);
            if selectable {
                let checked = self.selection.contains(i);
                let mut cb = Checkbox::new(format!("row-{i}")).checked(checked);
                if let Some(on_toggle) = &self.on_toggle {
                    let on_toggle = on_toggle.clone();
                    cb = cb.on_click(move |new_checked: &bool, window, cx| {
                        on_toggle(i, *new_checked, window, cx);
                    });
                }
                r = r.child(cb);
            }
            body = body.child(r);
        }
        body
    }
}
