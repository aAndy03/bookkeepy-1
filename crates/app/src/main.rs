// SPDX-License-Identifier: GPL-3.0-or-later
//! `bookkeepy` — the app binary (M3-C). Thin shell ONLY: all logic lives in the
//! library modules (window-less testable, M3-26). Boot order follows
//! `data/load-policies.toml [boot_sequence]`; a second launch forwards its argv to
//! the running instance and exits 0 (single instance, ADR-0016).

use bookkeepy_app::{shell::BootOutcome, window_state};
use gpui_kit::{AppContext as _, WindowBounds};

fn main() {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    match bookkeepy_app::shell::Shell::boot(&argv) {
        Ok(BootOutcome::NeedsOnboarding) => run_onboarding(),
        Ok(BootOutcome::Forwarded(args)) => {
            // ADR-0016: another instance owns the profile — args were written to its
            // inbox; focus happens there. Exit 0.
            eprintln!("bookkeepy: forwarded to the running instance: {args:?}");
            std::process::exit(0);
        }
        Ok(BootOutcome::Primary(shell)) => run_ui(*shell),
        Err(e) => {
            eprintln!("bookkeepy: {} ({})", e, e.code());
            std::process::exit(1);
        }
    }
}

/// First run: open the window in onboarding mode (M3-53) — finishing creates the
/// first profile + account and swaps the shell into normal mode.
fn run_onboarding() {
    gpui_kit::application()
        .with_assets(bookkeepy_ui::api::assets::BookkeepyAssets)
        .run(move |cx| {
            gpui_kit::init(cx);
            bookkeepy_ui::api::fonts::register(cx);
            bookkeepy_ui::theme::apply(bookkeepy_primary_data::theme::Mode::Dark, cx);
            cx.set_global(bookkeepy_ui::api::surfaces::NotifyStack::default());
            cx.set_global(bookkeepy_ui::api::widgets::UiLocale(
                bookkeepy_i18n::Locale::En,
            ));
            let options = gpui_kit::WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(gpui_kit::Bounds {
                    origin: gpui_kit::point(gpui_kit::px(160.), gpui_kit::px(120.)),
                    size: gpui_kit::size(gpui_kit::px(900.), gpui_kit::px(640.)),
                })),
                ..gpui_kit::component::TitleBar::window_options()
            };
            if gpui_kit::open_window(options, cx, |window, cx| {
                cx.new(|cx| bookkeepy_app::shell_view::ShellView::onboarding(window, cx))
            })
            .is_err()
            {
                eprintln!("bookkeepy: failed to open window");
            }
        });
}

/// Run the gpui-kit event loop with one window (window state restored from `ui_state`,
/// M3-29; persisted debounced on move/resize/close, M3-30).
fn run_ui(shell: bookkeepy_app::shell::Shell) {
    let first_run = shell.first_run().unwrap_or(false);
    let db = shell.services.db().clone();
    let window_state = window_state::load(&db).ok().flatten();
    let size = window_state
        .as_ref()
        .map(|s| gpui_kit::size(gpui_kit::px(s.w), gpui_kit::px(s.h)))
        .unwrap_or_else(|| gpui_kit::size(gpui_kit::px(1280.), gpui_kit::px(800.)));
    let origin = window_state
        .as_ref()
        .map(|s| gpui_kit::point(gpui_kit::px(s.x), gpui_kit::px(s.y)))
        .unwrap_or_else(|| gpui_kit::point(gpui_kit::px(120.), gpui_kit::px(80.)));
    gpui_kit::application()
        .with_assets(bookkeepy_ui::api::assets::BookkeepyAssets)
        .run(move |cx| {
            gpui_kit::init(cx);
            bookkeepy_ui::api::fonts::register(cx);
            bookkeepy_ui::theme::apply(bookkeepy_primary_data::theme::Mode::Dark, cx);
            // Globals the ui layer expects (single writer: this shell).
            cx.set_global(bookkeepy_ui::api::surfaces::NotifyStack::default());
            cx.set_global(bookkeepy_ui::api::widgets::UiLocale(
                bookkeepy_i18n::Locale::En,
            ));
            let options = gpui_kit::WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(gpui_kit::Bounds { origin, size })),
                ..gpui_kit::component::TitleBar::window_options()
            };
            // M3-54: keyboard map from data/shortcuts.toml (SSOT, remappable).
            #[allow(missing_docs)]
            mod quit_shim {
                gpui_kit::actions!(bookkeepy, [Quit]);
            }
            bookkeepy_app::shortcuts::bind_global(cx, quit_shim::Quit);
            let services = std::rc::Rc::new(shell.services);
            if gpui_kit::open_window(options, cx, |window, cx| {
                cx.new(|cx| {
                    bookkeepy_app::shell_view::ShellView::new(services, first_run, window, cx)
                })
            })
            .is_err()
            {
                eprintln!("bookkeepy: failed to open window");
            }
        });
}
