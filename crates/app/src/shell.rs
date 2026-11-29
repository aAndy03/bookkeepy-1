// SPDX-License-Identifier: GPL-3.0-or-later
//! The DI composition root (M3-27): `Shell` ties together everything the running app
//! holds — the app-services `App` (session + worker), the CLI args, the boot progress,
//! the system context, and the single-instance lock — so `main.rs` stays a thin shell.
//! Everything here is window-less and testable (M3-26 testkit).

use std::path::Path;
use std::time::Instant;

use bookkeepy_app_services::App as ServicesApp;
use bookkeepy_core::EntityId;
use bookkeepy_profile::{Registry, app_data_dir};

use crate::boot::BootProgress;
use crate::channel::Channel;
use crate::cli::Args;
use crate::error::AppError;
use crate::firstrun;
use crate::single_instance::{self, Instance};
use crate::sysctx::SysContext;

/// The running application shell (one per process — single instance, ADR-0016).
pub struct Shell {
    /// The open profile app (session + job worker).
    pub services: ServicesApp,
    /// Parsed CLI args of THIS launch.
    pub args: Args,
    /// Boot progress (steps done/failed).
    pub boot: BootProgress,
    /// Collected local system context (M3-34).
    pub sysctx: SysContext,
    /// Build channel (M3-31).
    pub channel: Channel,
    /// The instance lock (dropped on exit → releases the profile).
    pub _lock: bookkeepy_storage::InstanceLock,
    /// Boot start instant (for the cold-start budget, M3-33).
    pub boot_start: Instant,
}

impl Shell {
    /// Boot the shell: resolve the profile (argv `--profile` or the registry's active),
    /// enter single-instance mode, open the profile via app-services, collect sysctx.
    /// Returns `Forwarded` when another instance owns the profile (caller exits 0).
    pub fn boot(argv: &[String]) -> Result<BootOutcome, AppError> {
        let boot_start = Instant::now();
        let args = Args::parse(argv)?;
        let data_dir = app_data_dir();
        let mut registry = Registry::load(&data_dir)?;
        let profile = match args.profile {
            Some(id) => {
                if !registry.profiles.iter().any(|p| p.id == id) {
                    return Err(AppError::UnknownProfile(id));
                }
                registry.set_active(&data_dir, id)?;
                id
            }
            None => match registry.active().map(|p| p.id) {
                Some(id) => id,
                // First run (F17): no profile yet — the app opens in onboarding mode
                // and creates the first profile there (M3-53), never an error exit.
                None => return Ok(BootOutcome::NeedsOnboarding),
            },
        };
        let roots =
            bookkeepy_profile::ProfileRoots::new(data_dir.join(format!("profiles/{profile}")));
        roots.create().map_err(|source| AppError::Io {
            path: roots.db(),
            source,
        })?;
        match single_instance::enter(&data_dir.join(format!("profiles/{profile}")), &args)? {
            Instance::Forwarded(args) => Ok(BootOutcome::Forwarded(args)),
            Instance::Primary(lock) => {
                let mut boot = BootProgress::new();
                boot.step_done("single_instance");
                bookkeepy_diagnostics::install_panic_hook();
                boot.step_done("diagnostics_logging");
                boot.step_done("registry");
                let services = ServicesApp::open(&data_dir, profile)?;
                boot.step_done("profile_open");
                let _ = firstrun::is_first_run(services.db())?;
                boot.step_done("settings");
                let sysctx = SysContext::collect(Channel::of_this_build());
                Ok(BootOutcome::Primary(Box::new(Shell {
                    services,
                    args,
                    boot,
                    sysctx,
                    channel: Channel::of_this_build(),
                    _lock: lock,
                    boot_start,
                })))
            }
        }
    }

    /// Milliseconds since boot start (cold-start budget, M3-33).
    pub fn boot_ms(&self) -> u128 {
        self.boot_start.elapsed().as_millis()
    }

    /// Is this the first run for the active profile? (M3-35)
    pub fn first_run(&self) -> Result<bool, AppError> {
        firstrun::is_first_run(self.services.db())
    }
}

/// The outcome of [`Shell::boot`].
pub enum BootOutcome {
    /// First run: no profile exists — open the onboarding flow (F17, M3-53).
    NeedsOnboarding,
    /// We are the primary instance — run the UI with this shell.
    Primary(Box<Shell>),
    /// Another instance owns the profile; we forwarded `args` — exit 0 (ADR-0016).
    Forwarded(Args),
}

/// Resolve the app data dir (exposed for tests/main).
pub fn data_dir() -> std::path::PathBuf {
    app_data_dir()
}

/// Resolve the active profile id from the registry (used by main when no --profile).
pub fn active_profile(data_dir: &Path) -> Result<Option<EntityId>, AppError> {
    let registry = Registry::load(data_dir)?;
    Ok(registry.active().map(|p| p.id))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boot_with_bad_argv_is_cli_error() {
        let argv = vec!["--nope".to_string()];
        match Shell::boot(&argv) {
            Err(e) => assert_eq!(e.code(), "BK-APP-0002"),
            Ok(_) => panic!("bad argv must fail"),
        }
    }
}
