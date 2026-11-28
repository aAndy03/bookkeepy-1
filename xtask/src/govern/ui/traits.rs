// SPDX-License-Identifier: GPL-3.0-or-later
//! govern ui check 5: traits-manager drift (RULE-UI-012, ADR-0029).

use super::super::*;
use super::*;

/// Check 5 — traits manager drift (RULE-UI-012, ADR-0029). Returns (ok, managed trait count).
pub(crate) fn ui_trait_manager() -> (bool, usize) {
    let mut ok = true;
    let registered = registered_trait_ids();
    if registered.is_empty() {
        eprintln!("govern ui: FAIL: no registered trait ids parsed from capabilities.rs");
        return (false, 0);
    }
    let caps_src =
        std::fs::read_to_string(root().join("crates/ui/src/capabilities.rs")).unwrap_or_default();
    // Typed consts in crates/ui/src/traits/ids.rs: `pub const NAME: TraitId = TraitId("id");`
    let ids_path = root().join("crates/ui/src/traits/ids.rs");
    let ids_src = match std::fs::read_to_string(&ids_path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("govern ui: FAIL: cannot read {}: {e}", ids_path.display());
            return (false, 0);
        }
    };
    let mut typed: Vec<String> = Vec::new();
    for line in ids_src.lines() {
        let line = line.trim();
        if line.starts_with("pub const ")
            && (line.contains(": TraitId = TraitId(\"")
                || line.contains(": TraitId = TraitId::new(\""))
        {
            let anchor = if line.contains("TraitId::new(\"") {
                "TraitId::new(\""
            } else {
                "TraitId(\""
            };
            let off = anchor.len();
            if let Some(q1) = line.find(anchor)
                && let Some(q2) = line[q1 + off..].find('"')
            {
                typed.push(line[q1 + off..q1 + off + q2].to_string());
            }
        }
    }
    // Two-way parity: registry ↔ typed consts (the compile-time asserts cover the
    // forward direction in-crate; this covers the reverse + the RESERVED list).
    for r in &registered {
        if !typed.iter().any(|t| t == r) {
            eprintln!(
                "govern ui: FAIL: registered trait {r:?} has no typed const in traits/ids.rs"
            );
            ok = false;
        }
    }
    for t in &typed {
        if !registered.iter().any(|r| r == t) {
            eprintln!(
                "govern ui: FAIL: traits/ids.rs const {t:?} is not in capabilities::REGISTERED"
            );
            ok = false;
        }
    }
    // RESERVED entries: `("id", "reason")` pairs inside `pub const RESERVED` — parse all
    // quoted literals in the block and take every first-of-pair (formatting-agnostic).
    let mut reserved: Vec<String> = Vec::new();
    if let Some(start) = ids_src.find("pub const RESERVED") {
        let block = &ids_src[start..];
        let end = block.find("];").map(|e| e + 2).unwrap_or(block.len());
        let block = &block[..end];
        let mut literals: Vec<String> = Vec::new();
        let bytes = block.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            if bytes[i] == b'"' {
                let mut lit = String::new();
                i += 1;
                while i < bytes.len() && bytes[i] != b'"' {
                    if bytes[i] == b'\\' && i + 1 < bytes.len() {
                        i += 1;
                    }
                    lit.push(bytes[i] as char);
                    i += 1;
                }
                literals.push(lit);
            }
            i += 1;
        }
        for pair in literals.chunks(2) {
            if let Some(id) = pair.first() {
                reserved.push(id.clone());
            }
        }
    }
    for r in &reserved {
        if !registered.iter().any(|x| x == r) {
            eprintln!("govern ui: FAIL: RESERVED trait {r:?} is not registered");
            ok = false;
        }
    }
    // Every registered trait is consumed by ≥1 widget meta OR reserved with a reason.
    let mut consumed: Vec<String> = Vec::new();
    for (_, dir) in widget_dirs() {
        let raw = match std::fs::read_to_string(dir.join("meta.toml")) {
            Ok(s) => s,
            Err(_) => continue,
        };
        if let Ok(table) = raw.parse::<toml::Table>()
            && let Some(traits) = table
                .get("widget")
                .and_then(|w| w.as_table())
                .and_then(|w| w.get("traits"))
                .and_then(|t| t.as_array())
        {
            for t in traits {
                if let Some(id) = t.as_str() {
                    consumed.push(id.to_string());
                }
            }
        }
    }
    for r in &registered {
        if !consumed.iter().any(|c| c == r) && !reserved.iter().any(|x| x == r) {
            eprintln!(
                "govern ui: FAIL: registered trait {r:?} is neither used by any widget meta.toml nor RESERVED with a reason in traits/ids.rs"
            );
            ok = false;
        }
    }
    // Trait VARIANTS (RULE-UI-012 addendum): every REGISTERED_VARIANTS entry belongs to a
    // registered trait and has a typed const in traits/ids.rs (`VariantId::new("t","v")`).
    let mut reg_variants: Vec<(String, String)> = Vec::new();
    for chunk in caps_src.split("TraitVariant {").skip(1) {
        let tid = chunk.find("trait_id: \"").and_then(|i| {
            let rest = &chunk[i + 11..];
            rest.find('"').map(|j| rest[..j].to_string())
        });
        let tid_pos = chunk.find("trait_id: \"").map(|t| t + 11).unwrap_or(0);
        let vid = chunk[tid_pos..].find("id: \"").and_then(|i| {
            let rest = &chunk[tid_pos + i + 5..];
            rest.find('"').map(|j| rest[..j].to_string())
        });
        if let (Some(t), Some(v)) = (tid, vid) {
            reg_variants.push((t, v));
        }
    }
    let mut typed_variants: Vec<(String, String)> = Vec::new();
    for line in ids_src.lines() {
        let line = line.trim();
        if line.starts_with("pub const ")
            && line.contains("VariantId::new(\"")
            && let Some(a) = line.find("VariantId::new(\"")
        {
            let rest = &line[a + 16..];
            if let Some(q2) = rest.find('"') {
                let t = rest[..q2].to_string();
                let rest2 = &rest[q2 + 1..];
                if let Some(b) = rest2.find("\"") {
                    let rest3 = &rest2[b + 1..];
                    if let Some(q4) = rest3.find('"') {
                        typed_variants.push((t, rest3[..q4].to_string()));
                    }
                }
            }
        }
    }
    for (t, v) in &reg_variants {
        if !registered.iter().any(|r| r == t) {
            eprintln!("govern ui: FAIL: variant {v:?} belongs to unregistered trait {t:?}");
            ok = false;
        }
        if !typed_variants.iter().any(|(tt, vv)| tt == t && vv == v) {
            eprintln!(
                "govern ui: FAIL: registered variant {t:?}/{v:?} has no typed const in traits/ids.rs"
            );
            ok = false;
        }
    }
    for (t, v) in &typed_variants {
        if !reg_variants.iter().any(|(tt, vv)| tt == t && vv == v) {
            eprintln!(
                "govern ui: FAIL: traits/ids.rs variant const {t:?}/{v:?} is not in capabilities::REGISTERED_VARIANTS"
            );
            ok = false;
        }
    }
    // Variant/edge-case files toggle traits ONLY through the manager endpoint, and no
    // direct `fn set_*` setter exists anywhere in a widget folder.
    for (_, dir) in widget_dirs() {
        let mut rs_files = Vec::new();
        ui_rust_sources(&dir, &mut rs_files);
        for f in &rs_files {
            let src = match std::fs::read_to_string(f) {
                Ok(s) => s,
                Err(_) => continue,
            };
            let is_setter = src.lines().any(|l| {
                let t = l.trim_start();
                t.starts_with("fn set_")
                    || t.starts_with("pub fn set_")
                    || t.starts_with("pub(crate) fn set_")
                    || t.starts_with("pub(in ") && t.contains("fn set_")
            });
            if is_setter {
                eprintln!(
                    "govern ui: FAIL: {}: direct trait setter `fn set_*` is forbidden (RULE-UI-012) — use the traits manager via `traits_mut()`",
                    f.display()
                );
                ok = false;
            }
            if f.file_name()
                .map(|n| n.to_string_lossy().starts_with("variant_"))
                .unwrap_or(false)
                && !src.contains(".traits_mut()")
            {
                eprintln!(
                    "govern ui: FAIL: {}: variant files must toggle traits via `.traits_mut()` (RULE-UI-012)",
                    f.display()
                );
                ok = false;
            }
        }
        let source = dir.join("source.rs");
        if source.is_file() {
            let src = std::fs::read_to_string(&source).unwrap_or_default();
            if !src.contains("fn traits_mut") {
                eprintln!(
                    "govern ui: FAIL: {}: source.rs must expose the `traits_mut()` manager endpoint (RULE-UI-012)",
                    source.display()
                );
                ok = false;
            }
        }
    }
    (ok, typed.len())
}
