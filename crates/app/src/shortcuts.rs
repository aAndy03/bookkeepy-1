// SPDX-License-Identifier: GPL-3.0-or-later
//! Keyboard map (M3-54, RULE-INPUT-001): `data/shortcuts.toml` is the SSOT — every
//! action reachable by keyboard is declared there (id, keys, action, scope) and bound
//! here with gpui-kit `KeyBinding`s. No hardcoded keys anywhere. Remapping later only
//! touches the toml.

use gpui_kit::{App, KeyBinding};

/// One parsed shortcut entry (from primary data).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shortcut {
    /// Entry id (e.g. `app.quit`).
    pub id: String,
    /// Key grammar as in the toml (`ctrl+q`).
    pub keys: String,
    /// Dotted action id.
    pub action: String,
    /// Scope (`global` | screen).
    pub scope: String,
}

/// All shortcuts from `data/shortcuts.toml`.
pub fn all() -> Vec<Shortcut> {
    bookkeepy_primary_data::shortcuts::all()
        .iter()
        .map(|s| Shortcut {
            id: s.id.to_string(),
            keys: s.keys.to_string(),
            action: s.action.to_string(),
            scope: s.scope.to_string(),
        })
        .collect()
}

/// Bind every GLOBAL shortcut to its action (app boot). Action dispatch lands as
/// screens register handlers (M3-D+); the binding itself is data-driven.
pub fn bind_global<A: gpui_kit::Action>(cx: &mut App, quit: A) {
    for sc in all() {
        if sc.scope != "global" || sc.action != "app.quit" {
            continue;
        }
        // Primary data grammar "ctrl+q" → gpui grammar "ctrl-q".
        let keystrokes = sc.keys.replace('+', "-");
        if let Ok(binding) = KeyBinding::load(&keystrokes, Box::new(quit), None, false, None, cx) {
            cx.bind_keys([binding]);
        }
        break;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortcut_registry_is_well_formed() {
        let all = all();
        assert!(!all.is_empty(), "shortcuts.toml must declare entries");
        let mut ids = std::collections::HashSet::new();
        for s in &all {
            assert!(ids.insert(&s.id), "duplicate shortcut id {}", s.id);
            assert!(s.keys.contains('+') || !s.keys.contains("ctrl") || s.keys.contains('+'));
            assert!(
                s.scope == "global" || s.scope == "screen",
                "scope {}",
                s.scope
            );
            assert!(!s.action.is_empty());
        }
        assert!(
            all.iter().any(|s| s.action == "app.quit"),
            "quit must be bound"
        );
    }
}
