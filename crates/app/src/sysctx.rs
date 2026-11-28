// SPDX-License-Identifier: GPL-3.0-or-later
//! System-context collection (M3-34, doc 08): the app collects the local context it
//! needs to behave correctly on THIS machine — OS/arch, CPU cores, timezone, channel,
//! and (filled at window level by gpui) displays/DPI/scale. Everything is LOCAL-ONLY
//! (govern net: no network), listed in Settings, and included in diagnostic bundles.
//! Pure data + collection here; no UI.

use bookkeepy_diagnostics::{DiagnosticBundle, DiagnosticEntry, Severity};
use serde::Serialize;

use crate::channel::Channel;

/// The collected local system context.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SysContext {
    /// OS family (`std::env::consts::OS`).
    pub os: &'static str,
    /// CPU architecture.
    pub arch: &'static str,
    /// Logical CPU cores available to the process.
    pub cpu_cores: usize,
    /// IANA timezone of the machine (jiff tzdb — primary data as a dependency).
    pub tz: String,
    /// Build channel (dev/release).
    pub channel: &'static str,
    /// Displays attached (filled by the window layer; empty headless).
    pub displays: Vec<String>,
}

impl SysContext {
    /// Collect the local context (no I/O beyond the tz database, no network).
    pub fn collect(channel: Channel) -> Self {
        let tz = jiff::tz::TimeZone::system()
            .iana_name()
            .unwrap_or("UTC")
            .to_string();
        Self {
            os: std::env::consts::OS,
            arch: std::env::consts::ARCH,
            cpu_cores: std::thread::available_parallelism()
                .map(|n| n.get())
                .unwrap_or(1),
            tz,
            channel: match channel {
                Channel::Dev => "dev",
                Channel::Release => "release",
            },
            displays: Vec::new(),
        }
    }

    /// Attach the display list (called by the window layer once gpui reports them).
    pub fn with_displays(mut self, displays: Vec<String>) -> Self {
        self.displays = displays;
        self
    }

    /// Add this context to a diagnostic bundle (M3-34 guard: bundle content test).
    pub fn add_to_bundle(&self, bundle: DiagnosticBundle) -> DiagnosticBundle {
        bundle.push(
            DiagnosticEntry::new("sysctx", Severity::Info, "local system context (doc 08)")
                .with("os", self.os)
                .with("arch", self.arch)
                .with("cpu_cores", self.cpu_cores.to_string())
                .with("tz", self.tz.clone())
                .with("channel", self.channel)
                .with("displays", format!("{}", self.displays.len())),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collect_is_local_and_complete() {
        let ctx = SysContext::collect(Channel::of_this_build());
        assert!(!ctx.os.is_empty());
        assert!(ctx.cpu_cores >= 1);
        assert!(!ctx.tz.is_empty());
        assert!(ctx.channel == "dev" || ctx.channel == "release");
        let ctx = ctx.with_displays(vec!["d1".into(), "d2".into()]);
        assert_eq!(ctx.displays.len(), 2);
    }

    #[test]
    fn bundle_contains_sysctx_entry() {
        let ctx = SysContext::collect(Channel::of_this_build());
        let text = ctx
            .add_to_bundle(DiagnosticBundle::new())
            .to_copyable_text();
        assert!(text.contains("sysctx"));
        assert!(text.contains(ctx.tz.as_str()));
        assert!(text.contains(ctx.os));
    }
}
