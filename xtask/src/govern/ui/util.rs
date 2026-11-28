// SPDX-License-Identifier: GPL-3.0-or-later
//! ui governor utilities: trait-id parsing + widget folder discovery.

use super::super::*;

/// Registered capability-trait ids, parsed from `crates/ui/src/capabilities.rs`
/// (`id: "..."` lines) — the SSOT the trait manager is checked against.
pub(crate) fn registered_trait_ids() -> Vec<String> {
    let caps_path = root().join("crates/ui/src/capabilities.rs");
    let caps_src = match std::fs::read_to_string(&caps_path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("govern ui: FAIL: cannot read {}: {e}", caps_path.display());
            return Vec::new();
        }
    };
    let mut registered: Vec<String> = Vec::new();
    // Only the REGISTERED array (the TraitVariant entries in REGISTERED_VARIANTS also
    // carry `id:` lines — stop at the array's closing `];`).
    let mut in_registered = false;
    for line in caps_src.lines() {
        if line.contains("pub const REGISTERED:") {
            in_registered = true;
            continue;
        }
        if in_registered && line.trim_start().starts_with("];") {
            in_registered = false;
            continue;
        }
        if in_registered
            && line.contains("id: \"")
            && let Some(q1) = line.find('"')
            && let Some(q2) = line[q1 + 1..].find('"')
        {
            registered.push(line[q1 + 1..q1 + 1 + q2].to_string());
        }
    }
    registered
}

/// Every widget folder: (layer, dir path).
pub(crate) fn widget_dirs() -> Vec<(&'static str, PathBuf)> {
    let mut out = Vec::new();
    for layer in ["atoms", "molecules", "organisms"] {
        let dir = root().join("crates/ui/src/widgets").join(layer);
        if let Ok(entries) = std::fs::read_dir(&dir) {
            for e in entries.filter_map(|e| e.ok()) {
                if e.path().join("meta.toml").is_file() {
                    out.push((layer, e.path()));
                }
            }
        }
    }
    out
}
