// SPDX-License-Identifier: GPL-3.0-or-later
//! govern ui check 1-2: inventory↔sections + input placeholders.

use super::super::*;

/// Check 1 — inventory ↔ gallery sections. Returns (ok, total, covered, exceptions).
pub(crate) fn ui_inventory_sections() -> (bool, usize, usize, usize) {
    let path = root().join("docs/registry/gpui-kit-components.toml");
    let raw = match std::fs::read_to_string(&path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("govern ui: FAIL: cannot read {}: {e}", path.display());
            return (false, 0, 0, 0);
        }
    };
    let table = match raw.parse::<toml::Table>() {
        Ok(v) => v,
        Err(e) => {
            eprintln!("govern ui: FAIL: {path:?} does not parse: {e}");
            return (false, 0, 0, 0);
        }
    };
    // The gallery's SECTIONS registry ids (gallery/src/sections/mod.rs `section!(...)`).
    let sections_path = root().join("gallery/src/sections/mod.rs");
    let sections_src = match std::fs::read_to_string(&sections_path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!(
                "govern ui: FAIL: cannot read {}: {e}",
                sections_path.display()
            );
            return (false, 0, 0, 0);
        }
    };
    let mut section_ids: Vec<&str> = Vec::new();
    for line in sections_src.lines() {
        if line.contains("section!(")
            && let Some(q1) = line.find('"')
            && let Some(q2) = line[q1 + 1..].find('"')
        {
            section_ids.push(&line[q1 + 1..q1 + 1 + q2]);
        }
    }
    let entries = table
        .get("component")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    let (mut covered, mut exceptions, mut ok) = (0usize, 0usize, true);
    let mut seen: Vec<String> = Vec::new();
    for entry in &entries {
        let id = entry.get("id").and_then(|v| v.as_str()).unwrap_or_default();
        let title = entry
            .get("title")
            .and_then(|v| v.as_str())
            .unwrap_or_default();
        let status = entry
            .get("status")
            .and_then(|v| v.as_str())
            .unwrap_or_default();
        if id.is_empty() || title.is_empty() {
            eprintln!("govern ui: FAIL: inventory entry missing id/title: {entry}");
            ok = false;
            continue;
        }
        if seen.iter().any(|s| s == id) {
            eprintln!("govern ui: FAIL: duplicate inventory id: {id}");
            ok = false;
        }
        seen.push(id.to_string());
        let section = entry.get("section").and_then(|v| v.as_str());
        match status {
            "covered" => {
                covered += 1;
                let Some(section) = section else {
                    eprintln!("govern ui: FAIL: covered component {id} has no gallery section");
                    ok = false;
                    continue;
                };
                if !section_ids.contains(&section) {
                    eprintln!("govern ui: FAIL: {id} points at unknown gallery section {section}");
                    ok = false;
                }
            }
            "exception" => {
                exceptions += 1;
                let note = entry
                    .get("note")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default();
                if note.trim().is_empty() {
                    eprintln!("govern ui: FAIL: exception {id} must carry a note explaining it");
                    ok = false;
                }
            }
            other => {
                eprintln!("govern ui: FAIL: {id} has invalid status {other:?} (covered|exception)");
                ok = false;
            }
        }
    }
    if entries.is_empty() {
        eprintln!("govern ui: FAIL: component inventory is empty");
        ok = false;
    }
    (ok, entries.len(), covered, exceptions)
}

/// Check 2 — RULE-UI-005: owned text-input constructions carry placeholders.
/// Returns (ok, count of construction sites checked).
pub(crate) fn ui_input_placeholders() -> (bool, usize) {
    // Constructors whose owning statement must localize a placeholder. OtpState is
    // deliberately absent: the OTP input is segmented and has no placeholder API
    // (documented in gallery/src/sections/atoms_input.rs).
    const CONSTRUCTORS: &[&str] = &[
        "InputState::new(",
        "TextareaState::new(",
        "EditorState::new(",
    ];
    const WINDOW: usize = 10;
    let mut sources = Vec::new();
    ui_rust_sources(&root().join("gallery/src"), &mut sources);
    ui_rust_sources(&root().join("crates/ui/src"), &mut sources);
    let (mut ok, mut checked) = (true, 0usize);
    for path in &sources {
        let src = match std::fs::read_to_string(path) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("govern ui: FAIL: cannot read {}: {e}", path.display());
                ok = false;
                continue;
            }
        };
        let lines: Vec<&str> = src.lines().collect();
        for (idx, line) in lines.iter().enumerate() {
            for ctor in CONSTRUCTORS {
                if !line.contains(ctor) || line.trim_start().starts_with("//") {
                    continue;
                }
                checked += 1;
                let window: String = lines[idx..(idx + WINDOW).min(lines.len())].join("\n");
                if !window.contains(".placeholder(") {
                    eprintln!(
                        "govern ui: FAIL: RULE-UI-005: {}:{} constructs {ctor} without a localized .placeholder(...)",
                        path.display(),
                        idx + 1
                    );
                    ok = false;
                }
            }
        }
    }
    (ok, checked)
}
