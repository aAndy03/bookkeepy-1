// SPDX-License-Identifier: GPL-3.0-or-later
//! govern ui check 4: widget meta.toml (RULE-UI-008).

use super::super::*;
use super::*;

/// Check 4 — widget `meta.toml` (RULE-UI-008). Returns (ok, widget count).
pub(crate) fn ui_widget_meta() -> (bool, usize) {
    // Registered capability-trait ids (SSOT: capabilities::REGISTERED).
    let registered = registered_trait_ids();
    // Every meta.toml under the widget layers.
    let metas: Vec<(&str, PathBuf, PathBuf, PathBuf)> = widget_dirs()
        .into_iter()
        .map(|(layer, dir)| {
            (
                layer,
                dir.clone(),
                dir.join("meta.toml"),
                dir.join("source.rs"),
            )
        })
        .collect();
    let count = metas.len();
    let mut ok = true;
    for (layer, widget_dir, meta_path, source_path) in &metas {
        let raw = match std::fs::read_to_string(meta_path) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("govern ui: FAIL: cannot read {}: {e}", meta_path.display());
                ok = false;
                continue;
            }
        };
        let table = match raw.parse::<toml::Table>() {
            Ok(v) => v,
            Err(e) => {
                eprintln!(
                    "govern ui: FAIL: {} does not parse: {e}",
                    meta_path.display()
                );
                ok = false;
                continue;
            }
        };
        let where_ = meta_path.display();
        let Some(widget) = table.get("widget").and_then(|v| v.as_table()) else {
            eprintln!("govern ui: FAIL: {where_}: missing [widget]");
            ok = false;
            continue;
        };
        let id = widget
            .get("id")
            .and_then(|v| v.as_str())
            .unwrap_or_default();
        let version = widget
            .get("version")
            .and_then(|v| v.as_integer())
            .unwrap_or(-1);
        let widget_layer = widget
            .get("layer")
            .and_then(|v| v.as_str())
            .unwrap_or_default();
        let traits = widget
            .get("traits")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default();
        if id.is_empty() || version < 1 {
            eprintln!("govern ui: FAIL: {where_}: [widget] needs id + version >= 1");
            ok = false;
        }
        if widget_layer != *layer {
            eprintln!(
                "govern ui: FAIL: {where_}: layer {widget_layer:?} does not match its folder {layer:?}"
            );
            ok = false;
        }
        let folder = widget_dir
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default();
        if id.replace('-', "_") != folder {
            eprintln!("govern ui: FAIL: {where_}: [widget] id must equal the folder name");
            ok = false;
        }
        for t in &traits {
            let tid = t.as_str().unwrap_or_default();
            if !registered.iter().any(|r| r == tid) {
                eprintln!(
                    "govern ui: FAIL: {where_}: trait {tid:?} is not in capabilities::REGISTERED"
                );
                ok = false;
            }
        }
        if !source_path.is_file() {
            eprintln!("govern ui: FAIL: {where_}: missing source.rs (the SSOT)");
            ok = false;
        }
        // Variants + edge cases: files exist and follow the naming contract.
        if let Some(variants) = table.get("variant").and_then(|v| v.as_array()) {
            for v in variants {
                let file = v.get("file").and_then(|f| f.as_str()).unwrap_or_default();
                let trait_id = v.get("trait").and_then(|t| t.as_str()).unwrap_or_default();
                if !file.starts_with("variant_") || !widget_dir.join(file).is_file() {
                    eprintln!("govern ui: FAIL: {where_}: bad variant file {file:?}");
                    ok = false;
                }
                if !registered.iter().any(|r| r == trait_id) {
                    eprintln!(
                        "govern ui: FAIL: {where_}: variant trait {trait_id:?} is not registered"
                    );
                    ok = false;
                }
            }
        }
        if let Some(edges) = table.get("edge_case").and_then(|v| v.as_array()) {
            for e in edges {
                let file = e.get("file").and_then(|f| f.as_str()).unwrap_or_default();
                if !file.starts_with("edge_case_") || !widget_dir.join(file).is_file() {
                    eprintln!("govern ui: FAIL: {where_}: bad edge-case file {file:?}");
                    ok = false;
                }
            }
        }
        // Changelog: non-empty and covering exactly up to widget.version.
        let changelog = table
            .get("changelog")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default();
        if changelog.is_empty() {
            eprintln!("govern ui: FAIL: {where_}: [[changelog]] must not be empty (RULE-UI-008)");
            ok = false;
            continue;
        }
        let mut versions: Vec<i64> = changelog
            .iter()
            .filter_map(|c| c.get("version").and_then(|v| v.as_integer()))
            .collect();
        versions.sort_unstable();
        let current = versions.last().cloned().unwrap_or(-1);
        if current != version || versions.len() != changelog.len() {
            eprintln!(
                "govern ui: FAIL: {where_}: changelog must cover exactly up to widget.version {version}"
            );
            ok = false;
        }
    }
    (ok, count)
}
