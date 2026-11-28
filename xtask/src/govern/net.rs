// SPDX-License-Identifier: GPL-3.0-or-later
//! govern net — network allowlist.

use super::*;

/// `govern net` — no hardcoded URLs in source outside the HTTP-allowlisted crates
/// (RULE-NET-001, ADR-0011: only updater/rates talk to the network, allowlisted hosts only).
pub(super) fn net() -> bool {
    let http_allowed_pkgs = ["bookkeepy-updater", "bookkeepy-rates"];
    let mut ok = true;
    let crates = root().join("crates");
    if let Ok(entries) = std::fs::read_dir(&crates) {
        for c in entries.filter_map(|e| e.ok()) {
            let crate_name_file = c.path().join("Cargo.toml");
            let pkg_name = std::fs::read_to_string(&crate_name_file)
                .ok()
                .and_then(|c| {
                    c.lines().find(|l| l.starts_with("name = ")).map(|l| {
                        l.trim_start_matches("name = ")
                            .trim_matches('"')
                            .to_string()
                    })
                })
                .unwrap_or_default();
            if http_allowed_pkgs.contains(&pkg_name.as_str()) {
                continue;
            }
            let mut rs_files = Vec::new();
            collect_rs(&c.path().join("src"), &mut rs_files);
            for f in rs_files {
                if let Ok(content) = std::fs::read_to_string(&f) {
                    for line in content.lines() {
                        let t = line.trim_start();
                        if t.starts_with("//") {
                            continue; // comments may reference docs URLs
                        }
                        // the canonical repo URL is allowed anywhere: it is a label
                        // (About screen, bug-report links), never a network request
                        if t.contains("https://github.com/aAndy03/bookkeepy-1") {
                            continue;
                        }
                        if t.contains("://") {
                            eprintln!(
                                "govern net: FAIL: {} contains a URL outside allowlisted crates: {t}",
                                f.display()
                            );
                            ok = false;
                        }
                    }
                }
            }
        }
    }
    if ok {
        println!("govern net: PASS");
    }
    ok
}
