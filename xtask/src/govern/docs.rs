// SPDX-License-Identifier: GPL-3.0-or-later
//! govern docs — markdown link integrity.

use super::*;

/// `govern docs` — the docs index lists every doc file, and relative .md links resolve
/// (RULE-DOC-001: one canonical place per topic, links instead of duplication).
pub(super) fn docs() -> bool {
    let docs_dir = root().join("docs");
    let mut ok = true;
    let mut md_files: Vec<PathBuf> = Vec::new();
    collect_md(&docs_dir, &mut md_files);
    collect_md(&root().join("data"), &mut md_files);
    md_files.push(root().join("README.md"));
    for f in &md_files {
        let content = match std::fs::read_to_string(f) {
            Ok(c) => c,
            Err(_) => continue,
        };
        // scan markdown links [text](target.md)
        let mut rest = content.as_str();
        while let Some(start) = rest.find("](") {
            let after = &rest[start + 2..];
            if let Some(end) = after.find(')') {
                let target = &after[..end];
                if target.ends_with(".md") || target.contains(".md#") {
                    let path_part = target.split('#').next().unwrap_or(target);
                    if !path_part.is_empty() && !path_part.starts_with("http") {
                        let resolved = f.parent().unwrap_or(&docs_dir).join(path_part);
                        if !resolved.exists() {
                            eprintln!("govern docs: FAIL: {}: broken link {target}", f.display());
                            ok = false;
                        }
                    }
                }
                rest = &after[end..];
            } else {
                break;
            }
        }
    }
    // index lists all numbered docs
    if let Ok(index) = std::fs::read_to_string(docs_dir.join("README.md")) {
        for n in 1..=11 {
            let name = format!("{n:02}-");
            if !index.contains(&name) {
                eprintln!("govern docs: FAIL: docs/README.md does not index doc {name}…");
                ok = false;
            }
        }
    }
    if ok {
        println!("govern docs: PASS ({} md files scanned)", md_files.len());
    }
    ok
}
