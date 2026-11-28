// SPDX-License-Identifier: GPL-3.0-or-later
//! govern adr — ADR registry checks.

use super::*;

/// `govern adr` — ADRs are numbered sequentially, have a Status, and supersede-links resolve.
pub(super) fn adr() -> bool {
    let dir = root().join("docs/adr");
    let mut nums: Vec<u32> = Vec::new();
    let mut ok = true;
    let mut entries = match std::fs::read_dir(&dir) {
        Ok(e) => e.filter_map(|e| e.ok()).collect::<Vec<_>>(),
        Err(_) => {
            eprintln!("govern adr: FAIL: cannot read {}", dir.display());
            return false;
        }
    };
    entries.sort_by_key(|e| e.file_name());
    let mut contents: Vec<String> = Vec::new();
    for e in &entries {
        let name = e.file_name().to_string_lossy().to_string();
        if let Some(rest) = name.strip_prefix("ADR-") {
            let num: Option<u32> = rest.split('-').next().and_then(|s| s.parse().ok());
            match num {
                Some(n) => {
                    nums.push(n);
                    // only numbered ADRs are checked for Status/supersede links (not template.md)
                    if let Ok(c) = std::fs::read_to_string(e.path()) {
                        contents.push(c);
                    }
                }
                None => {
                    eprintln!("govern adr: FAIL: bad ADR file name {name}");
                    ok = false;
                }
            }
        }
    }
    let mut expected: Vec<u32> = (1..=nums.len() as u32).collect();
    expected.retain(|n| nums.contains(n));
    nums.sort_unstable();
    if nums != expected || nums.is_empty() {
        eprintln!("govern adr: FAIL: ADR numbers not sequential: {nums:?}");
        ok = false;
    }
    for c in &contents {
        if !c.contains("- **Status:**") {
            eprintln!("govern adr: FAIL: ADR missing Status line");
            ok = false;
        }
        let mut rest: &str = c;
        while let Some(idx) = rest.find("superseded by ADR-") {
            let tail = &rest[idx + "superseded by ADR-".len()..];
            let target: String = tail.chars().take(4).collect();
            if target.parse::<u32>().is_err() || !nums.contains(&target.parse().unwrap_or(0)) {
                eprintln!("govern adr: FAIL: supersede target ADR-{target} does not exist");
                ok = false;
            }
            rest = &tail[4..];
        }
    }
    if ok {
        println!("govern adr: PASS ({} ADRs)", nums.len());
    }
    ok
}
