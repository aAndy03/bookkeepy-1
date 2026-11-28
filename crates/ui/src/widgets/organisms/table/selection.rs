// SPDX-License-Identifier: GPL-3.0-or-later
//! The bulk-selection engine (M3-20, F20): a pure, total state machine over row indices.
//! Owned by the caller (the screen), rendered by the `table` widget. No panics, no
//! unsafe; every edge (empty, out-of-range, duplicate) is defined.

/// A set of selected row indices.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SelectionSet {
    rows: std::collections::BTreeSet<usize>,
}

impl SelectionSet {
    /// An empty selection.
    pub fn new() -> Self {
        Self::default()
    }

    /// Toggle row `i`.
    pub fn toggle(&mut self, i: usize) {
        if !self.rows.remove(&i) {
            self.rows.insert(i);
        }
    }

    /// Is row `i` selected?
    pub fn contains(&self, i: usize) -> bool {
        self.rows.contains(&i)
    }

    /// Number of selected rows.
    pub fn len(&self) -> usize {
        self.rows.len()
    }

    /// Is the selection empty?
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    /// Select every row in `0..row_count`.
    pub fn select_all(&mut self, row_count: usize) {
        self.rows = (0..row_count).collect();
    }

    /// Clear the selection.
    pub fn clear(&mut self) {
        self.rows.clear();
    }

    /// Are all `row_count` rows selected (and there is at least one row)?
    pub fn is_all(&self, row_count: usize) -> bool {
        row_count > 0 && self.rows.len() == row_count
    }

    /// The selected indices, ascending.
    pub fn iter(&self) -> impl Iterator<Item = usize> + '_ {
        self.rows.iter().copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toggle_selects_and_deselects() {
        let mut s = SelectionSet::new();
        s.toggle(2);
        assert!(s.contains(2));
        assert_eq!(s.len(), 1);
        s.toggle(2);
        assert!(s.is_empty());
    }

    #[test]
    fn select_all_and_is_all() {
        let mut s = SelectionSet::new();
        assert!(!s.is_all(0), "empty table is not 'all'");
        s.select_all(3);
        assert!(s.is_all(3));
        assert!(!s.is_all(4));
        s.toggle(1);
        assert!(!s.is_all(3));
        s.clear();
        assert!(s.is_empty());
    }

    #[test]
    fn out_of_range_rows_are_harmless() {
        let mut s = SelectionSet::new();
        s.toggle(99);
        assert_eq!(
            s.len(),
            1,
            "the engine tracks indices; bounds are the table's job"
        );
        assert_eq!(s.iter().collect::<Vec<_>>(), vec![99]);
    }
}
