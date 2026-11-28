// SPDX-License-Identifier: GPL-3.0-or-later
//! The pure context-menu engine behind the `context-menu` atom (M3-22, F21). No gpui
//! types: open/highlight/select/close state machine, keyboard-navigable (arrow keys
//! skip disabled entries), so the `menu` capability renders identically from a
//! right-click, a long-press, or the keyboard menu key. Guarded by the tests below.

/// One menu entry. Entries come from the shared action registry at the app layer,
/// localized per entity kind (F21) — this widget only renders what it is given.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuEntry {
    /// Action id reported on select (e.g. `"rename"`, `"archive"`).
    pub id: String,
    /// Localized label.
    pub label: String,
    /// Disabled entries are visible but not selectable and skipped by keyboard nav.
    pub enabled: bool,
    /// Danger entries (e.g. delete) render in the danger color.
    pub danger: bool,
    /// Optional shortcut hint (kbd), already localized.
    pub shortcut: Option<String>,
}

impl MenuEntry {
    /// A plain enabled entry.
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            enabled: true,
            danger: false,
            shortcut: None,
        }
    }

    /// Mark disabled.
    pub fn disabled(mut self) -> Self {
        self.enabled = false;
        self
    }

    /// Mark danger (rendered in the danger color; still selectable).
    pub fn danger(mut self) -> Self {
        self.danger = true;
        self
    }

    /// Attach a shortcut hint.
    pub fn shortcut(mut self, kbd: impl Into<String>) -> Self {
        self.shortcut = Some(kbd.into());
        self
    }
}

/// Open/close + highlight state of one context menu.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MenuState {
    entries: Vec<MenuEntry>,
    highlighted: Option<usize>,
    open: bool,
}

impl MenuState {
    /// A closed menu with no entries.
    pub fn closed() -> Self {
        Self::default()
    }

    /// Open a menu over `entries`; the first enabled entry is highlighted.
    pub fn open(entries: Vec<MenuEntry>) -> Self {
        let highlighted = entries.iter().position(|e| e.enabled);
        Self {
            entries,
            highlighted,
            open: true,
        }
    }

    /// Is the menu open?
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Close (selection is NOT fired on close).
    pub fn close(&mut self) {
        self.open = false;
        self.highlighted = None;
    }

    /// The current entries (rendering reads this snapshot).
    pub fn entries(&self) -> &[MenuEntry] {
        &self.entries
    }

    /// The highlighted index, if any.
    pub fn highlighted(&self) -> Option<usize> {
        self.highlighted
    }

    /// Move the highlight down/up, skipping disabled entries (wraps around).
    pub fn move_highlight(&mut self, delta: i32) {
        if !self.open || self.entries.is_empty() {
            return;
        }
        let n = self.entries.len() as i32;
        let start = self.highlighted.unwrap_or(0) as i32;
        let mut i = start;
        for _ in 0..n {
            i = (i + delta).rem_euclid(n);
            if self.entries[i as usize].enabled {
                self.highlighted = Some(i as usize);
                return;
            }
        }
    }

    /// Select entry `index`: returns its action id if enabled, else `None` (and the
    /// menu closes either way — a click on a disabled row dismisses without firing).
    pub fn select(&mut self, index: usize) -> Option<String> {
        let entry = self.entries.get(index)?;
        let id = entry.enabled.then(|| entry.id.clone());
        self.close();
        id
    }

    /// Select the currently highlighted entry (keyboard Enter).
    pub fn select_highlighted(&mut self) -> Option<String> {
        let i = self.highlighted?;
        self.select(i)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entries() -> Vec<MenuEntry> {
        vec![
            MenuEntry::new("rename", "Rename"),
            MenuEntry::new("archive", "Archive").disabled(),
            MenuEntry::new("delete", "Delete").danger().shortcut("⌦"),
        ]
    }

    #[test]
    fn open_highlights_first_enabled_and_select_fires_id() {
        let mut m = MenuState::open(entries());
        assert!(m.is_open());
        assert_eq!(m.highlighted(), Some(0));
        assert_eq!(m.select(0).as_deref(), Some("rename"));
        assert!(!m.is_open(), "select closes the menu");
    }

    #[test]
    fn disabled_entry_is_not_selectable() {
        let mut m = MenuState::open(entries());
        assert_eq!(m.select(1), None);
        assert!(!m.is_open());
    }

    #[test]
    fn keyboard_nav_skips_disabled_and_wraps() {
        let mut m = MenuState::open(entries());
        m.move_highlight(1); // 0 → skips disabled 1 → lands on 2
        assert_eq!(m.highlighted(), Some(2));
        m.move_highlight(1); // wraps 2 → 0
        assert_eq!(m.highlighted(), Some(0));
        m.move_highlight(-1); // wraps backwards 0 → 2
        assert_eq!(m.highlighted(), Some(2));
        assert_eq!(m.select_highlighted().as_deref(), Some("delete"));
    }

    #[test]
    fn closed_menu_selects_nothing() {
        let mut m = MenuState::closed();
        assert!(!m.is_open());
        assert_eq!(m.select_highlighted(), None);
        m.move_highlight(1); // no-op on closed/empty
        assert_eq!(m.highlighted(), None);
    }
}
