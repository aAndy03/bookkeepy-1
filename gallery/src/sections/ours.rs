// SPDX-License-Identifier: GPL-3.0-or-later
//! COMPONENTS · bookkeepy custom sheet — our own atoms, molecules, board parts
//! (references/designlanguage). C4 "Day tick" intentionally excluded.
//!
//! FLAT on the page background. Every specimen is painted through the reusable
//! `language::custom` painters (C1 amount, C2 dot, C3 direction, C5 switcher,
//! C6 location chip, C8 zoom, C9 tucked tag, C10 sticky note); C7 reuses
//! `organisms::sync_line`; C1 also demos the live SSOT `Amount` widget.

use bookkeepy_core::{CurrencyCode, Money};
use bookkeepy_i18n::Locale;
use bookkeepy_ui::api::capabilities;
use bookkeepy_ui::api::language::popups::{MenuIx, menu_item, menu_separator, popup_surface};
use bookkeepy_ui::api::language::{custom, organisms, prim_hsla, role_hsla};
use bookkeepy_ui::api::surfaces::{self, Notification};
use bookkeepy_ui::api::traits::{TraitId, TraitSet};
use bookkeepy_ui::api::widgets::REGISTRY;
use bookkeepy_ui::api::widgets::atoms::amount::Amount;
use bookkeepy_ui::api::widgets::atoms::context_menu::{ContextMenu, MenuEntry, MenuState};
use bookkeepy_ui::api::widgets::organisms::timeline::{TimeScope, Timeline};
use gpui_kit::assets::IconName;
use gpui_kit::base::{h_flex, v_flex};
use gpui_kit::component::Sizable as _;
use gpui_kit::component::button::ButtonVariants as _;
use gpui_kit::component::switch::Switch;
use gpui_kit::{
    AnyView, AppContext as _, Context, IntoElement as _, ParentElement as _, SharedString,
    Styled as _, Window, div, px,
};
use std::collections::HashMap;

use crate::app::{Gallery, Prefs, tr};
use crate::sections::kit;

/// Section entry point (the `section!` macro's `new` fn).
pub fn view(_window: &mut Window, cx: &mut Context<'_, Gallery>) -> AnyView {
    cx.new(|_cx| Ours {
        // M3-09: the variant playground starts from each widget's meta.toml-declared
        // traits (resolved through the traits manager, RULE-UI-012).
        playground: REGISTRY
            .iter()
            .map(|e| {
                (
                    e.id,
                    TraitSet::resolve_meta(e.id, e.meta_toml).unwrap_or(TraitSet::EMPTY),
                )
            })
            .collect(),
        timeline_scope: {
            let tz = jiff::tz::TimeZone::system();
            TimeScope::new(
                jiff::Timestamp::now().to_zoned_datetime(tz.clone()).date(),
                tz,
            )
        },
        menu_state: MenuState::closed(),
        menu_last: None,
    })
    .into()
}

pub struct Ours {
    /// M3-09 variant playground: per-widget live trait toggles (ids from the registry SSOT).
    playground: HashMap<&'static str, TraitSet>,
    /// M3-21 demo state: the timeline card's scope snapshot.
    timeline_scope: TimeScope,
    /// M3-22 demo state: the context menu open state + last selected action.
    menu_state: MenuState,
    menu_last: Option<String>,
}

/// Demo inputs passed to [`live_specimen`] for the interactive cards.
struct Demo<'a> {
    scope: &'a TimeScope,
    menu: &'a MenuState,
    menu_last: Option<&'a str>,
}

/// Caption cell used across the sheet (specimen label under/over the part).
fn cap(cx: &gpui_kit::App, key: &str) -> gpui_kit::Div {
    kit::overline(cx, tr(cx, key))
}

/// The live specimen of one registered widget (M3-05), rendered under a trait set —
/// the M3-09 playground drives it through `with_traits`. New widgets add one match arm
/// here (and a `gallery.section.widget.<id>` locale pair — `govern ui` enforces both).
fn live_specimen(
    cx: &mut Context<'_, Ours>,
    id: &str,
    traits: &TraitSet,
    demo: &Demo<'_>,
) -> Option<gpui_kit::AnyElement> {
    match id {
        "amount" => {
            let _ = traits;
            static RON: std::sync::OnceLock<CurrencyCode> = std::sync::OnceLock::new();
            let ron = RON
                .get_or_init(|| {
                    CurrencyCode::new("RON")
                        .unwrap_or_else(|_| unreachable!("RON is a valid ISO shape"))
                })
                .clone();
            Some(
                h_flex()
                    .items_end()
                    .gap(px(32.))
                    .children([
                        Amount::new(Money::new(-14250, ron.clone())).with_traits(traits),
                        Amount::new(Money::new(840000, ron.clone())).with_traits(traits),
                        Amount::new(Money::zero(ron)).with_traits(traits),
                    ])
                    .into_any_element(),
            )
        }
        "date" => Some(
            h_flex()
                .items_end()
                .gap(px(32.))
                .children([
                    bookkeepy_ui::api::widgets::atoms::date::DateAtom::new(jiff::civil::date(
                        2026, 1, 5,
                    )),
                    bookkeepy_ui::api::widgets::atoms::date::DateAtom::new(jiff::civil::date(
                        1999, 12, 31,
                    )),
                ])
                .into_any_element(),
        ),
        "currency-code" => {
            let ron = CurrencyCode::new("RON")
                .unwrap_or_else(|_| unreachable!("RON is a valid ISO shape"));
            let eur = CurrencyCode::new("EUR")
                .unwrap_or_else(|_| unreachable!("EUR is a valid ISO shape"));
            Some(
                h_flex()
                    .items_center()
                    .gap(px(8.))
                    .children([
                        bookkeepy_ui::api::widgets::atoms::currency_code::CurrencyCodeAtom::new(
                            ron,
                        ),
                        bookkeepy_ui::api::widgets::atoms::currency_code::CurrencyCodeAtom::new(
                            eur,
                        ),
                    ])
                    .into_any_element(),
            )
        }
        "text-input" => Some(
            v_flex()
                .gap(px(8.))
                .children([
                    bookkeepy_ui::api::widgets::atoms::text_input::TextInput::new(
                        "142,50 + 7,50",
                        tr(cx, "gallery.search.placeholder"),
                    )
                    .algebra(),
                    bookkeepy_ui::api::widgets::atoms::text_input::TextInput::new(
                        "",
                        tr(cx, "gallery.search.placeholder"),
                    ),
                ])
                .into_any_element(),
        ),
        "table" => {
            use bookkeepy_ui::api::widgets::organisms::table::{Table, TableRow};
            let rows = ["Rent", "Groceries", "Transport"]
                .into_iter()
                .map(|l| TableRow { label: l.into() })
                .collect();
            Some(
                Table::new(rows)
                    .selectable()
                    .with_selection(&Default::default())
                    .into_any_element(),
            )
        }
        "timeline" => {
            // M3-21: the live timeline card; segment/step interactions flow through
            // on_change into Ours::timeline_scope (the shell-owned TimeScope pattern).
            let scope = demo.scope.clone();
            Some(
                Timeline::new(scope)
                    .with_traits(traits)
                    .on_change(cx.listener(|this: &mut Ours, scope: &TimeScope, _w, cx| {
                        this.timeline_scope = scope.clone();
                        cx.notify();
                    }))
                    .into_any_element(),
            )
        }
        "context-menu" => {
            // M3-22: a demo trigger opens the menu; selecting an entry reports through
            // on_select into Ours::menu_last.
            let open = !demo.menu.is_open();
            let mut col = v_flex().gap(px(8.)).w_full();
            let label = if open {
                tr(cx, "gallery.ours.menu.open")
            } else {
                tr(cx, "gallery.ours.menu.close")
            };
            col = col.child(
                gpui_kit::component::button::Button::new("menu-demo-open")
                    .label(label)
                    .ghost()
                    .small()
                    .on_click(cx.listener(move |this: &mut Ours, _e, _w, cx| {
                        if open {
                            this.menu_state = MenuState::open(vec![
                                MenuEntry::new("rename", tr(cx, "gallery.ours.menu.rename")),
                                MenuEntry::new("archive", tr(cx, "gallery.ours.menu.archive")),
                                MenuEntry::new("delete", tr(cx, "gallery.ours.menu.delete"))
                                    .danger()
                                    .shortcut("⌦"),
                            ]);
                        } else {
                            this.menu_state.close();
                        }
                        cx.notify();
                    })),
            );
            col = col.child(
                ContextMenu::new(vec![
                    MenuEntry::new("rename", tr(cx, "gallery.ours.menu.rename")),
                    MenuEntry::new("archive", tr(cx, "gallery.ours.menu.archive")),
                    MenuEntry::new("delete", tr(cx, "gallery.ours.menu.delete"))
                        .danger()
                        .shortcut("⌦"),
                ])
                .with_traits(traits)
                .with_state(demo.menu)
                .on_select(cx.listener(|this: &mut Ours, id: &String, _w, cx| {
                    this.menu_state.close();
                    this.menu_last = Some(id.clone());
                    cx.notify();
                })),
            );
            if let Some(last) = demo.menu_last {
                col = col.child(
                    div()
                        .text_size(px(12.))
                        .child(tr(cx, "gallery.ours.menu.last").replace("{action}", last)),
                );
            }
            Some(col.into_any_element())
        }
        "notify" => {
            // M3-23: fire each severity through the shared notify helper, then render
            // the live toast stack (NotifyView) underneath.
            let mut col = v_flex().gap(px(8.)).w_full();
            let mut row = h_flex().gap(px(8.));
            for (id, key) in [
                ("warn", "gallery.ours.notify.warn"),
                ("err", "gallery.ours.notify.err"),
                ("fatal", "gallery.ours.notify.fatal"),
            ] {
                row = row.child(
                    gpui_kit::component::button::Button::new(format!("notify-demo-{id}"))
                        .label(tr(cx, key))
                        .ghost()
                        .small()
                        .on_click(cx.listener(move |_this: &mut Ours, _e, _w, cx| {
                            let msg = tr(cx, key);
                            match id {
                                "warn" => surfaces::notify(cx, Notification::warning(msg)),
                                "err" => {
                                    surfaces::notify(cx, Notification::error("BK-APP-0000", msg))
                                }
                                _ => surfaces::notify(cx, Notification::fatal("BK-APP-0001", msg)),
                            }
                        })),
                );
            }
            col = col.child(row).child(
                bookkeepy_ui::api::widgets::organisms::notify::NotifyView::new()
                    .with_traits(traits),
            );
            Some(col.into_any_element())
        }
        _ => None,
    }
}

impl Ours {
    /// The registry-driven live-widgets block (M3-05/09/10, RULE-UI-006/008/012): one card
    /// per `widgets::REGISTRY` entry — live specimen, the M3-09 variant playground (one
    /// Switch per registered capability trait, toggled through the traits manager), and
    /// the M3-10 version-history panel rendered from the widget's `meta.toml`.
    fn widgets_block(
        &mut self,
        _window: &mut Window,
        cx: &mut Context<'_, Ours>,
        subtle: gpui_kit::Hsla,
    ) -> gpui_kit::Div {
        let locale = Prefs::locale(cx);
        let mut cards: Vec<gpui_kit::Div> = Vec::new();
        for entry in REGISTRY {
            let meta: toml::Table = entry.meta_toml.parse().unwrap_or_default();
            let widget = meta
                .get("widget")
                .and_then(|w| w.as_table())
                .cloned()
                .unwrap_or_default();
            let version = widget
                .get("version")
                .and_then(|v| v.as_integer())
                .unwrap_or(0);
            // Declared traits come from the meta via the manager (RULE-UI-012); the
            // playground state starts from them and is what the specimen renders under.
            let declared =
                TraitSet::resolve_meta(entry.id, entry.meta_toml).unwrap_or(TraitSet::EMPTY);
            let live_traits = self.playground.get(entry.id).copied().unwrap_or(declared);
            let title = tr(cx, &format!("gallery.section.widget.{}", entry.id));
            let meta_line = format!(
                "{} v{} · {} {}",
                entry.layer,
                version,
                tr(cx, "gallery.ours.widgets.traits"),
                live_traits,
            );
            // M3-09 playground row: one switch per REGISTERED capability trait.
            let mut playground_row = h_flex().flex_wrap().gap(px(16.));
            for cap in capabilities::REGISTERED {
                if let Some(tid) = TraitId::registered(cap.id) {
                    let on = live_traits.has(tid);
                    let widget_id = entry.id;
                    let sw = Switch::new(format!("pg-{widget_id}-{}", cap.id))
                        .label(cap.id)
                        .checked(on)
                        .on_change(cx.listener(move |this: &mut Ours, v: &bool, _w, cx| {
                            let mut set = this
                                .playground
                                .get(widget_id)
                                .copied()
                                .unwrap_or(TraitSet::EMPTY);
                            if *v {
                                set.enable(tid);
                            } else {
                                set.disable(tid);
                            }
                            this.playground.insert(widget_id, set);
                            cx.notify();
                        }));
                    playground_row = playground_row.child(sw);
                }
            }
            // M3-10 version-history panel: the widget's meta.toml changelog, localized.
            let mut history = v_flex().gap(px(4.));
            if let Some(changelog) = meta.get("changelog").and_then(|c| c.as_array()) {
                for entry_c in changelog {
                    let v = entry_c
                        .get("version")
                        .and_then(|v| v.as_integer())
                        .unwrap_or(0);
                    let summary_key = match locale {
                        Locale::En => "summary_en",
                        Locale::Ro => "summary_ro",
                    };
                    let summary = entry_c
                        .get(summary_key)
                        .and_then(|s| s.as_str())
                        .unwrap_or_default();
                    history = history.child(
                        div()
                            .text_size(px(12.))
                            .text_color(subtle)
                            .child(format!("v{v} — {summary}")),
                    );
                }
            }
            cards.push(
                v_flex()
                    .gap(px(8.))
                    .child(kit::group_title(cx, title))
                    .child(div().text_size(px(12.)).text_color(subtle).child(meta_line))
                    .child(cap(cx, "gallery.ours.widgets.playground"))
                    .child(playground_row)
                    .child(
                        live_specimen(
                            cx,
                            entry.id,
                            &live_traits,
                            &Demo {
                                scope: &self.timeline_scope,
                                menu: &self.menu_state,
                                menu_last: self.menu_last.as_deref(),
                            },
                        )
                        .unwrap_or_else(|| div().into_any_element()),
                    )
                    .child(cap(cx, "gallery.ours.widgets.history"))
                    .child(history),
            );
        }
        kit::group(
            cx,
            "gallery.ours.widgets.title",
            "gallery.ours.widgets.hint",
            v_flex().gap_8().children(cards),
        )
    }
}

impl gpui_kit::Render for Ours {
    fn render(
        &mut self,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) -> impl gpui_kit::IntoElement {
        let mode = cx.global::<Prefs>().mode;
        let fg = role_hsla(mode, "foreground").unwrap_or_default();
        let muted = role_hsla(mode, "muted-foreground").unwrap_or_default();
        let subtle = role_hsla(mode, "subtle-foreground").unwrap_or_default();
        let money_in = role_hsla(mode, "money-in").unwrap_or_default();
        let money_out = role_hsla(mode, "money-out").unwrap_or_default();
        let money_tr = role_hsla(mode, "money-transfer").unwrap_or_default();
        let money_pend = role_hsla(mode, "money-pending").unwrap_or_default();
        let money_fc = role_hsla(mode, "money-forecast").unwrap_or_default();
        let accent = role_hsla(mode, "accent").unwrap_or_default();
        let time_past = prim_hsla("sand-500").unwrap_or_default();

        // ── C1 · amount ─────────────────────────────────────────────────────
        let money_cell =
            |key: &str, sign: &str, digits: &str, ink: gpui_kit::Hsla, masked: bool| {
                v_flex()
                    .w(px(160.))
                    .gap(px(4.))
                    .child(custom::amount(
                        sign,
                        digits,
                        "RON",
                        ink,
                        custom::AmountSz::Sm,
                        masked,
                        mode,
                    ))
                    .child(
                        div()
                            .text_size(px(11.))
                            .line_height(px(15.))
                            .text_color(subtle)
                            .child(tr(cx, key)),
                    )
            };
        let c1_money = h_flex().gap(px(32.)).children([
            money_cell("gallery.ours.c1.out", "−", "142,50", money_out, false),
            money_cell("gallery.ours.c1.in", "+", "8.400,00", money_in, false),
            money_cell("gallery.ours.c1.tr", "", "1.000,00", money_tr, false),
            money_cell("gallery.ours.c1.pend", "−", "55,00", money_pend, false),
            money_cell("gallery.ours.c1.fc", "≈", "2.190,00", money_fc, false),
            money_cell("gallery.ours.c1.hidden", "−", "142,50", money_out, true),
        ]);
        let c1_sizes = h_flex().items_end().gap(px(32.)).children([
            v_flex()
                .gap(px(4.))
                .child(custom::amount(
                    "−",
                    "142,50",
                    "RON",
                    money_out,
                    custom::AmountSz::Xl,
                    false,
                    mode,
                ))
                .child(
                    div()
                        .text_size(px(11.))
                        .line_height(px(15.))
                        .text_color(subtle)
                        .child(tr(cx, "gallery.ours.c1.xl")),
                ),
            v_flex()
                .gap(px(4.))
                .child(custom::amount(
                    "−",
                    "142,50",
                    "RON",
                    money_out,
                    custom::AmountSz::Md,
                    false,
                    mode,
                ))
                .child(
                    div()
                        .text_size(px(11.))
                        .line_height(px(15.))
                        .text_color(subtle)
                        .child(tr(cx, "gallery.ours.c1.md")),
                ),
            v_flex()
                .gap(px(4.))
                .child(custom::amount(
                    "−",
                    "142,50",
                    "RON",
                    money_out,
                    custom::AmountSz::Sm,
                    false,
                    mode,
                ))
                .child(
                    div()
                        .text_size(px(11.))
                        .line_height(px(15.))
                        .text_color(subtle)
                        .child(tr(cx, "gallery.ours.c1.sm")),
                ),
        ]);
        // Live SSOT widget (ADR-0017): unsigned + signed variant + zero edge case.
        // ISO-shape literals cannot fail; the OnceLock pattern from the old section.
        static RON: std::sync::OnceLock<CurrencyCode> = std::sync::OnceLock::new();
        let ron = RON
            .get_or_init(|| match CurrencyCode::new("RON") {
                Ok(code) => code,
                Err(_) => unreachable!("RON is a valid ISO shape (CurrencyCode::new)"),
            })
            .clone();
        let c1_live = h_flex().items_end().gap(px(32.)).children([
            v_flex()
                .gap(px(4.))
                .child(Amount::new(Money::new(-14250, ron.clone())))
                .child(
                    div()
                        .text_size(px(11.))
                        .line_height(px(15.))
                        .text_color(subtle)
                        .child(tr(cx, "gallery.ours.c1.live")),
                ),
            v_flex()
                .gap(px(4.))
                .child(Amount::new(Money::new(840000, ron.clone())).signed())
                .child(
                    div()
                        .text_size(px(11.))
                        .line_height(px(15.))
                        .text_color(subtle)
                        .child(tr(cx, "gallery.ours.c1.signed")),
                ),
            v_flex()
                .gap(px(4.))
                .child(Amount::new(Money::zero(ron)))
                .child(
                    div()
                        .text_size(px(11.))
                        .line_height(px(15.))
                        .text_color(subtle)
                        .child(tr(cx, "gallery.ours.c1.zero")),
                ),
        ]);
        let c1_group = kit::group(
            cx,
            "gallery.ours.c1.title",
            "gallery.ours.c1.hint",
            v_flex().gap_8().children([
                v_flex()
                    .gap_2()
                    .child(cap(cx, "gallery.ours.c1.money"))
                    .child(c1_money),
                v_flex()
                    .gap_2()
                    .child(cap(cx, "gallery.ours.c1.sizes"))
                    .child(c1_sizes),
                v_flex()
                    .gap_2()
                    .child(cap(cx, "gallery.ours.c1.widget"))
                    .child(c1_live),
            ]),
        );

        // ── C2 · category dot ───────────────────────────────────────────────
        let palette: [(&str, &str, &str); 8] = [
            ("data-1", "groceries", "gallery.ours.c2.groceries"),
            ("data-2", "transport", "gallery.ours.c2.transport"),
            ("data-3", "fun", "gallery.ours.c2.fun"),
            ("data-4", "subscriptions", "gallery.ours.c2.subs"),
            ("data-5", "eating out", "gallery.ours.c2.eat"),
            ("data-6", "health", "gallery.ours.c2.health"),
            ("data-7", "gifts", "gallery.ours.c2.gifts"),
            ("data-8", "home", "gallery.ours.c2.home"),
        ];
        let c2_palette = h_flex()
            .gap(px(32.))
            .children(palette.iter().map(|(alias, _, key)| {
                v_flex()
                    .items_center()
                    .gap(px(4.))
                    .child(custom::cat_dot(
                        8.,
                        prim_hsla(alias).unwrap_or_default(),
                        false,
                    ))
                    .child(
                        div()
                            .text_size(px(11.))
                            .line_height(px(15.))
                            .text_color(role_hsla(mode, "secondary-foreground").unwrap_or_default())
                            .child(tr(cx, key)),
                    )
            }));
        let pink = prim_hsla("pink-500").unwrap_or_default();
        let c2_sizes = h_flex().items_end().gap(px(32.)).children([
            v_flex()
                .items_center()
                .gap(px(4.))
                .child(custom::cat_dot(6., pink, false))
                .child(
                    div()
                        .text_size(px(11.))
                        .line_height(px(15.))
                        .text_color(subtle)
                        .child("6"),
                ),
            v_flex()
                .items_center()
                .gap(px(4.))
                .child(custom::cat_dot(8., pink, false))
                .child(
                    div()
                        .text_size(px(11.))
                        .line_height(px(15.))
                        .text_color(subtle)
                        .child("8"),
                ),
            v_flex()
                .items_center()
                .gap(px(4.))
                .child(custom::cat_dot(10., pink, false))
                .child(
                    div()
                        .text_size(px(11.))
                        .line_height(px(15.))
                        .text_color(subtle)
                        .child("10"),
                ),
            v_flex()
                .items_center()
                .gap(px(4.))
                .child(custom::cat_dot(8., pink, true))
                .child(
                    div()
                        .text_size(px(11.))
                        .line_height(px(15.))
                        .text_color(subtle)
                        .child(tr(cx, "gallery.ours.c2.sel")),
                ),
        ]);
        let c2_group = kit::group(
            cx,
            "gallery.ours.c2.title",
            "gallery.ours.c2.hint",
            v_flex().gap_8().children([
                v_flex()
                    .gap_2()
                    .child(cap(cx, "gallery.ours.c2.palette"))
                    .child(c2_palette),
                v_flex()
                    .gap_2()
                    .child(cap(cx, "gallery.ours.c2.sizes"))
                    .child(c2_sizes),
            ]),
        );

        // ── C3 · money direction mark ───────────────────────────────────────
        let c3_marks = h_flex().gap(px(32.)).children([
            v_flex()
                .items_center()
                .gap(px(4.))
                .child(custom::dir_mark(
                    IconName::ArrowUpRight,
                    role_hsla(mode, "money-out").unwrap_or_default(),
                ))
                .child(
                    div()
                        .text_size(px(11.))
                        .line_height(px(15.))
                        .text_color(subtle)
                        .child(tr(cx, "gallery.ours.c3.out")),
                ),
            v_flex()
                .items_center()
                .gap(px(4.))
                .child(custom::dir_mark(IconName::ArrowDownLeft, money_in))
                .child(
                    div()
                        .text_size(px(11.))
                        .line_height(px(15.))
                        .text_color(subtle)
                        .child(tr(cx, "gallery.ours.c3.in")),
                ),
            v_flex()
                .items_center()
                .gap(px(4.))
                .child(custom::dir_mark(IconName::ArrowLeftRight, money_tr))
                .child(
                    div()
                        .text_size(px(11.))
                        .line_height(px(15.))
                        .text_color(subtle)
                        .child(tr(cx, "gallery.ours.c3.tr")),
                ),
            v_flex()
                .items_center()
                .gap(px(4.))
                .child(custom::dir_mark(IconName::Clock, money_pend))
                .child(
                    div()
                        .text_size(px(11.))
                        .line_height(px(15.))
                        .text_color(subtle)
                        .child(tr(cx, "gallery.ours.c3.pend")),
                ),
            v_flex()
                .items_center()
                .gap(px(4.))
                .child(custom::dir_mark(IconName::Clock, money_fc))
                .child(
                    div()
                        .text_size(px(11.))
                        .line_height(px(15.))
                        .text_color(subtle)
                        .child(tr(cx, "gallery.ours.c3.fc")),
                ),
        ]);
        let c3_rows = h_flex().gap(px(16.)).children([
            custom::dir_plate(
                IconName::ArrowUpRight,
                money_out,
                "−",
                "142,50",
                "RON",
                mode,
            ),
            custom::dir_plate(
                IconName::ArrowDownLeft,
                money_in,
                "+",
                "8.400,00",
                "RON",
                mode,
            ),
            custom::dir_plate(
                IconName::ArrowLeftRight,
                money_tr,
                "",
                "1.000,00",
                "RON",
                mode,
            ),
            custom::dir_plate(IconName::Clock, money_pend, "−", "55,00", "RON", mode),
        ]);
        let c3_group = kit::group(
            cx,
            "gallery.ours.c3.title",
            "gallery.ours.c3.hint",
            v_flex().gap_8().children([
                v_flex()
                    .gap_2()
                    .child(cap(cx, "gallery.ours.c3.marks"))
                    .child(c3_marks),
                v_flex()
                    .gap_2()
                    .child(cap(cx, "gallery.ours.c3.inrow"))
                    .child(c3_rows),
            ]),
        );

        // ── molecules intro · nav item ──────────────────────────────────────
        let nav_group = kit::group(
            cx,
            "gallery.ours.nav.title",
            "gallery.ours.nav.hint",
            v_flex()
                .gap_2()
                .child(div().w(px(220.)).child(organisms::nav_item(
                    Some(IconName::List),
                    Some(tr(cx, "gallery.ours.nav.transactions")),
                    None,
                    organisms::NavIx::Rest,
                    mode,
                ))),
        );

        // ── C5 · switcher ───────────────────────────────────────────────────
        let c5_states = h_flex().gap(px(32.)).children([
            custom::switcher(
                tr(cx, "gallery.ours.c5.workspace"),
                tr(cx, "gallery.ours.c5.money"),
                None,
                custom::SwIx::Rest,
                mode,
            ),
            custom::switcher(
                tr(cx, "gallery.ours.c5.workspace"),
                tr(cx, "gallery.ours.c5.money"),
                None,
                custom::SwIx::Open,
                mode,
            ),
            custom::switcher(
                tr(cx, "gallery.ours.c5.workspace"),
                tr(cx, "gallery.ours.c5.money"),
                None,
                custom::SwIx::Focus,
                mode,
            ),
            custom::switcher(
                tr(cx, "gallery.ours.c5.workspace"),
                tr(cx, "gallery.ours.c5.money"),
                None,
                custom::SwIx::Disabled,
                mode,
            ),
        ]);
        let c5_profile = custom::switcher(
            tr(cx, "gallery.ours.c5.profile"),
            tr(cx, "gallery.ours.c5.andy"),
            Some(("AM", "cyan-900", "cyan-300")),
            custom::SwIx::Open,
            mode,
        );
        // Open menu popup (painted): popover surface, checked current item, New profile.
        let menu = v_flex().child(popup_surface(220., 4., mode).child(
            v_flex().gap(px(2.)).children([
                menu_item(
                    tr(cx, "gallery.ours.c5.andy"),
                    None,
                    true,
                    None,
                    MenuIx::Hover,
                    mode,
                ),
                menu_item(
                    tr(cx, "gallery.ours.c5.side"),
                    None,
                    false,
                    None,
                    MenuIx::Rest,
                    mode,
                ),
                menu_separator(),
                menu_item(
                    tr(cx, "gallery.ours.c5.new"),
                    Some(IconName::Plus),
                    false,
                    None,
                    MenuIx::Rest,
                    mode,
                ),
            ]),
        ));
        let c5_group = kit::group(
            cx,
            "gallery.ours.c5.title",
            "gallery.ours.c5.hint",
            v_flex().gap_8().children([
                v_flex()
                    .gap_2()
                    .child(cap(cx, "gallery.ours.c5.states"))
                    .child(c5_states),
                v_flex()
                    .gap_2()
                    .child(cap(cx, "gallery.ours.c5.open"))
                    .child(
                        h_flex()
                            .items_start()
                            .gap(px(24.))
                            .child(c5_profile)
                            .child(menu),
                    ),
            ]),
        );

        // ── C6 · location chip ──────────────────────────────────────────────
        let c6_chips = v_flex()
            .p(px(16.))
            .gap(px(32.))
            .rounded(px(12.))
            .bg(role_hsla(mode, "surface").unwrap_or_default())
            .w(px(520.))
            .children([
                custom::loc_chip(
                    &[
                        (tr(cx, "gallery.ours.c6.money"), muted),
                        (tr(cx, "gallery.ours.c6.transactions"), fg),
                    ],
                    None,
                    mode,
                ),
                custom::loc_chip(
                    &[
                        (tr(cx, "gallery.ours.c6.money"), muted),
                        (tr(cx, "gallery.ours.c6.transactions"), fg),
                    ],
                    Some(1),
                    mode,
                ),
                custom::loc_chip(
                    &[
                        (SharedString::from("→"), accent),
                        (tr(cx, "gallery.ours.c6.transactions"), fg),
                    ],
                    None,
                    mode,
                ),
                custom::loc_chip(
                    &[
                        (tr(cx, "gallery.ours.c6.money"), muted),
                        (tr(cx, "gallery.ours.c6.transactions"), fg),
                        (SharedString::from("· Jul 2026"), time_past),
                    ],
                    None,
                    mode,
                ),
            ]);
        let c6_group = kit::group(
            cx,
            "gallery.ours.c6.title",
            "gallery.ours.c6.hint",
            v_flex()
                .gap_2()
                .child(cap(cx, "gallery.ours.c6.variants"))
                .child(c6_chips),
        );

        // ── C7 · sync line ──────────────────────────────────────────────────
        let plate = |key: &str, el: gpui_kit::Div| {
            v_flex()
                .gap(px(4.))
                .rounded(px(8.))
                .bg(role_hsla(mode, "background").unwrap_or_default())
                .p(px(8.))
                .child(
                    div()
                        .text_size(px(10.))
                        .line_height(px(12.))
                        .text_color(muted)
                        .child(tr(cx, key)),
                )
                .child(el)
        };
        let c7_states = h_flex().gap(px(16.)).children([
            plate(
                "gallery.ours.c7.saved",
                organisms::sync_line(
                    IconName::CircleCheck,
                    subtle,
                    tr(cx, "gallery.ours.c7.saved_t"),
                    subtle,
                    mode,
                ),
            ),
            plate(
                "gallery.ours.c7.syncing",
                organisms::sync_line(
                    IconName::RefreshCw,
                    role_hsla(mode, "secondary-foreground").unwrap_or_default(),
                    tr(cx, "gallery.ours.c7.syncing_t"),
                    role_hsla(mode, "secondary-foreground").unwrap_or_default(),
                    mode,
                ),
            ),
            plate(
                "gallery.ours.c7.offline",
                organisms::sync_line(
                    IconName::CloudOff,
                    subtle,
                    tr(cx, "gallery.ours.c7.offline_t"),
                    subtle,
                    mode,
                ),
            ),
            plate(
                "gallery.ours.c7.paused",
                organisms::sync_line(
                    IconName::CircleAlert,
                    prim_hsla("amber-500").unwrap_or_default(),
                    tr(cx, "gallery.ours.c7.paused_t"),
                    prim_hsla("amber-300").unwrap_or_default(),
                    mode,
                ),
            ),
        ]);
        let c7_group = kit::group(
            cx,
            "gallery.ours.c7.title",
            "gallery.ours.c7.hint",
            v_flex()
                .gap_2()
                .child(cap(cx, "gallery.ours.c7.states"))
                .child(c7_states),
        );

        // ── C8 · zoom control ───────────────────────────────────────────────
        let c8_states = h_flex().gap(px(32.)).children([
            custom::zoom_ctrl("64 %", false, false, false, None, mode),
            custom::zoom_ctrl("64 %", false, false, false, Some(2), mode),
            custom::zoom_ctrl("64 %", false, false, false, Some(1), mode),
            custom::zoom_ctrl("10 %", true, false, false, None, mode),
            custom::zoom_ctrl("400 %", false, true, false, None, mode),
            custom::zoom_ctrl("64 %", false, false, true, None, mode),
        ]);
        let c8_group = kit::group(
            cx,
            "gallery.ours.c8.title",
            "gallery.ours.c8.hint",
            v_flex()
                .gap_2()
                .child(cap(cx, "gallery.ours.c8.states"))
                .child(c8_states),
        );

        // ── C9 · tucked tag ─────────────────────────────────────────────────
        let place = |stroke: gpui_kit::Hsla, dimmed: bool, key: &str| {
            v_flex()
                .gap(px(0.))
                .child(custom::place_card(
                    tr(cx, "gallery.ours.c9.overview"),
                    stroke,
                    dimmed,
                    mode,
                ))
                .child(custom::tucked_tag(
                    tr(cx, "gallery.ours.c9.tag"),
                    dimmed,
                    mode,
                ))
                .child(
                    div()
                        .pt(px(4.))
                        .text_size(px(11.))
                        .line_height(px(15.))
                        .text_color(subtle)
                        .child(tr(cx, key)),
                )
        };
        let c9_states = h_flex().gap(px(32.)).children([
            place(
                prim_hsla("white-a4").unwrap_or_default(),
                false,
                "gallery.ours.c9.rest",
            ),
            place(
                prim_hsla("white-a12").unwrap_or_default(),
                false,
                "gallery.ours.c9.hover",
            ),
            place(
                prim_hsla("orange-500").unwrap_or_default().opacity(0.4),
                false,
                "gallery.ours.c9.active",
            ),
            place(
                prim_hsla("white-a4").unwrap_or_default(),
                true,
                "gallery.ours.c9.dimmed",
            ),
        ]);
        let c9_group = kit::group(
            cx,
            "gallery.ours.c9.title",
            "gallery.ours.c9.hint",
            v_flex()
                .gap_2()
                .child(cap(cx, "gallery.ours.c9.states"))
                .child(c9_states),
        );

        // ── C10 · sticky note ───────────────────────────────────────────────
        let note = |bg: gpui_kit::Hsla, ink: gpui_kit::Hsla, editing: bool, dimmed: bool| {
            custom::sticky_note(
                bg,
                ink,
                tr(cx, "gallery.ours.c10.text"),
                tr(cx, "gallery.ours.c10.meta"),
                editing,
                dimmed,
            )
        };
        let note_bg = role_hsla(mode, "board-note").unwrap_or_default();
        let note_ink = prim_hsla("neutral-925").unwrap_or_default();
        let c10_tones = h_flex().gap(px(16.)).children([
            note(note_bg, note_ink, false, false),
            note(
                prim_hsla("violet-900").unwrap_or_default(),
                prim_hsla("violet-300").unwrap_or_default(),
                false,
                false,
            ),
            note(
                prim_hsla("green-900").unwrap_or_default(),
                prim_hsla("green-300").unwrap_or_default(),
                false,
                false,
            ),
            note(
                prim_hsla("amber-900").unwrap_or_default(),
                prim_hsla("amber-300").unwrap_or_default(),
                false,
                false,
            ),
            note(
                prim_hsla("red-900").unwrap_or_default(),
                prim_hsla("red-300").unwrap_or_default(),
                false,
                false,
            ),
            note(
                prim_hsla("cyan-900").unwrap_or_default(),
                prim_hsla("cyan-300").unwrap_or_default(),
                false,
                false,
            ),
        ]);
        let c10_states = h_flex().gap(px(16.)).children([
            note(note_bg, note_ink, true, false),
            note(note_bg, note_ink, false, true),
        ]);
        let c10_group = kit::group(
            cx,
            "gallery.ours.c10.title",
            "gallery.ours.c10.hint",
            v_flex().gap_8().children([
                v_flex()
                    .gap_2()
                    .child(cap(cx, "gallery.ours.c10.tones"))
                    .child(c10_tones),
                v_flex()
                    .gap_2()
                    .child(cap(cx, "gallery.ours.c10.states"))
                    .child(c10_states),
            ]),
        );

        // ── Live widgets · registry-driven (M3-05, RULE-UI-006/008/012) ──────
        let widgets_group = self.widgets_block(window, cx, subtle);

        v_flex()
            .size_full()
            .p(px(48.))
            .gap_12()
            .child(c1_group)
            .child(c2_group)
            .child(c3_group)
            .child(nav_group)
            .child(c5_group)
            .child(c6_group)
            .child(c7_group)
            .child(c8_group)
            .child(c9_group)
            .child(c10_group)
            .child(widgets_group)
    }
}
