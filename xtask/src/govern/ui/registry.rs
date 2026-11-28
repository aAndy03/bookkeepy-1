// SPDX-License-Identifier: GPL-3.0-or-later
//! govern ui check 6: widget REGISTRY↔gallery coverage (M3-05).

use super::super::*;
use super::*;

/// Check 6 — widget registry + gallery coverage (M3-05, RULE-UI-006). Returns (ok, entry count).
pub(crate) fn ui_widget_registry() -> (bool, usize) {
    let mut ok = true;
    // REGISTRY entries in crates/ui/src/widgets/mod.rs: `id: "<id>"` lines.
    let reg_path = root().join("crates/ui/src/widgets/mod.rs");
    let reg_src = match std::fs::read_to_string(&reg_path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("govern ui: FAIL: cannot read {}: {e}", reg_path.display());
            return (false, 0);
        }
    };
    let mut registry_ids: Vec<String> = Vec::new();
    for line in reg_src.lines() {
        let line = line.trim();
        if line.starts_with("id: \"")
            && let Some(q1) = line.find('"')
            && let Some(q2) = line[q1 + 1..].find('"')
        {
            registry_ids.push(line[q1 + 1..q1 + 1 + q2].to_string());
        }
    }
    // Every widget folder is registered, and every registry entry has a folder.
    let dirs = widget_dirs();
    for (_, dir) in &dirs {
        let id = dir
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default()
            .replace('_', "-");
        if !registry_ids.contains(&id) {
            eprintln!(
                "govern ui: FAIL: widget folder {id:?} has no widgets::REGISTRY entry in widgets/mod.rs (M3-05)"
            );
            ok = false;
        }
    }
    for r in &registry_ids {
        let found = dirs.iter().any(|(_, d)| {
            d.file_name()
                .and_then(|n| n.to_str())
                .map(|n| n.replace('_', "-") == *r)
                .unwrap_or(false)
        });
        if !found {
            eprintln!(
                "govern ui: FAIL: REGISTRY entry {r:?} has no widget folder under crates/ui/src/widgets/"
            );
            ok = false;
        }
    }
    // Gallery coverage: `gallery.section.widget.<id>` in both locales + the id used in gallery sources.
    let en_keys = locale_message_keys("en").unwrap_or_default();
    let ro_keys = locale_message_keys("ro").unwrap_or_default();
    let mut gallery_sources = Vec::new();
    ui_rust_sources(&root().join("gallery/src"), &mut gallery_sources);
    let mut gallery_text = String::new();
    for p in &gallery_sources {
        if let Ok(s) = std::fs::read_to_string(p) {
            gallery_text.push_str(&s);
        }
    }
    for id in &registry_ids {
        let key = format!("gallery.section.widget.{id}");
        if !en_keys.contains(&key) || !ro_keys.contains(&key) {
            eprintln!("govern ui: FAIL: widget {id:?} lacks {key:?} in en+ro locales (M3-05)");
            ok = false;
        }
        if !gallery_text.contains(&format!("\"{id}\"")) {
            eprintln!(
                "govern ui: FAIL: widget {id:?} is not referenced from gallery/src (the COMPONENTS section must render it, M3-05)"
            );
            ok = false;
        }
    }
    (ok, registry_ids.len())
}
