// SPDX-License-Identifier: GPL-3.0-or-later

// M3-14 (800-line guard, RULE-MOD-002): the governor tree is split into one module per
// governor + `shared` helpers; `run` below is unchanged.
mod adr;
mod data;
mod deps;
mod docs;
mod errors;
mod events;
mod lints;
mod meta;
mod net;
mod regressions;
mod seams;
mod shared;
mod ui;

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use shared::*;
#[allow(unused_imports)]
use {
    adr::adr, data::data, deps::deps, docs::docs, errors::errors, events::events, lints::lints,
    meta::meta, net::net, regressions::regressions, seams::seams, ui::ui,
};

/// Workspace root (the crate manifest is <root>/xtask).
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .canonicalize()
        .unwrap_or_else(|_| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".."))
}

/// All governors, in tree order.
const ALL: &[&str] = &[
    "data",
    "errors",
    "events",
    "adr",
    "docs",
    "deps",
    "net",
    "lints",
    "perf",
    "ui",
    "meta",
    "seams",
    "regressions",
];

/// Run one governor, or all when `sub` is None. Non-zero exit if any fails.
pub fn run(sub: Option<&str>) -> ExitCode {
    let selected: Vec<&str> = match sub {
        Some(s) => vec![s],
        None => ALL.to_vec(),
    };
    let mut failed = false;
    for name in selected {
        let ok = match name {
            "data" => data(),
            "errors" => errors(),
            "events" => events(),
            "adr" => adr(),
            "docs" => docs(),
            "deps" => deps(),
            "net" => net(),
            // Enforced via CI lints / not yet applicable (no benches/UI code yet) — kept in the
            // tree so they can never be silently skipped later.
            "lints" => lints(),
            "perf" => {
                // budgets file is validated by `govern data`; here we assert the bench
                // harness exists (benches/ dir in at least one crate) so the CI `bench`
                // job has something to run. Measured budget comparison lands with M9.
                let crates = root().join("crates");
                let mut benches = 0usize;
                if let Ok(entries) = std::fs::read_dir(&crates) {
                    for c in entries.filter_map(|e| e.ok()) {
                        if c.path().join("benches").is_dir() {
                            benches += 1;
                        }
                    }
                }
                if benches > 0 {
                    println!(
                        "govern perf: PASS ({benches} crate(s) with benches/; budgets in data/perf-budgets.toml validated by govern data)"
                    );
                    true
                } else {
                    eprintln!(
                        "govern perf: FAIL: no crates/ benches/ found (criterion harness expected since M0.5)"
                    );
                    false
                }
            }
            "ui" => ui(),
            "meta" => meta(),
            "seams" => seams(),
            "regressions" => regressions(),
            other => {
                eprintln!("govern {other}: unknown governor");
                false
            }
        };
        if !ok {
            failed = true;
        }
    }
    if failed {
        eprintln!("govern: FAIL");
        ExitCode::FAILURE
    } else {
        println!("govern: PASS");
        ExitCode::SUCCESS
    }
}
