// SPDX-License-Identifier: GPL-3.0-or-later
//! Dev/release channel (M3-31, RULE-CHANNEL-001): the channel is fixed at BUILD time
//! by `BOOKKEEPY_CHANNEL` (build-info). Dev-only surfaces (perf overlays, diagnostics
//! panels) may exist only when `is_dev()`; release builds must never show them. The
//! updater never crosses channels.

use bookkeepy_build_info as build_info;

/// The build channel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channel {
    /// Development build — dev-only tooling allowed.
    Dev,
    /// Release build — dev-only tooling forbidden.
    Release,
}

impl Channel {
    /// The channel of THIS build (compile-time constant from build-info).
    pub fn of_this_build() -> Self {
        if build_info::is_dev() {
            Channel::Dev
        } else {
            Channel::Release
        }
    }

    /// May dev-only surfaces be shown? (RULE-CHANNEL-001)
    pub fn dev_surfaces_allowed(self) -> bool {
        matches!(self, Channel::Dev)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn channel_matches_build_info_and_gates_dev_surfaces() {
        let c = Channel::of_this_build();
        assert_eq!(c.dev_surfaces_allowed(), build_info::is_dev());
        assert!(Channel::Dev.dev_surfaces_allowed());
        assert!(!Channel::Release.dev_surfaces_allowed());
        assert!(build_info::CHANNEL == "dev" || build_info::CHANNEL == "release");
    }
}
