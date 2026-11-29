// SPDX-License-Identifier: GPL-3.0-or-later
//! Single instance (M3-28, ADR-0016): the first launch acquires the profile lock
//! (`storage::lock`, BK-STORE-0004 on conflict). A second launch with the same profile
//! writes its argv to the profile's inbox file and exits 0 — the running instance
//! polls the inbox, focuses its window, and handles the forwarded args (e.g. --import).
//! Local files only; no network (govern net).

use std::fs;
use std::path::{Path, PathBuf};

use bookkeepy_storage::{InstanceLock, StorageError, acquire_instance_lock as lock_acquire};

use crate::cli::Args;
use crate::error::AppError;

/// Inbox file name inside the profile root.
pub const INBOX: &str = "instance.inbox.json";

/// What this process became.
pub enum Instance {
    /// We hold the lock — we are the primary instance.
    Primary(InstanceLock),
    /// Another instance holds it — we forwarded `args` to its inbox and must exit 0.
    Forwarded(Args),
}

/// Enter single-instance mode for `profile_root`: acquire the lock, or forward.
pub fn enter(profile_root: &Path, args: &Args) -> Result<Instance, AppError> {
    match lock_acquire(profile_root) {
        Ok(lock) => Ok(Instance::Primary(lock)),
        Err(StorageError::LockHeld) => {
            write_inbox(profile_root, args)?;
            Ok(Instance::Forwarded(args.clone()))
        }
        Err(e) => Err(e.into()),
    }
}

/// The inbox path for a profile root.
pub fn inbox_path(profile_root: &Path) -> PathBuf {
    profile_root.join(INBOX)
}

/// Write the forwarding payload (atomic: temp + rename, so the reader never sees a
/// partial file).
pub fn write_inbox(profile_root: &Path, args: &Args) -> Result<(), AppError> {
    let payload = args.encode_forwarded()?;
    let path = inbox_path(profile_root);
    let tmp = profile_root.join("instance.inbox.json.tmp");
    fs::write(&tmp, payload).map_err(|source| AppError::Io {
        path: tmp.clone(),
        source,
    })?;
    fs::rename(&tmp, &path).map_err(|source| AppError::Io { path, source })?;
    Ok(())
}

/// Read + consume the inbox (returns `None` when absent). Called by the primary
/// instance on its poll tick / window focus.
pub fn read_inbox(profile_root: &Path) -> Result<Option<Args>, AppError> {
    let path = inbox_path(profile_root);
    match fs::read_to_string(&path) {
        Ok(s) => {
            fs::remove_file(&path).map_err(|source| AppError::Io {
                path: path.clone(),
                source,
            })?;
            Ok(Some(Args::decode_forwarded(&s)?))
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(source) => Err(AppError::Io { path, source }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn second_lock_on_same_root_is_lockheld_and_forwards() {
        let dir = tempfile::tempdir().expect("tempdir");
        let root = dir.path().join("profile");
        fs::create_dir_all(&root).expect("mkdir");
        let args = Args {
            profile: None,
            import: Some(PathBuf::from("x.csv")),
        };
        match enter(&root, &args).expect("first is primary") {
            Instance::Primary(lock) => {
                // While held, a second enter must forward (and write the inbox).
                match enter(&root, &args).expect("second forwards") {
                    Instance::Forwarded(f) => assert_eq!(f, args),
                    Instance::Primary(_) => panic!("second acquire must not win"),
                }
                let read = read_inbox(&root).expect("read inbox");
                assert_eq!(read, Some(args));
                assert!(read_inbox(&root).expect("gone").is_none());
                drop(lock); // release
            }
            Instance::Forwarded(_) => panic!("first must be primary"),
        }
        // After release, a new acquire wins again.
        assert!(matches!(
            enter(&root, &Args::default()).expect("re-acquire"),
            Instance::Primary(_)
        ));
    }

    #[test]
    fn inbox_roundtrip_and_missing() {
        let dir = tempfile::tempdir().expect("tempdir");
        assert!(read_inbox(dir.path()).expect("none").is_none());
        let args = Args::default();
        write_inbox(dir.path(), &args).expect("write");
        assert_eq!(read_inbox(dir.path()).expect("read"), Some(args));
    }
}
