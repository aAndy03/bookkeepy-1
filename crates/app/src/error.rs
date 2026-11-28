// SPDX-License-Identifier: GPL-3.0-or-later
//! Errors of the app shell — registered BK-codes (RULE-ERR-002). BK-APP-0001 is the
//! fatal/crash code (copy-diagnostic, RULE-ERR-005); BK-APP-0002 is CLI misuse.

use bookkeepy_core::EntityId;

/// Errors the app binary can produce.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    /// CLI arguments invalid (BK-APP-0002).
    #[error("bad arguments: {0}")]
    Cli(String),
    /// Profile id from argv is unknown (BK-APP-0002).
    #[error("unknown profile id {0} (BK-APP-0002)")]
    UnknownProfile(EntityId),
    /// Another instance holds the profile lock (pass-through BK-STORE-0004, ADR-0016).
    #[error(transparent)]
    Store(#[from] bookkeepy_storage::StorageError),
    /// Profile registry failure.
    #[error(transparent)]
    Profile(#[from] bookkeepy_profile::ProfileError),
    /// App-services failure (session boot).
    #[error(transparent)]
    Services(#[from] bookkeepy_app_services::AppError),
    /// IO failure (inbox write etc.).
    #[error("io {path}: {source}")]
    Io {
        /// Path involved.
        path: std::path::PathBuf,
        /// Underlying error.
        source: std::io::Error,
    },
}

impl AppError {
    /// The registered BK-code (RULE-ERR-002).
    pub fn code(&self) -> &'static str {
        match self {
            AppError::Cli(_) | AppError::UnknownProfile(_) => "BK-APP-0002",
            AppError::Store(e) => e.code(),
            AppError::Profile(e) => e.code(),
            AppError::Services(e) => e.code(),
            AppError::Io { .. } => "BK-APP-0001",
        }
    }
}
