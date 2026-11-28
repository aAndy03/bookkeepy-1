// SPDX-License-Identifier: GPL-3.0-or-later
//! Theme scope index (`data/theme/index.toml`) — M3-14 per-token split.

use super::*;

const INDEX_RAW: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../data/theme/index.toml"
));

/// Scope index (`[meta]`): the shipped themes.
#[derive(Debug, Deserialize)]
pub(crate) struct IndexFile {
    pub(crate) meta: IndexMeta,
}

/// `[meta]` of the index file.
#[derive(Debug, Deserialize)]
pub(crate) struct IndexMeta {
    /// Theme ids shipped in this scope — must match the `colors.toml` theme tables.
    pub(crate) themes: Vec<Mode>,
}

pub(crate) fn index() -> &'static IndexFile {
    static FILE: OnceLock<IndexFile> = OnceLock::new();
    FILE.get_or_init(|| {
        toml::from_str(INDEX_RAW)
            .unwrap_or_else(|e| panic!("primary data theme/index.toml failed to parse: {e}"))
    })
}
