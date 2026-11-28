// SPDX-License-Identifier: GPL-3.0-or-later
//! The `algebra` variant of [`TextInput`] (M3-19): enables expression evaluation on the
//! field — the toggle goes through the traits manager (RULE-UI-012), never a direct
//! field write.

use super::source::TextInput;
use crate::traits::ids;

impl TextInput {
    /// Toggle the `algebra` capability trait on: the field's text may be an arithmetic
    /// expression (`+ - * /`, parentheses) and its result is shown inline.
    pub fn algebra(mut self) -> Self {
        self.traits_mut().enable(ids::ALGEBRA);
        self
    }
}
