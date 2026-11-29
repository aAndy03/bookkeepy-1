// SPDX-License-Identifier: GPL-3.0-or-later
//! The SSOT `TextInput` component (M3-19): a labeled text field. With the `algebra`
//! capability trait enabled (via `variant_algebra.rs`, through the traits manager), an
//! arithmetic expression in the text is evaluated inline. The field itself is driven
//! by gpui-kit's `InputState` at the call site (M4 transaction form); this atom owns the
//! display logic.

use gpui_kit::component::ActiveTheme as _;
use gpui_kit::{
    App, IntoElement, ParentElement as _, RenderOnce, SharedString, Styled as _, Window, div, px,
};

use super::algebra;
use crate::traits::{TraitSet, ids};

/// The text-input atom: `text` rendered as a field value; with `algebra` on, an
/// expression shows `= <result>` (evaluated by the proptest-guarded `algebra` module).
#[derive(IntoElement)]
pub struct TextInput {
    text: SharedString,
    placeholder: SharedString,
    /// Capability-trait state, managed ONLY by the traits manager (RULE-UI-012).
    traits: TraitSet,
}

impl TextInput {
    /// Render a field showing `text` (empty text shows `placeholder` muted).
    pub fn new(text: impl Into<SharedString>, placeholder: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            placeholder: placeholder.into(),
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

impl RenderOnce for TextInput {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let empty = self.text.is_empty();
        let (fg, shown) = if empty {
            (cx.theme().muted_foreground, self.placeholder.clone())
        } else {
            (cx.theme().foreground, self.text.clone())
        };
        let mut el = div().text_size(px(14.)).text_color(fg).child(shown);
        // `algebra` trait: evaluate the text as an expression and show the result.
        if self.traits.has(ids::ALGEBRA)
            && !empty
            && let Some(result) = algebra::eval(&self.text)
        {
            el = el.child(
                div()
                    .text_color(cx.theme().muted_foreground)
                    .child(SharedString::from(format!("= {result}"))),
            );
        }
        el
    }
}
