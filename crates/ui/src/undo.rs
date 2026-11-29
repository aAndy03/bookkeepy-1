// SPDX-License-Identifier: GPL-3.0-or-later
//! The undo/redo stack for NON-AUDITED input state only (M3-24, RULE-UNDO-001,
//! ADR-0014): drafts, input boxes, filters, UI state. Posted changes are NEVER
//! undoable here — they change only via linked corrections/reversals that post new
//! audit events. The guard engine (`govern`/tests) keeps the two stores distinct; this
//! type is the UI-side half. Pure, generic, unit-tested — no gpui types.

/// A bounded undo/redo stack of states. `record(prev)` is called BEFORE applying a
/// new non-audited change, with the state to return to; `undo(current)` / `redo(current)`
/// swap the current state with the top of the respective stack.
#[derive(Debug, Clone)]
pub struct UndoStack<T: Clone> {
    past: Vec<T>,
    future: Vec<T>,
    cap: usize,
}

/// Default history depth (sessions are cheap; this only holds input state).
pub const DEFAULT_CAP: usize = 100;

impl<T: Clone> UndoStack<T> {
    /// An empty stack with the default cap.
    pub fn new() -> Self {
        Self::with_cap(DEFAULT_CAP)
    }

    /// An empty stack with a custom cap (oldest entries are evicted past it).
    pub fn with_cap(cap: usize) -> Self {
        Self {
            past: Vec::new(),
            future: Vec::new(),
            cap,
        }
    }

    /// Record `prev` as an undoable point; clears the redo tail (a new branch).
    pub fn record(&mut self, prev: T) {
        self.past.push(prev);
        if self.past.len() > self.cap {
            self.past.remove(0);
        }
        self.future.clear();
    }

    /// Undo: swap `current` with the top of the past stack. Returns `None` if empty.
    pub fn undo(&mut self, current: T) -> Option<T> {
        let prev = self.past.pop()?;
        self.future.push(current);
        Some(prev)
    }

    /// Redo: swap `current` with the top of the future stack. Returns `None` if empty.
    pub fn redo(&mut self, current: T) -> Option<T> {
        let next = self.future.pop()?;
        self.past.push(current);
        Some(next)
    }

    /// Can undo?
    pub fn can_undo(&self) -> bool {
        !self.past.is_empty()
    }

    /// Can redo?
    pub fn can_redo(&self) -> bool {
        !self.future.is_empty()
    }

    /// Depth of the undo history (for UI affordances).
    pub fn depth(&self) -> usize {
        self.past.len()
    }
}

impl<T: Clone> Default for UndoStack<T> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn undo_redo_walk_the_history() {
        let mut s: UndoStack<String> = UndoStack::new();
        assert!(!s.can_undo() && !s.can_redo());
        s.record("a".into());
        s.record("ab".into());
        let cur = "abc".to_string();
        assert_eq!(s.undo(cur.clone()), Some("ab".into()));
        assert_eq!(s.undo("ab".into()), Some("a".into()));
        assert!(!s.can_undo());
        assert!(s.can_redo());
        assert_eq!(s.redo("a".into()), Some("ab".into()));
        assert_eq!(s.redo("ab".into()), Some("abc".into()));
        assert!(!s.can_redo());
    }

    #[test]
    fn record_clears_the_redo_tail() {
        let mut s: UndoStack<i32> = UndoStack::new();
        s.record(1);
        s.record(2);
        assert_eq!(s.undo(3), Some(2));
        assert!(s.can_redo());
        s.record(2); // new branch: redo tail gone
        assert!(!s.can_redo());
        assert_eq!(s.undo(3), Some(2));
        assert_eq!(s.undo(2), Some(1));
    }

    #[test]
    fn cap_evicts_oldest() {
        let mut s: UndoStack<i32> = UndoStack::with_cap(3);
        for i in 0..5 {
            s.record(i);
        }
        assert_eq!(s.depth(), 3);
        assert_eq!(s.undo(99), Some(4));
        assert_eq!(s.undo(4), Some(3));
        assert_eq!(s.undo(3), Some(2));
        assert!(!s.can_undo(), "0 and 1 were evicted past the cap");
    }
}
