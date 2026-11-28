// SPDX-License-Identifier: GPL-3.0-or-later
//! The SSOT `ContextMenu` atom (M3-22, F21): the shared context-menu surface with the
//! `menu` capability (variant `context` in `variant_context.rs`). Entries come from
//! the shared action registry, localized per entity kind by the caller; the widget
//! renders a state snapshot (`menu::MenuState`) and reports selections via `on_select`.
//! Open triggers (right-click / long-press / menu key) are the caller's concern — the
//! same widget serves all three. All chrome is token-driven (M3-13).

use std::rc::Rc;

use gpui_kit::base::v_flex;
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::{
    App, IntoElement, ParentElement as _, RenderOnce, StatefulInteractiveElement as _, Styled as _,
    Window, div, px,
};

use super::menu::{MenuEntry, MenuState};
use super::variant_context;
use crate::traits::{TraitSet, ids};

/// Selection callback (menu trait): the selected action id, window, app.
pub type SelectHandler = Rc<dyn Fn(&String, &mut Window, &mut App)>;

/// The context-menu atom: a popup surface listing `entries`.
#[derive(IntoElement)]
pub struct ContextMenu {
    entries: Vec<MenuEntry>,
    state: MenuState,
    on_select: Option<SelectHandler>,
    /// Capability-trait state, managed ONLY by the traits manager (RULE-UI-012).
    traits: TraitSet,
}

impl ContextMenu {
    /// A context menu over `entries` (closed until `with_state` opens it).
    pub fn new(entries: Vec<MenuEntry>) -> Self {
        Self {
            entries,
            state: MenuState::closed(),
            on_select: None,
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

    /// Render a state snapshot (open/highlight) — the caller owns the `MenuState`.
    pub fn with_state(mut self, state: &MenuState) -> Self {
        self.state = state.clone();
        self
    }

    /// Report selection requests (menu trait).
    pub fn on_select(mut self, f: impl Fn(&String, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for ContextMenu {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let menu_on = self.traits.has(ids::MENU);
        if !menu_on || !self.state.is_open() {
            return v_flex().into_any_element();
        }
        let highlighted = self.state.highlighted();
        let mut list = v_flex().gap_1();
        for (i, entry) in self.entries.iter().enumerate() {
            let hovered = Some(i) == highlighted;
            let row = variant_context::entry_row(&entry.id, entry, hovered, cx);
            let on_select = self.on_select.clone();
            let id = entry.id.clone();
            list = list.child(row.on_click(move |_ev, window, cx| {
                if let Some(f) = &on_select {
                    f(&id, window, cx);
                }
            }));
        }
        // Popup chrome straight from theme tokens (M3-13: no literals).
        div()
            .w(px(220.))
            .p(px(6.))
            .rounded(px(16.))
            .border_1()
            .border_color(cx.theme().border)
            .bg(cx.theme().popover)
            .child(list)
            .into_any_element()
    }
}

/// Pre-build the localized entry list for an entity kind (F21): the app maps the shared
/// action registry to `(id, localized label, applicable)` triples; this is the seam.
pub fn entries_for(actions: &[(&str, String, bool)]) -> Vec<MenuEntry> {
    actions
        .iter()
        .map(|(id, label, applicable)| {
            let e = MenuEntry::new(*id, label.clone());
            if *applicable { e } else { e.disabled() }
        })
        .collect()
}
