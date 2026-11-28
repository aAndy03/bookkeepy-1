// SPDX-License-Identifier: GPL-3.0-or-later
//! govern deps — dependency graph edges/cycles.

use super::*;

/// `govern deps` — dependency direction (RULE-ARCH-001) + no cycles + HTTP allowlist
/// (RULE-NET-001: only `updater`/`rates` crates may depend on HTTP stacks).
pub(super) fn deps() -> bool {
    let output = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()))
        .args(["metadata", "--format-version", "1"])
        .current_dir(root())
        .output();
    let output = match output {
        Ok(o) if o.status.success() => o,
        Ok(o) => {
            eprintln!(
                "govern deps: FAIL: cargo metadata failed: {}",
                String::from_utf8_lossy(&o.stderr)
            );
            return false;
        }
        Err(e) => {
            eprintln!("govern deps: FAIL: cannot run cargo: {e}");
            return false;
        }
    };
    let meta: serde_json::Value = match serde_json::from_slice(&output.stdout) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("govern deps: FAIL: cannot parse cargo metadata: {e}");
            return false;
        }
    };
    let packages = meta["packages"].as_array().cloned().unwrap_or_default();
    let workspace_members: Vec<String> = meta["workspace_members"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|v| v.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default();
    let name_to_pkg: std::collections::HashMap<&str, &serde_json::Value> = packages
        .iter()
        .filter_map(|p| p["name"].as_str().map(|n| (n, p)))
        .collect();
    let id_to_name: std::collections::HashMap<&str, &str> = packages
        .iter()
        .filter_map(|p| Some((p["id"].as_str()?, p["name"].as_str()?)))
        .collect();

    // HTTP crates that only updater/rates may use.
    const HTTP_CRATES: &[&str] = &["ureq", "reqwest", "hyper", "isahc", "attohttpc"];
    let http_allowed_pkgs = ["bookkeepy-updater", "bookkeepy-rates"];

    // Allowed workspace-internal edges (doc 03 dependency direction, RULE-ARCH-001;
    // `xtask new-crate` reminds to extend this map).
    let mut allowed: std::collections::HashMap<&str, Vec<&str>> = std::collections::HashMap::new();
    allowed.insert("bookkeepy-core", vec![]);
    allowed.insert("bookkeepy-build-info", vec![]);
    allowed.insert("bookkeepy-contracts", vec!["bookkeepy-core"]);
    allowed.insert(
        "bookkeepy-bus",
        vec!["bookkeepy-core", "bookkeepy-contracts"],
    );
    allowed.insert(
        "bookkeepy-diagnostics",
        vec![
            "bookkeepy-core",
            "bookkeepy-build-info",
            "bookkeepy-contracts",
        ],
    );
    allowed.insert("bookkeepy-logging", vec![]);
    allowed.insert("bookkeepy-profile", vec!["bookkeepy-core"]);
    allowed.insert(
        "bookkeepy-i18n",
        vec!["bookkeepy-core", "bookkeepy-primary-data"],
    );
    allowed.insert("bookkeepy-primary-data", vec!["bookkeepy-core"]);
    allowed.insert(
        "bookkeepy-shared",
        vec![
            "bookkeepy-core",
            "bookkeepy-contracts",
            "bookkeepy-bus",
            "bookkeepy-storage",
        ],
    );
    allowed.insert(
        "bookkeepy-ledger",
        vec![
            "bookkeepy-core",
            "bookkeepy-contracts",
            "bookkeepy-bus",
            "bookkeepy-storage",
            "bookkeepy-primary-data",
            "bookkeepy-shared",
        ],
    );
    allowed.insert(
        "bookkeepy-storage",
        vec![
            "bookkeepy-core",
            "bookkeepy-contracts",
            "bookkeepy-bus",
            "bookkeepy-profile",
            "bookkeepy-primary-data",
            "bookkeepy-logging",
            "bookkeepy-diagnostics",
        ],
    );
    allowed.insert(
        "bookkeepy-app-services",
        vec![
            "bookkeepy-core",
            "bookkeepy-contracts",
            "bookkeepy-bus",
            "bookkeepy-storage",
            "bookkeepy-ledger",
            "bookkeepy-shared",
            "bookkeepy-profile",
        ],
    );
    // The UI layer (RULE-UI-004): app-services' api (presenters), contracts, and the
    // data layers. The M3 scaffold uses core + primary-data (+ gpui-kit, external).
    allowed.insert(
        "bookkeepy-ui",
        vec![
            "bookkeepy-core",
            "bookkeepy-contracts",
            "bookkeepy-primary-data",
            "bookkeepy-i18n",
            "bookkeepy-app-services",
        ],
    );
    // The app binary: the TOP layer — composes every layer (doc 03); nothing depends
    // on it. M3-C.
    allowed.insert(
        "bookkeepy-app",
        vec![
            "bookkeepy-core",
            "bookkeepy-contracts",
            "bookkeepy-primary-data",
            "bookkeepy-build-info",
            "bookkeepy-bus",
            "bookkeepy-profile",
            "bookkeepy-logging",
            "bookkeepy-diagnostics",
            "bookkeepy-storage",
            "bookkeepy-shared",
            "bookkeepy-ledger",
            "bookkeepy-app-services",
            "bookkeepy-i18n",
            "bookkeepy-ui",
        ],
    );
    // The gallery harness: the ui crate (the one component set) + the data layers
    // for locale/theme/shortcut source material — never app-services (demo-only UI).
    allowed.insert(
        "bookkeepy-gallery",
        vec![
            "bookkeepy-core",
            "bookkeepy-ui",
            "bookkeepy-primary-data",
            "bookkeepy-i18n",
        ],
    );
    allowed.insert(
        "xtask",
        vec![
            "bookkeepy-core",
            "bookkeepy-primary-data",
            "bookkeepy-build-info",
            "bookkeepy-profile",
        ],
    );

    let mut ok = true;
    let mut edges: Vec<(&str, &str)> = Vec::new();
    for member in &workspace_members {
        let pkg = match id_to_name
            .get(member.as_str())
            .and_then(|n| name_to_pkg.get(n))
        {
            Some(p) => p,
            None => continue,
        };
        let name = pkg["name"].as_str().unwrap_or("");
        for dep in pkg["dependencies"].as_array().cloned().unwrap_or_default() {
            let dep_name = dep["name"].as_str().unwrap_or("");
            let dep_pkg_name = dep["rename"].as_str().unwrap_or(dep_name);
            if HTTP_CRATES.contains(&dep_pkg_name) && !http_allowed_pkgs.contains(&name) {
                eprintln!(
                    "govern deps: FAIL: {name} depends on HTTP crate {dep_pkg_name} (RULE-NET-001)"
                );
                ok = false;
            }
            if let Some(target) = name_to_pkg.get(dep_pkg_name) {
                let target_name = target["name"].as_str().unwrap_or("");
                if workspace_members
                    .iter()
                    .any(|m| id_to_name.get(m.as_str()) == Some(&target_name))
                {
                    edges.push((name, target_name));
                    match allowed.get(name) {
                        Some(list) if list.contains(&target_name) => {}
                        _ => {
                            eprintln!(
                                "govern deps: FAIL: disallowed edge {name} -> {target_name} (RULE-ARCH-001)"
                            );
                            ok = false;
                        }
                    }
                }
            }
        }
    }
    // cycle check on workspace edges
    if has_cycle(&edges) {
        eprintln!("govern deps: FAIL: dependency cycle detected: {edges:?}");
        ok = false;
    }
    if ok {
        println!("govern deps: PASS ({} workspace edges)", edges.len());
    }
    ok
}
