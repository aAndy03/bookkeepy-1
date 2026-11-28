// SPDX-License-Identifier: GPL-3.0-or-later
//! govern errors — error registry checks.

/// `govern errors` — registry format/uniqueness/area-match + every code used in code is registered.
pub(super) fn errors() -> bool {
    let r = bookkeepy_primary_data::validate_all();
    match r {
        Ok(()) => {
            println!("govern errors: PASS");
            true
        }
        Err(e) => {
            eprintln!("govern errors: FAIL: {e}");
            false
        }
    }
}
