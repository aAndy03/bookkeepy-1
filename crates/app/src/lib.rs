// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

//! `bookkeepy-app` — the thin binary crate (M3-C, roadmap M3-27…M3-36). The binary
//! (`main.rs`) is a shell over these modules; ALL logic lives here as pure/testable
//! units so the local gate can verify it without a window (M3-26 testkit):
//!
//! - [`cli`] — argv parsing + forwarding payload (M3-36)
//! - [`single_instance`] — profile lock + inbox forwarding (M3-28, ADR-0016)
//! - [`window_state`] — window rect/display persistence in `ui_state` (M3-29/30)
//! - [`channel`] — dev/release channel gate (M3-31, RULE-CHANNEL-001)
//! - [`boot`] — boot plan + cold-start budget check (M3-33, INV-LOAD-001)
//! - [`sysctx`] — local-only system-context collection (M3-34, doc 08)
//! - [`firstrun`] — first-run detection flag (M3-35)
//! - [`shell`] — the DI composition root (M3-27)

pub mod boot;
pub mod channel;
pub mod cli;
pub mod error;
pub mod firstrun;
pub mod shell;
pub mod shell_view;
pub mod shortcuts;
pub mod single_instance;
pub mod sysctx;
pub mod window_state;

pub use error::AppError;
