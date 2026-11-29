// SPDX-License-Identifier: GPL-3.0-or-later
//! govern data — primary-data validation + locale PARTS SSOT (M3-15).

use super::*;

/// `govern data` — every primary-data file parses and validates (RULE-DATA-001/002/003).
pub(super) fn data() -> bool {
    let mut ok = match bookkeepy_primary_data::validate_all() {
        Ok(()) => true,
        Err(e) => {
            eprintln!("govern data: FAIL: {e} ({})", e.code().as_str());
            false
        }
    };
    // M3-15: the locale PARTS consts in primary-data are the SSOT of part files — the
    // on-disk `data/locales/<tag>/` directories must match them exactly (no unlisted part,
    // no missing part).
    let locales_rs = root().join("crates/primary-data/src/locales.rs");
    let src = std::fs::read_to_string(&locales_rs).unwrap_or_default();
    let Some(start) = src.find("pub const EN_PARTS") else {
        eprintln!("govern data: FAIL: EN_PARTS not found in locales.rs");
        return false;
    };
    let Some(list_start) = src[start..].find("&[") else {
        eprintln!("govern data: FAIL: EN_PARTS list not found in locales.rs");
        return false;
    };
    let list = &src[start + list_start..];
    let list = &list[..list.find("];").map(|e| e + 2).unwrap_or(list.len())];
    let mut parts: Vec<String> = Vec::new();
    for line in list.lines() {
        let line = line.trim().trim_end_matches(',');
        if line.starts_with('"') && line.ends_with('"') {
            parts.push(line[1..line.len() - 1].to_string());
        }
    }
    if parts.is_empty() {
        eprintln!("govern data: FAIL: no parts parsed from EN_PARTS");
        return false;
    }
    for tag in ["en", "ro"] {
        let dir = root().join("data/locales").join(tag);
        let mut on_disk: Vec<String> = std::fs::read_dir(&dir)
            .map(|rd| {
                rd.flatten()
                    .filter_map(|e| {
                        let p = e.path();
                        (p.extension().map(|x| x == "toml").unwrap_or(false)).then(|| {
                            p.file_name()
                                .map(|n| n.to_string_lossy().to_string())
                                .unwrap_or_default()
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();
        on_disk.sort();
        let mut listed = parts.clone();
        listed.sort();
        if on_disk != listed {
            eprintln!(
                "govern data: FAIL: data/locales/{tag}/ on disk {on_disk:?} != EN_PARTS {listed:?} (M3-15 SSOT)"
            );
            ok = false;
        }
    }
    if ok {
        println!(
            "govern data: PASS ({} locale part files per locale match the PARTS SSOT)",
            parts.len()
        );
    }
    // Same SSOT check for the currencies catalog (data/currencies/, M3-14 split).
    let cur_rs = root().join("crates/primary-data/src/currencies.rs");
    let cur_src = std::fs::read_to_string(&cur_rs).unwrap_or_default();
    if let Some(start) = cur_src.find("pub const PARTS") {
        let list = &cur_src[start..];
        let list = &list[..list.find("];").map(|e| e + 2).unwrap_or(list.len())];
        let mut cur_parts: Vec<String> = Vec::new();
        if let Some(a) = list.find("&[") {
            let end = list[a..].find("];").map(|e| a + e).unwrap_or(list.len());
            let inner = &list[a + 2..end];
            let mut i = 0;
            let b = inner.as_bytes();
            while i < b.len() {
                if b[i] == b'"' {
                    let mut lit = String::new();
                    i += 1;
                    while i < b.len() && b[i] != b'"' {
                        lit.push(b[i] as char);
                        i += 1;
                    }
                    cur_parts.push(lit);
                }
                i += 1;
            }
        }
        let dir = root().join("data/currencies");
        let mut on_disk: Vec<String> = std::fs::read_dir(&dir)
            .map(|rd| {
                rd.flatten()
                    .filter_map(|e| {
                        let p = e.path();
                        (p.extension().map(|x| x == "toml").unwrap_or(false)).then(|| {
                            p.file_name()
                                .map(|n| n.to_string_lossy().to_string())
                                .unwrap_or_default()
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();
        on_disk.sort();
        let mut listed = cur_parts.clone();
        listed.sort();
        if on_disk != listed {
            eprintln!(
                "govern data: FAIL: data/currencies/ on disk {on_disk:?} != PARTS {listed:?}"
            );
            ok = false;
        } else if ok {
            println!(
                "govern data: PASS currencies: {} part files match the PARTS SSOT",
                listed.len()
            );
        }
    } else {
        eprintln!("govern data: FAIL: PARTS not found in currencies.rs");
        ok = false;
    }
    ok
}
