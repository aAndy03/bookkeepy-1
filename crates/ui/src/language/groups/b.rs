// SPDX-License-Identifier: GPL-3.0-or-later
// `groups` presets, part b (included by mod.rs).

    /// Hairline divider + foot note (11/400 neutral-500).
    pub fn hc_foot(note: impl Into<SharedString>) -> Div {
        v_flex()
            .gap(px(12.))
            .child(div().w_full().h(px(1.)).bg(c("white-a8")))
            .child(txt(
                11.,
                15.,
                FontWeight::NORMAL,
                c("neutral-500"),
                note.into(),
            ))
    }

    // ── M13/M14 · Collapsible + accordion ────────────────────────────────────
    /// Disclosure interaction state.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum ClIx {
        /// closed, caret-right.
        Closed,
        /// hover: white-a4 fill on the trigger row.
        Hover,
        /// focus: white-a4 fill + 2px neutral-200 ring.
        Focus,
        /// open, caret-down.
        Open,
        /// disabled: 40%.
        Disabled,
    }

    /// Trigger row: h28, px8, gap 8, rx6, 2px transparent border — caret 14,
    /// label 12/500, optional count badge (h16 px5 rx999 neutral-200 fill,
    /// neutral-925 10/600).
    pub fn cl_trigger(
        label: impl Into<SharedString>,
        count: Option<usize>,
        ix: ClIx,
        mode: Mode,
    ) -> Div {
        let (bg, ring, caret, opacity) = match ix {
            ClIx::Closed => (None, None, IconName::ChevronRight, 1.0),
            ClIx::Hover => (Some(c("white-a4")), None, IconName::ChevronRight, 1.0),
            ClIx::Focus => (
                Some(c("white-a4")),
                Some(c("neutral-200")),
                IconName::ChevronRight,
                1.0,
            ),
            ClIx::Open => (None, None, IconName::ChevronDown, 1.0),
            ClIx::Disabled => (None, None, IconName::ChevronRight, 0.4),
        };
        let mut row = h_flex()
            .w_full()
            .h(px(28.))
            .px(px(8.))
            .gap(px(8.))
            .items_center()
            .rounded(px(6.))
            .border(px(2.))
            .border_color(ring.unwrap_or_else(|| c("transparent")))
            .opacity(opacity)
            .child(icon(caret, 14.).text_color(r(mode, "foreground")))
            .child(txt(
                12.,
                14.,
                FontWeight::MEDIUM,
                r(mode, "foreground"),
                label.into(),
            ));
        if let Some(bg) = bg {
            row = row.bg(bg);
        }
        if let Some(count) = count {
            row = row.child(
                h_flex()
                    .h(px(16.))
                    .px(px(5.))
                    .items_center()
                    .rounded_full()
                    .bg(c("neutral-200"))
                    .child(txt(
                        10.,
                        12.,
                        FontWeight::SEMIBOLD,
                        c("neutral-925"),
                        count.to_string().into(),
                    )),
            );
        }
        row
    }

    /// Accordion item: hairline bottom border; header h40 with the caret at the
    /// trailing edge; open body: padding 8 8 12, 12/400 neutral-300, lh 18.
    pub fn acc_item(
        title: impl Into<SharedString>,
        body: Option<impl Into<SharedString>>,
        ix: ClIx,
        mode: Mode,
    ) -> Div {
        let (bg, ring, caret) = match ix {
            ClIx::Closed => (None, None, IconName::ChevronDown),
            ClIx::Hover => (Some(c("white-a4")), None, IconName::ChevronDown),
            ClIx::Focus => (
                Some(c("white-a4")),
                Some(c("neutral-200")),
                IconName::ChevronDown,
            ),
            ClIx::Open => (None, None, IconName::ChevronUp),
            ClIx::Disabled => (None, None, IconName::ChevronDown),
        };
        let op = if ix == ClIx::Disabled { 0.4 } else { 1.0 };
        let mut header = h_flex()
            .w_full()
            .h(px(40.))
            .px(px(8.))
            .items_center()
            .rounded(px(6.))
            .border(px(2.))
            .border_color(ring.unwrap_or_else(|| c("transparent")))
            .opacity(op)
            .child(txt(
                12.,
                14.,
                FontWeight::MEDIUM,
                r(mode, "foreground"),
                title.into(),
            ))
            .child(div().flex_1())
            .child(icon(caret, 14.).text_color(r(mode, "foreground")));
        if let Some(bg) = bg {
            header = header.bg(bg);
        }
        let mut item = v_flex()
            .w_full()
            .border_b(px(1.))
            .border_color(c("white-a8"))
            .child(header);
        if let Some(body) = body {
            item = item.child(div().w_full().p(px(8.)).pb(px(12.)).child(txt(
                12.,
                18.,
                FontWeight::NORMAL,
                r(mode, "secondary-foreground"),
                body.into(),
            )));
        }
        item
    }

    // ── M15 · Alert ──────────────────────────────────────────────────────────
    /// Alert tone (well fill + tone icon/title).
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum AlertTone {
        /// neutral: surface-raised fill, white icon/title.
        Neutral,
        /// info: cyan well, cyan icon/title.
        Info,
        /// success: green well.
        Success,
        /// warning: amber well.
        Warning,
        /// danger: red well.
        Danger,
        /// accent: orange well.
        Accent,
    }

    /// Alert card: tone well, rx16, padding 12, gap 12, w460 — icon 16, title
    /// 12/500 tone ink, message 11/400 neutral-300 (w300), actions row, close
    /// icon-button (20×20, icon 14). `banner`: full width, square, hairline
    /// bottom border.
    pub fn alert_card(
        tone: AlertTone,
        glyph: IconName,
        title: impl Into<SharedString>,
        message: impl Into<SharedString>,
        action: Option<impl Into<SharedString>>,
        banner: bool,
        mode: Mode,
    ) -> Div {
        let (well, tone500, tone_text) = match tone {
            AlertTone::Neutral => (
                r(mode, "surface-raised"),
                r(mode, "foreground"),
                r(mode, "foreground"),
            ),
            AlertTone::Info => (c("cyan-900"), c("cyan-500"), c("cyan-300")),
            AlertTone::Success => (c("green-900"), c("green-500"), c("green-500")),
            AlertTone::Warning => (c("amber-900"), c("amber-500"), c("amber-500")),
            AlertTone::Danger => (c("red-900"), c("red-500"), c("red-300")),
            AlertTone::Accent => (c("orange-900"), c("orange-500"), c("orange-300")),
        };
        let mut actions = h_flex().gap(px(8.)).items_center();
        if let Some(action) = action {
            actions = actions.child(
                h_flex()
                    .h(px(24.))
                    .px(px(8.))
                    .items_center()
                    .rounded(px(6.))
                    .child(txt(
                        12.,
                        14.,
                        FontWeight::MEDIUM,
                        r(mode, "secondary-foreground"),
                        action.into(),
                    )),
            );
        }
        actions = actions.child(
            div()
                .size(px(20.))
                .rounded(px(6.))
                .flex()
                .items_center()
                .justify_center()
                .child(icon(IconName::X, 14.).text_color(r(mode, "secondary-foreground"))),
        );
        let mut card = h_flex()
            .gap(px(12.))
            .p(px(12.))
            .bg(well)
            .items_start()
            .child(icon(glyph, 16.).text_color(tone500))
            .child(
                v_flex()
                    .flex_1()
                    .gap(px(2.))
                    .child(txt(12., 14., FontWeight::MEDIUM, tone_text, title.into()))
                    .child(div().w(px(300.)).child(txt(
                        11.,
                        15.,
                        FontWeight::NORMAL,
                        r(mode, "secondary-foreground"),
                        message.into(),
                    ))),
            )
            .child(actions);
        if banner {
            card = card
                .w_full()
                .rounded(px(0.))
                .border_b(px(1.))
                .border_color(c("neutral-825"));
        } else {
            card = card.w(px(460.)).rounded(px(16.));
        }
        card
    }

    // ── M16 · Description list ───────────────────────────────────────────────
    /// Horizontal row: hairline bottom, py8, gap 16 — label w120 12/400 muted,
    /// value 12/400 foreground.
    pub fn dl_row(label: impl Into<SharedString>, value: Div, mode: Mode) -> Div {
        h_flex()
            .w(px(440.))
            .py(px(8.))
            .gap(px(16.))
            .border_b(px(1.))
            .border_color(c("white-a8"))
            .child(div().w(px(120.)).child(txt(
                12.,
                14.,
                FontWeight::NORMAL,
                r(mode, "muted-foreground"),
                label.into(),
            )))
            .child(value)
    }

    /// Vertical cell: label 11/400 muted above value, gap 2.
    pub fn dl_cell(
        label: impl Into<SharedString>,
        value: impl Into<SharedString>,
        mode: Mode,
    ) -> Div {
        v_flex()
            .gap(px(2.))
            .child(txt(
                11.,
                15.,
                FontWeight::NORMAL,
                r(mode, "muted-foreground"),
                label.into(),
            ))
            .child(txt(
                12.,
                14.,
                FontWeight::NORMAL,
                r(mode, "foreground"),
                value.into(),
            ))
    }

    /// Amount value: sign+digits 13/500 + currency 11/400 muted (pl3).
    pub fn dl_amount(
        sign: impl Into<SharedString>,
        digits: impl Into<SharedString>,
        currency: impl Into<SharedString>,
        ink: gpui_kit::Hsla,
        mode: Mode,
    ) -> Div {
        h_flex()
            .gap(px(1.))
            .items_end()
            .child(txt(13., 16., FontWeight::MEDIUM, ink, sign.into()))
            .child(txt(13., 16., FontWeight::MEDIUM, ink, digits.into()))
            .child(div().pl(px(3.)).child(txt(
                11.,
                15.,
                FontWeight::NORMAL,
                r(mode, "muted-foreground"),
                currency.into(),
            )))
    }

    /// Tag value chip: neutral-875 fill, rx4, h20, px6, gap 4 — 6px muted dot +
    /// 11/500 neutral-300 label.
    pub fn dl_tag(label: impl Into<SharedString>, mode: Mode) -> Div {
        h_flex()
            .h(px(20.))
            .px(px(6.))
            .gap(px(4.))
            .items_center()
            .rounded(px(4.))
            .bg(c("neutral-875"))
            .child(
                div()
                    .size(px(6.))
                    .rounded_full()
                    .bg(r(mode, "muted-foreground")),
            )
            .child(txt(
                11.,
                15.,
                FontWeight::MEDIUM,
                r(mode, "secondary-foreground"),
                label.into(),
            ))
    }

    /// Bordered list frame: 1px hairline border, rx16, px12.
    pub fn dl_bordered_frame(content: Div) -> Div {
        v_flex()
            .w(px(466.))
            .rounded(px(16.))
            .border(px(1.))
            .border_color(c("white-a8"))
            .px(px(12.))
            .child(content)
    }

    // ── M17 · Clipboard ──────────────────────────────────────────────────────
    /// Clipboard chip states.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum CbIx {
        /// idle: copy glyph.
        Idle,
        /// hover: white-a4 fill on the button, glyph brightens.
        Hover,
        /// copied: check glyph in success.
        Copied,
        /// focus: 2px neutral-200 ring on the button.
        Focus,
        /// disabled: 40%.
        Disabled,
    }

    /// Clipboard chip: neutral-950 fill, rx6, h32, pl10 pr4, gap 12 — value
    /// 12/400 foreground + copy button (24px hit, icon 14).
    pub fn clipboard_chip(value: impl Into<SharedString>, ix: CbIx, mode: Mode) -> Div {
        let (glyph, glyph_color, btn_bg, ring, opacity) = match ix {
            CbIx::Idle => (IconName::Copy, r(mode, "icon-muted"), None, None, 1.0),
            CbIx::Hover => (
                IconName::Copy,
                r(mode, "foreground"),
                Some(c("white-a4")),
                None,
                1.0,
            ),
            CbIx::Copied => (IconName::Check, r(mode, "success"), None, None, 1.0),
            CbIx::Focus => (
                IconName::Copy,
                r(mode, "icon-muted"),
                None,
                Some(c("neutral-200")),
                1.0,
            ),
            CbIx::Disabled => (IconName::Copy, r(mode, "icon-muted"), None, None, 0.4),
        };
        let mut btn = div()
            .size(px(24.))
            .rounded(px(6.))
            .flex()
            .items_center()
            .justify_center()
            .child(icon(glyph, 14.).text_color(glyph_color));
        if let Some(bg) = btn_bg {
            btn = btn.bg(bg);
        }
        if let Some(ring) = ring {
            btn = btn.border(px(2.)).border_color(ring);
        }
        h_flex()
            .h(px(32.))
            .pl(px(10.))
            .pr(px(4.))
            .gap(px(12.))
            .items_center()
            .rounded(px(6.))
            .bg(c("neutral-950"))
            .opacity(opacity)
            .child(txt(
                12.,
                14.,
                FontWeight::NORMAL,
                r(mode, "foreground"),
                value.into(),
            ))
            .child(btn)
    }

    /// "Copied" tooltip plate: neutral-100 fill, rx6, 0 4 12 black-a40 shadow,
    /// p4 8, 11/400 neutral-925 text.
    pub fn clipboard_tooltip(text: impl Into<SharedString>) -> Div {
        use gpui_kit::BoxShadow;
        div()
            .rounded(px(6.))
            .bg(c("neutral-100"))
            .p(px(4.))
            .px(px(8.))
            .refine_style(&StyleRefinement {
                box_shadow: Some(vec![
                    BoxShadow::new(px(0.), px(4.), c("black-a40")).blur_radius(px(12.)),
                ]),
                ..Default::default()
            })
            .child(txt(
                11.,
                15.,
                FontWeight::NORMAL,
                c("neutral-925"),
                text.into(),
            ))
    }

    // ── M18 · Pagination ─────────────────────────────────────────────────────
    /// Page-item state.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum PgIx {
        /// rest: transparent, neutral-300 number.
        Rest,
        /// hover: white-a4 fill, white number.
        Hover,
        /// pressed: white-a8 fill, white number.
        Pressed,
        /// current: white-a12 fill, white number.
        Current,
        /// focus: 2px neutral-200 ring.
        Focus,
        /// disabled: 40%.
        Disabled,
    }

    /// Page item: 28×28, rx6, number 12/400.
    pub fn page_item(n: usize, ix: PgIx) -> Div {
        let (bg, ring, ink, opacity) = match ix {
            PgIx::Rest => (None, None, c("neutral-300"), 1.0),
            PgIx::Hover => (Some(c("white-a4")), None, c("neutral-0"), 1.0),
            PgIx::Pressed => (Some(c("white-a8")), None, c("neutral-0"), 1.0),
            PgIx::Current => (Some(c("white-a12")), None, c("neutral-0"), 1.0),
            PgIx::Focus => (None, Some(c("neutral-200")), c("neutral-300"), 1.0),
            PgIx::Disabled => (None, None, c("neutral-300"), 0.4),
        };
        let mut el = div()
            .size(px(28.))
            .rounded(px(6.))
            .flex()
            .items_center()
            .justify_center()
            .opacity(opacity)
            .child(txt(12., 14., FontWeight::NORMAL, ink, n.to_string().into()));
        if let Some(bg) = bg {
            el = el.bg(bg);
        }
        if let Some(ring) = ring {
            el = el.border(px(2.)).border_color(ring);
        }
        el
    }

    /// Prev/next caret button: 28×28, rx6, caret 14.
    pub fn page_nav(glyph: IconName, ix: PgIx) -> Div {
        let (bg, opacity) = match ix {
            PgIx::Rest => (None, 1.0),
            PgIx::Hover => (Some(c("white-a4")), 1.0),
            PgIx::Pressed => (Some(c("white-a8")), 1.0),
            PgIx::Current => (Some(c("white-a12")), 1.0),
            PgIx::Focus => (None, 1.0),
            PgIx::Disabled => (None, 0.4),
        };
        let mut el = div()
            .size(px(28.))
            .rounded(px(6.))
            .flex()
            .items_center()
            .justify_center()
            .opacity(opacity)
            .child(icon(glyph, 14.).text_color(c("neutral-300")));
        if let Some(bg) = bg {
            el = el.bg(bg);
        }
        if ix == PgIx::Focus {
            el = el.border(px(2.)).border_color(c("neutral-200"));
        }
        el
    }

    /// Ellipsis: 12/400 neutral-400.
    pub fn page_ellipsis() -> Div {
        div()
            .size(px(28.))
            .flex()
            .items_center()
            .justify_center()
            .child(txt(
                12.,
                14.,
                FontWeight::NORMAL,
                c("neutral-400"),
                "…".into(),
            ))
    }

    /// Compact label between the carets: 12/400 neutral-300.
    pub fn page_compact_label(text: impl Into<SharedString>) -> Div {
        txt(12., 14., FontWeight::NORMAL, c("neutral-300"), text.into())
    }

    // ── M19 · Stepper ────────────────────────────────────────────────────────
    /// Step state.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum StIx {
        /// done: white-a12 disc + white check.
        Done,
        /// current: neutral-875 disc, neutral-200 ring, white number.
        Current,
        /// upcoming: transparent disc, neutral-700 ring, muted number/title.
        Upcoming,
        /// error: red well disc, danger ring + x, danger title.
        Error,
        /// disabled: 40%.
        Disabled,
    }

    /// One step: 24px indicator disc (1.5px ring) + text column (title 12/500,
    /// desc 11/400 muted), gap 8.
    pub fn step(
        n: usize,
        title: impl Into<SharedString>,
        desc: impl Into<SharedString>,
        ix: StIx,
        mode: Mode,
    ) -> Div {
        let (disc_bg, disc_ring, glyph, num_ink, title_ink, opacity) = match ix {
            StIx::Done => (
                c("white-a12"),
                c("white-a12"),
                Some(IconName::Check),
                c("neutral-0"),
                r(mode, "foreground"),
                1.0,
            ),
            StIx::Current => (
                c("neutral-875"),
                c("neutral-200"),
                None,
                c("neutral-0"),
                r(mode, "foreground"),
                1.0,
            ),
            StIx::Upcoming => (
                c("transparent"),
                c("neutral-700"),
                None,
                c("neutral-400"),
                r(mode, "muted-foreground"),
                1.0,
            ),
            StIx::Error => (
                c("red-900"),
                c("red-500"),
                Some(IconName::X),
                c("red-300"),
                c("red-300"),
                1.0,
            ),
            StIx::Disabled => (
                c("transparent"),
                c("neutral-700"),
                None,
                c("neutral-400"),
                r(mode, "muted-foreground"),
                0.4,
            ),
        };
        let mut disc = div()
            .size(px(24.))
            .rounded_full()
            .bg(disc_bg)
            .border(px(1.5))
            .border_color(disc_ring)
            .flex()
            .items_center()
            .justify_center();
        if let Some(glyph) = glyph {
            disc = disc.child(icon(glyph, 12.).text_color(num_ink));
        } else {
            disc = disc.child(txt(
                11.,
                15.,
                FontWeight::SEMIBOLD,
                num_ink,
                n.to_string().into(),
            ));
        }
        h_flex()
            .gap(px(8.))
            .items_center()
            .opacity(opacity)
            .child(disc)
            .child(
                v_flex()
                    .child(txt(12., 14., FontWeight::MEDIUM, title_ink, title.into()))
                    .child(txt(
                        11.,
                        15.,
                        FontWeight::NORMAL,
                        r(mode, "muted-foreground"),
                        desc.into(),
                    )),
            )
    }

    /// Connector line between steps: w40, 1.5px — neutral-700 after a done
    /// step, neutral-825 otherwise.
    pub fn step_connector(done: bool) -> Div {
        div().w(px(40.)).h(px(1.5)).bg(if done {
            c("neutral-700")
        } else {
            c("neutral-825")
        })
    }

