// SPDX-License-Identifier: GPL-3.0-or-later
//! Shared helpers for the governors (path collectors, parsers, locale readers).

use super::*;

/// Lines of a file with `#[cfg(test)]` modules elided (brace-counting state machine), so
/// seam rules apply to shipped code only.
pub(crate) fn non_test_lines(content: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut skipping = false;
    let mut depth = 0i64;
    let mut seen_open = false;
    for line in content.lines() {
        if line.trim() == "#![cfg(test)]" {
            return Vec::new(); // whole-file test module (e.g. split-out tests.rs)
        }
        if skipping {
            let opens = line.matches('{').count() as i64;
            let closes = line.matches('}').count() as i64;
            depth += opens - closes;
            if opens > 0 {
                seen_open = true;
            }
            if seen_open && depth <= 0 {
                skipping = false;
            }
            continue;
        }
        if line.trim() == "#[cfg(test)]" {
            skipping = true;
            depth = 0;
            seen_open = false;
            continue;
        }
        out.push(line);
    }
    out
}

pub(crate) fn collect_md(dir: &Path, out: &mut Vec<PathBuf>) {
    if let Ok(entries) = std::fs::read_dir(dir) {
        for e in entries.filter_map(|e| e.ok()) {
            let p = e.path();
            if p.is_dir() {
                collect_md(&p, out);
            } else if p.extension().map(|x| x == "md").unwrap_or(false) {
                out.push(p);
            }
        }
    }
}

pub(crate) fn has_cycle(edges: &[(&str, &str)]) -> bool {
    use std::collections::{HashMap, HashSet};
    let mut graph: HashMap<&str, Vec<&str>> = HashMap::new();
    for (a, b) in edges {
        graph.entry(a).or_default().push(b);
    }
    fn visit<'a>(
        n: &'a str,
        graph: &HashMap<&str, Vec<&'a str>>,
        seen: &mut HashSet<&'a str>,
        stack: &mut HashSet<&'a str>,
    ) -> bool {
        if !stack.insert(n) {
            return true;
        }
        if seen.insert(n)
            && let Some(nexts) = graph.get(n)
        {
            for &m in nexts {
                if visit(m, graph, seen, stack) {
                    return true;
                }
            }
        }
        stack.remove(n);
        false
    }
    let mut seen = HashSet::new();
    let mut stack = HashSet::new();
    for (a, _) in edges {
        if visit(a, &graph, &mut seen, &mut stack) {
            return true;
        }
    }
    false
}

/// Line number of `needle` within `content` (1-based), for lint messages.
pub(crate) fn line_no(needle: &str, content: &str) -> usize {
    let pos = content.find(needle).unwrap_or(0);
    content[..pos].lines().count() + 1
}

/// Collect `*.toml` files under `dir`.
pub(crate) fn collect_toml(dir: &Path, out: &mut Vec<PathBuf>) {
    if let Ok(entries) = std::fs::read_dir(dir) {
        for e in entries.filter_map(|e| e.ok()) {
            let p = e.path();
            if p.is_dir() {
                collect_toml(&p, out);
            } else if p.extension().map(|x| x == "toml").unwrap_or(false) {
                out.push(p);
            }
        }
    }
}

pub(crate) fn collect_rs(dir: &Path, out: &mut Vec<PathBuf>) {
    if let Ok(entries) = std::fs::read_dir(dir) {
        for e in entries.filter_map(|e| e.ok()) {
            let p = e.path();
            if p.is_dir() {
                collect_rs(&p, out);
            } else if p.extension().map(|x| x == "rs").unwrap_or(false) {
                out.push(p);
            }
        }
    }
}

/// Recursively collect every `.rs` source file under `dir`.
pub(crate) fn ui_rust_sources(dir: &Path, out: &mut Vec<PathBuf>) {
    if let Ok(entries) = std::fs::read_dir(dir) {
        for e in entries.filter_map(|e| e.ok()) {
            let p = e.path();
            if p.is_dir() {
                ui_rust_sources(&p, out);
            } else if p.extension().is_some_and(|ext| ext == "rs") {
                out.push(p);
            }
        }
    }
}

/// Collect every key of a parsed TOML document table as dotted flat paths.
pub(crate) fn ui_toml_keys(table: &toml::Table, prefix: &str, out: &mut Vec<String>) {
    for (k, v) in table {
        let path = if prefix.is_empty() {
            k.clone()
        } else {
            format!("{prefix}.{k}")
        };
        match v {
            toml::Value::Table(t) => ui_toml_keys(t, &path, out),
            _ => out.push(path),
        }
    }
}

/// The substring inside the balanced parentheses starting at `open` (points at the
/// first inner byte); string literals are skipped so parens inside them don't count.
pub(crate) fn paren_region(line: &str, open: usize) -> Option<String> {
    let bytes = line.as_bytes();
    let mut depth = 1usize;
    let mut i = open;
    let mut in_string = false;
    while i < bytes.len() {
        let b = bytes[i];
        if in_string {
            if b == b'\\' {
                i += 1;
            } else if b == b'"' {
                in_string = false;
            }
        } else if b == b'"' {
            in_string = true;
        } else if b == b'(' {
            depth += 1;
        } else if b == b')' {
            depth -= 1;
            if depth == 0 {
                return Some(line[open..i].to_string());
            }
        }
        i += 1;
    }
    None
}

/// Every double-quoted literal in `s`.
pub(crate) fn quoted_literals(s: &str) -> Vec<String> {
    let bytes = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'"' {
            let mut literal = String::new();
            i += 1;
            while i < bytes.len() {
                if bytes[i] == b'\\' && i + 1 < bytes.len() {
                    literal.push(bytes[i] as char);
                    i += 1;
                } else if bytes[i] == b'"' {
                    break;
                }
                literal.push(bytes[i] as char);
                i += 1;
            }
            out.push(literal);
        }
        i += 1;
    }
    out
}

/// Read a locale catalog directory (`data/locales/<tag>/`, M3-15 split): parse every
/// `*.toml` part and collect the flat `[messages]` leaf keys. Returns None on IO/parse
/// failure.
pub(crate) fn locale_message_keys(tag: &str) -> Option<Vec<String>> {
    let dir = root().join("data/locales").join(tag);
    let mut keys = Vec::new();
    for e in std::fs::read_dir(&dir).ok()?.flatten() {
        let path = e.path();
        if path.extension().map(|x| x == "toml").unwrap_or(false) {
            let raw = std::fs::read_to_string(&path).ok()?;
            let table: toml::Table = raw.parse().ok()?;
            if let Some(messages) = table.get("messages").and_then(|v| v.as_table()) {
                ui_toml_keys(messages, "", &mut keys);
            }
        }
    }
    Some(keys)
}
