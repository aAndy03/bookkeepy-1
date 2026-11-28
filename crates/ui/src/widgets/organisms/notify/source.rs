// SPDX-License-Identifier: GPL-3.0-or-later
//! The SSOT `NotifyView` organism (M3-23): renders the toast-routed items of the
//! global `NotifyStack` (the app mounts this as the overlay; the gallery demos it by
//! firing `surfaces::notify`). Error/fatal routes are owned by the app's dialog
//! surface — routing itself is the pure `surfaces::routing` engine.

use gpui_kit::{App, IntoElement, RenderOnce};

use crate::surfaces::toast::ToastOverlay;
use crate::traits::TraitSet;

/// The notify organism: the toast overlay over the global stack.
#[derive(IntoElement)]
pub struct NotifyView {
    /// Capability-trait state, managed ONLY by the traits manager (RULE-UI-012).
    traits: TraitSet,
}

impl NotifyView {
    /// A plain notify view (no traits).
    pub fn new() -> Self {
        Self {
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
}

impl Default for NotifyView {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for NotifyView {
    fn render(self, window: &mut gpui_kit::Window, cx: &mut App) -> impl IntoElement {
        ToastOverlay.render(window, cx)
    }
}
