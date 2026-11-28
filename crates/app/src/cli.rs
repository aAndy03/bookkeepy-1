// SPDX-License-Identifier: GPL-3.0-or-later
//! CLI arguments (M3-36): `--profile <id>` opens that profile; `--import <path>`
//! forwards a file to the RUNNING instance (single instance, ADR-0016). The forwarding
//! payload is JSON written to the profile's inbox by the second process and read by
//! the first — local files only, no network (govern net).

use std::path::PathBuf;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use bookkeepy_core::EntityId;

use crate::error::AppError;

/// Parsed command line.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Args {
    /// `--profile <id>`: open this profile instead of the active one.
    pub profile: Option<EntityId>,
    /// `--import <path>`: hand this file to the running instance (or open it on boot).
    pub import: Option<PathBuf>,
}

impl Args {
    /// Parse argv (without the binary name). Unknown flags are an error (BK-APP-0002) —
    /// silent ignoring drifts the CLI.
    pub fn parse(argv: &[String]) -> Result<Self, AppError> {
        let mut args = Args::default();
        let mut i = 0;
        while i < argv.len() {
            match argv[i].as_str() {
                "--profile" => {
                    let v = argv
                        .get(i + 1)
                        .ok_or_else(|| AppError::Cli("--profile needs an id".into()))?;
                    args.profile = Some(
                        EntityId::from_str(v)
                            .map_err(|_| AppError::Cli(format!("bad profile id {v:?}")))?,
                    );
                    i += 2;
                }
                "--import" => {
                    let v = argv
                        .get(i + 1)
                        .ok_or_else(|| AppError::Cli("--import needs a path".into()))?;
                    args.import = Some(PathBuf::from(v));
                    i += 2;
                }
                other => return Err(AppError::Cli(format!("unknown argument {other:?}"))),
            }
        }
        Ok(args)
    }

    /// JSON payload for the inbox (forwarding to the running instance).
    pub fn encode_forwarded(&self) -> Result<String, AppError> {
        serde_json::to_string(self).map_err(|e| AppError::Cli(format!("encode: {e}")))
    }

    /// Decode an inbox payload.
    pub fn decode_forwarded(s: &str) -> Result<Self, AppError> {
        serde_json::from_str(s).map_err(|e| AppError::Cli(format!("decode: {e}")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn argv(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn parses_profile_and_import() {
        let id = EntityId::new();
        let a = Args::parse(&argv(&[
            "--profile",
            &id.to_string(),
            "--import",
            "x.bkimp",
        ]))
        .expect("parses");
        assert_eq!(a.profile, Some(id));
        assert_eq!(a.import, Some(PathBuf::from("x.bkimp")));
    }

    #[test]
    fn empty_argv_is_default() {
        assert_eq!(Args::parse(&[]).expect("ok"), Args::default());
    }

    #[test]
    fn unknown_flag_and_missing_value_are_errors() {
        assert!(Args::parse(&argv(&["--nope"])).is_err());
        assert!(Args::parse(&argv(&["--profile"])).is_err());
        assert!(Args::parse(&argv(&["--profile", "not-an-id"])).is_err());
    }

    #[test]
    fn forward_payload_roundtrips() {
        let id = EntityId::new();
        let a = Args {
            profile: Some(id),
            import: Some(PathBuf::from("in.csv")),
        };
        let s = a.encode_forwarded().expect("encode");
        let b = Args::decode_forwarded(&s).expect("decode");
        assert_eq!(a, b);
    }
}
