// SPDX-License-Identifier: GPL-3.0-or-later
//! govern lints — SPDX, RULE-REF-001, M3-13 token-only ui styling, M3-14 800-line cap.

use super::*;

/// `govern lints` — SPDX license header on every Rust source file (GPL-3.0-or-later,
/// round-4 item 6); clippy -D warnings itself is enforced by `xtask check`/CI.
pub(super) fn lints() -> bool {
    let mut rs_files = Vec::new();
    for c in ["crates", "xtask"] {
        collect_rs(&root().join(c), &mut rs_files);
    }
    // build.rs files too
    for c in std::fs::read_dir(root().join("crates"))
        .into_iter()
        .flatten()
        .flatten()
    {
        let b = c.path().join("build.rs");
        if b.is_file() {
            rs_files.push(b);
        }
    }
    let mut ok = true;
    for f in &rs_files {
        let content = std::fs::read_to_string(f).unwrap_or_default();
        let head: String = content.lines().take(3).collect::<Vec<_>>().join("\n");
        if !head.contains("SPDX-License-Identifier: GPL-3.0-or-later") {
            eprintln!(
                "govern lints: FAIL: {} is missing the SPDX header",
                f.display()
            );
            ok = false;
        }
        // RULE-REF-001: build inputs must be TRACKED — include_str!/include_bytes! may
        // never point into the gitignored references/ dir (it exists only on machines
        // that downloaded the skills; a fresh clone must compile).
        for line in content.lines() {
            if (line.contains("include_str!") || line.contains("include_bytes!"))
                && line.contains("references/")
            {
                eprintln!(
                    "govern lints: FAIL (RULE-REF-001): {} embeds a file from gitignored references/ — vendor it into a tracked path",
                    f.display()
                );
                ok = false;
            }
        }
        // M3-13 (RULE-UI-005): the ui crate styles ONLY via tokens — no hardcoded colors
        // or font families in code (comments stripped). Hex literals, rgb()/hsla() not
        // via the role_hsla/prim_hsla token accessors, and font_family("...") literals
        // are all forbidden in crates/ui/src.
        if f.starts_with(root().join("crates/ui")) {
            for line in content.lines() {
                let code = match line.find("//") {
                    Some(i) => &line[..i],
                    None => line,
                };
                let bad_hex = {
                    let b = code.as_bytes();
                    let mut i = 0;
                    let mut found = false;
                    while i + 7 <= b.len() {
                        if b[i] == b'#' && b[i + 1..i + 7].iter().all(|c| c.is_ascii_hexdigit()) {
                            found = true;
                            break;
                        }
                        i += 1;
                    }
                    found
                };
                let has_raw_color_fn = ["rgb(", "hsla(\"", "Rgba"].iter().any(|pat| {
                    code.match_indices(pat).any(|(i, _)| {
                        i == 0
                            || !code.as_bytes()[i - 1].is_ascii_alphanumeric()
                                && code.as_bytes()[i - 1] != b'_'
                    })
                });
                if bad_hex || has_raw_color_fn || code.contains("font_family(\"") {
                    eprintln!(
                        "govern lints: FAIL (M3-13/RULE-UI-005): {}:{}: hardcoded color/font in ui crate — use data/theme tokens via role_hsla/prim_hsla/typography",
                        f.display(),
                        line_no(code, &content)
                    );
                    ok = false;
                }
            }
        }
        // M3-14 (RULE-DATA-005 / RULE-MOD-002): no source or primary-data file may
        // exceed 800 lines — split it into a folder of parts (the armed split rule).
        let line_count = content.lines().count();
        if line_count > 800 {
            eprintln!(
                "govern lints: FAIL (M3-14): {} has {line_count} lines > 800 — split it (RULE-DATA-005)",
                f.display()
            );
            ok = false;
        }
    }
    // Same 800-line cap for primary data files (data/**/*.toml) — M3-15 split the locale
    // catalogs under it.
    let mut data_files = Vec::new();
    collect_toml(&root().join("data"), &mut data_files);
    for f in &data_files {
        let content = std::fs::read_to_string(f).unwrap_or_default();
        let line_count = content.lines().count();
        if line_count > 800 {
            eprintln!(
                "govern lints: FAIL (M3-14): {} has {line_count} lines > 800 — split it into a directory of parts (RULE-DATA-005)",
                f.display()
            );
            ok = false;
        }
    }
    if ok {
        println!(
            "govern lints: PASS ({} rust files carry SPDX GPL-3.0-or-later; clippy -D warnings enforced by xtask check; ui crate token-only styling + 800-line cap enforced)",
            rs_files.len()
        );
    }
    ok
}
