// SPDX-License-Identifier: GPL-3.0-or-later
//! govern ui check 3: inline i18n contract (en/ro parity + used keys).

use super::super::*;

/// Check 3 — inline i18n contract: en/ro parity + used keys exist. Returns (ok, used).
pub(crate) fn ui_i18n_keys() -> (bool, usize) {
    let en = match locale_message_keys("en") {
        Some(v) => v,
        None => {
            eprintln!("govern ui: FAIL: cannot read/parse data/locales/en/ parts");
            return (false, 0);
        }
    };
    let ro = match locale_message_keys("ro") {
        Some(v) => v,
        None => {
            eprintln!("govern ui: FAIL: cannot read/parse data/locales/ro/ parts");
            return (false, 0);
        }
    };
    let mut ok = true;
    // The catalogs are `[messages]` tables — keys are already collected flat above.
    let (mut en_keys, mut ro_keys) = (en, ro);
    en_keys.sort_unstable();
    ro_keys.sort_unstable();
    if en_keys != ro_keys {
        eprintln!("govern ui: FAIL: locale key parity broken (en vs ro differs)");
        for k in en_keys.iter().filter(|k| !ro_keys.contains(k)).take(10) {
            eprintln!("govern ui:   only in en: {k}");
        }
        for k in ro_keys.iter().filter(|k| !en_keys.contains(k)).take(10) {
            eprintln!("govern ui:   only in ro: {k}");
        }
        ok = false;
    }
    // Inline uses: every "gallery.*" literal, and every quoted tr(...) argument.
    let mut sources = Vec::new();
    ui_rust_sources(&root().join("gallery/src"), &mut sources);
    ui_rust_sources(&root().join("crates/ui/src"), &mut sources);
    let (mut used_count, mut missing) = (0usize, Vec::<String>::new());
    for path in &sources {
        let src = match std::fs::read_to_string(path) {
            Ok(s) => s,
            Err(_) => continue,
        };
        for (idx, line) in src.lines().enumerate() {
            // Every quoted literal on the line (needed for the `gallery.*` rule).
            let mut quotes: Vec<String> = Vec::new();
            let bytes = line.as_bytes();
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
                    quotes.push(literal);
                }
                i += 1;
            }
            // Quoted literals passed to a `tr(...)` call: only the ones INSIDE its
            // parens count (element ids like "doc" on the same line are not keys).
            let mut tr_args: Vec<String> = Vec::new();
            for (pos, _) in line.match_indices("tr(") {
                if pos != 0 && line.as_bytes()[pos - 1].is_ascii_alphanumeric() {
                    continue;
                }
                let Some(region) = paren_region(line, pos + 2) else {
                    continue;
                };
                tr_args.extend(quoted_literals(&region));
            }
            let check = |key: &str, used: &mut usize, missing: &mut Vec<String>| {
                // Fragments used in concat!/format! key builders end with '.' or carry
                // a '{' placeholder — they are prefixes, not keys (the full keys they
                // build, e.g. `gallery.section.widget.<id>`, are validated by the
                // widget-registry check against both locales).
                if key.is_empty() || key.contains(' ') || key.ends_with('.') || key.contains('{') {
                    return;
                }
                *used += 1;
                if !en_keys.contains(&key.to_string()) || !ro_keys.contains(&key.to_string()) {
                    missing.push(format!("{}:{}: {key}", path.display(), idx + 1));
                }
            };
            for q in quotes {
                if q.starts_with("gallery.") {
                    check(&q, &mut used_count, &mut missing);
                }
            }
            for q in tr_args {
                check(&q, &mut used_count, &mut missing);
            }
        }
    }
    if !missing.is_empty() {
        missing.sort_unstable();
        missing.dedup();
        eprintln!("govern ui: FAIL: i18n keys used in code but missing from locales:");
        for m in missing.iter().take(20) {
            eprintln!("govern ui:   {m}");
        }
        if missing.len() > 20 {
            eprintln!("govern ui:   ... and {} more", missing.len() - 20);
        }
        ok = false;
    }
    (ok, used_count)
}
