// SPDX-License-Identifier: GPL-3.0-or-later
//! The `selectable` variant of [`Table`] (M3-20, F20): checkbox column + bulk action
//! bar. The toggle goes through the traits manager (RULE-UI-012), never a direct write.

use super::source::Table;
use crate::traits::ids;

impl Table {
    /// Toggle the `selectable` capability trait on: rows gain checkboxes and the bulk
    /// action bar appears (F20).
    pub fn selectable(mut self) -> Self {
        self.traits_mut().enable(ids::SELECTABLE);
        self
    }
}
