// SPDX-License-Identifier: GPL-3.0-or-later
// `groups` presets, part a (included by mod.rs).




    fn txt(size: f32, lh: f32, w: FontWeight, color: gpui_kit::Hsla, s: SharedString) -> Div {
        div()
            .text_size(px(size))
            .line_height(px(lh))
            .font_weight(w)
            .text_color(color)
            .child(s)
    }

    // ── M8 · Toggle group ────────────────────────────────────────────────────
    /// Toggle-group interaction state.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum TgIx {
        /// rest: transparent fill, neutral-300 label.
        Rest,
        /// hover: white-a4 fill, white label.
        Hover,
        /// pressed: white-a8 fill, white label.
        Pressed,
        /// on: white-a12 fill, white label.
        On,
        /// focus: on-fill + 2px neutral-200 ring.
        Focus,
        /// disabled: 40% opacity.
        Disabled,
    }

    /// Segmented track: transparent, rx8, padding 2, gap 2.
    pub fn toggle_track(items: Div) -> Div {
        h_flex().p(px(2.)).gap(px(2.)).rounded(px(8.)).child(items)
    }

    /// One toggle item: h28, rx6, gap 6 — px12 with a label, px7 icon-only.
    pub fn toggle_item(
        label: Option<impl Into<SharedString>>,
        glyph: Option<IconName>,
        ix: TgIx,
    ) -> Div {
        let (bg, label_color, opacity) = match ix {
            TgIx::Rest => (None, c("neutral-300"), 1.0),
            TgIx::Hover => (Some(c("white-a4")), c("neutral-0"), 1.0),
            TgIx::Pressed => (Some(c("white-a8")), c("neutral-0"), 1.0),
            TgIx::On | TgIx::Focus => (Some(c("white-a12")), c("neutral-0"), 1.0),
            TgIx::Disabled => (None, c("neutral-300"), 0.4),
        };
        let mut item = h_flex()
            .h(px(28.))
            .gap(px(6.))
            .items_center()
            .rounded(px(6.))
            .opacity(opacity);
        item = if label.is_some() {
            item.px(px(12.))
        } else {
            item.px(px(7.))
        };
        if let Some(bg) = bg {
            item = item.bg(bg);
        }
        if ix == TgIx::Focus {
            item = item.border(px(2.)).border_color(c("neutral-200"));
        }
        if let Some(glyph) = glyph {
            item = item.child(icon(glyph, 14.).text_color(label_color));
        }
        if let Some(label) = label {
            item = item.child(txt(12., 14., FontWeight::MEDIUM, label_color, label.into()));
        }
        item
    }

    // ── M9 · Radio group ─────────────────────────────────────────────────────
    /// Radio-option interaction state.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum RgIx {
        /// rest: 1px neutral-750 ring, empty circle.
        Rest,
        /// checked: neutral-100 fill + neutral-925 6px dot.
        Checked,
        /// hover: white-a4 fill, neutral-650 ring.
        Hover,
        /// focus: 1.5px neutral-200 outer ring around a checked circle.
        Focus,
        /// invalid: 1.5px danger outer ring.
        Invalid,
        /// disabled: 40% opacity.
        Disabled,
    }

    /// One radio option: 20px ring (1px pad) + 16px circle + 12/400 label, gap 8.
    pub fn radio_option(label: impl Into<SharedString>, ix: RgIx) -> Div {
        let (ring_out, circle_bg, circle_line, dot, opacity) = match ix {
            RgIx::Rest => (
                c("transparent"),
                c("transparent"),
                c("neutral-750"),
                false,
                1.0,
            ),
            RgIx::Checked => (
                c("transparent"),
                c("neutral-100"),
                c("neutral-100"),
                true,
                1.0,
            ),
            RgIx::Hover => (
                c("transparent"),
                c("white-a4"),
                c("neutral-650"),
                false,
                1.0,
            ),
            RgIx::Focus => (
                c("neutral-200"),
                c("neutral-100"),
                c("neutral-100"),
                true,
                1.0,
            ),
            RgIx::Invalid => (c("red-500"), c("transparent"), c("neutral-750"), false, 1.0),
            RgIx::Disabled => (
                c("transparent"),
                c("transparent"),
                c("neutral-750"),
                false,
                0.4,
            ),
        };
        let mut circle = div()
            .size(px(16.))
            .rounded_full()
            .bg(circle_bg)
            .border(px(1.))
            .border_color(circle_line)
            .flex()
            .items_center()
            .justify_center();
        if dot {
            circle = circle.child(div().size(px(6.)).rounded_full().bg(c("neutral-925")));
        }
        h_flex()
            .gap(px(8.))
            .items_center()
            .opacity(opacity)
            .child(
                div()
                    .size(px(20.))
                    .rounded_full()
                    .p(px(1.))
                    .border(px(1.5))
                    .border_color(ring_out)
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(circle),
            )
            .child(txt(
                12.,
                14.,
                FontWeight::NORMAL,
                c("neutral-0"),
                label.into(),
            ))
    }

    /// Radio group stack: 12/500 group label, options column (gap 8) or row
    /// (gap 16), optional 11/400 help line (w240).
    pub fn radio_group(
        label: impl Into<SharedString>,
        help: Option<impl Into<SharedString>>,
        help_color: Option<gpui_kit::Hsla>,
        options: Div,
        horizontal: bool,
        mode: Mode,
    ) -> Div {
        let opts = if horizontal {
            h_flex().gap(px(16.)).child(options)
        } else {
            v_flex().gap(px(8.)).child(options)
        };
        let mut g = v_flex()
            .gap(px(8.))
            .child(txt(
                12.,
                14.,
                FontWeight::MEDIUM,
                r(mode, "foreground"),
                label.into(),
            ))
            .child(opts);
        if let Some(help) = help {
            g = g.child(
                div()
                    .w(px(240.))
                    .text_size(px(11.))
                    .line_height(px(15.))
                    .text_color(help_color.unwrap_or_else(|| r(mode, "muted-foreground")))
                    .child(help.into()),
            );
        }
        g
    }

    // ── M10 · Input group ────────────────────────────────────────────────────
    /// Input-group interaction state for the painted ladder.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum IgIx {
        /// rest: transparent 2px ring, neutral-750 prefix divider.
        Rest,
        /// hover: neutral-650 prefix divider.
        Hover,
        /// focus: white-a16 2px ring, neutral-300 divider.
        Focus,
        /// invalid: danger divider, danger label + warning glyph, danger help.
        Invalid,
        /// readonly: transparent field fill, neutral-825 divider, lock glyph.
        Readonly,
        /// disabled: whole group at 40%.
        Disabled,
    }

    /// Group label (12/500 foreground) + optional help (11/400, w270).
    pub fn ig_label(
        label: impl Into<SharedString>,
        help: Option<(SharedString, gpui_kit::Hsla)>,
        mode: Mode,
    ) -> Div {
        let mut col = v_flex().gap(px(6.)).child(txt(
            12.,
            14.,
            FontWeight::MEDIUM,
            r(mode, "foreground"),
            label.into(),
        ));
        if let Some((help, color)) = help {
            col = col.child(
                div()
                    .w(px(270.))
                    .text_size(px(11.))
                    .line_height(px(15.))
                    .text_color(color)
                    .child(help),
            );
        }
        col
    }

    /// One frame around field + addons: rx8, border 2px (transparent rest /
    /// white-a16 focus), padding 2, full width.
    pub fn ig_frame(content: Div, ix: IgIx) -> Div {
        let ring = if ix == IgIx::Focus {
            c("white-a16")
        } else {
            c("transparent")
        };
        let opacity = if ix == IgIx::Disabled { 0.4 } else { 1.0 };
        div()
            .w_full()
            .rounded(px(8.))
            .border(px(2.))
            .border_color(ring)
            .p(px(2.))
            .opacity(opacity)
            .child(content)
    }

    /// Sunken field: neutral-950 fill, rx6, h32 (transparent when readonly).
    pub fn ig_field(content: Div, ix: IgIx) -> Div {
        let bg = if ix == IgIx::Readonly {
            c("transparent")
        } else {
            c("neutral-950")
        };
        h_flex()
            .h(px(32.))
            .rounded(px(6.))
            .bg(bg)
            .overflow_hidden()
            .child(content)
    }

    /// Prefix addon: sunken fill, 1px right divider, px10, 12/400 muted text.
    pub fn ig_prefix(text: impl Into<SharedString>, ix: IgIx, mode: Mode) -> Div {
        let divider = match ix {
            IgIx::Rest | IgIx::Disabled => c("neutral-750"),
            IgIx::Hover => c("neutral-650"),
            IgIx::Focus => c("neutral-300"),
            IgIx::Invalid => c("red-500"),
            IgIx::Readonly => c("neutral-825"),
        };
        h_flex()
            .h(px(32.))
            .px(px(10.))
            .items_center()
            .bg(c("neutral-950"))
            .border_r(px(1.))
            .border_color(divider)
            .child(txt(
                12.,
                14.,
                FontWeight::NORMAL,
                r(mode, "muted-foreground"),
                text.into(),
            ))
    }

    /// Text slot inside the field: px10, gap 8.
    pub fn ig_text(text: impl Into<SharedString>, ix: IgIx, mode: Mode) -> Div {
        let color = if ix == IgIx::Invalid {
            r(mode, "danger-foreground")
        } else {
            r(mode, "foreground")
        };
        h_flex().px(px(10.)).gap(px(8.)).items_center().child(txt(
            12.,
            14.,
            FontWeight::NORMAL,
            color,
            text.into(),
        ))
    }

    /// Suffix addon slot: h-full, px4.
    pub fn ig_suffix(content: Div) -> Div {
        h_flex().h_full().px(px(4.)).items_center().child(content)
    }

    /// Inline ghost action button (Max): h24, px8, rx6, gap 6, 12/500 neutral-300.
    pub fn ig_button(label: impl Into<SharedString>, mode: Mode) -> Div {
        h_flex()
            .h(px(24.))
            .px(px(8.))
            .gap(px(6.))
            .items_center()
            .rounded(px(6.))
            .child(txt(
                12.,
                14.,
                FontWeight::MEDIUM,
                r(mode, "secondary-foreground"),
                label.into(),
            ))
    }

    // ── M11 · Dropdown button ───────────────────────────────────────────────
    /// Dropdown-button visual variant.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum DdVariant {
        /// light inverted fill (neutral-100).
        Primary,
        /// dark control fill (neutral-875).
        Secondary,
        /// transparent + 1px neutral-700 outline.
        Outline,
        /// transparent, no outline.
        Ghost,
    }

    /// Dropdown-button interaction state.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum DdIx {
        /// rest.
        Rest,
        /// hover on the main half (only that half lightens).
        HoverMain,
        /// hover on the caret half.
        HoverCaret,
        /// open: caret half pressed + duotone caret.
        Open,
        /// loading: spinner replaces the main icon.
        Loading,
        /// focus on the main half: 2px neutral-200 ring.
        FocusMain,
        /// disabled: both halves at 40%.
        Disabled,
    }

    /// Split button: two halves share one surface with a 1px seam — main half
    /// (px12, icon 14, label 12/500) + caret half (px8, caret 12). `variant`
    /// picks the fill scheme (primary light / secondary dark / outline / ghost).
    pub fn dropdown_button(
        label: impl Into<SharedString>,
        glyph: IconName,
        variant: DdVariant,
        ix: DdIx,
        _mode: Mode,
    ) -> Div {
        let (main_bg, caret_bg, ink, outline) = match (variant, ix) {
            (DdVariant::Primary, DdIx::Disabled) => (
                Some(c("neutral-100")),
                Some(c("neutral-100")),
                c("neutral-925"),
                None,
            ),
            (DdVariant::Primary, DdIx::HoverMain) => (
                Some(c("neutral-0")),
                Some(c("neutral-100")),
                c("neutral-925"),
                None,
            ),
            (DdVariant::Primary, DdIx::HoverCaret) => (
                Some(c("neutral-100")),
                Some(c("neutral-0")),
                c("neutral-925"),
                None,
            ),
            (DdVariant::Primary, DdIx::Open) => (
                Some(c("neutral-100")),
                Some(c("neutral-200")),
                c("neutral-925"),
                None,
            ),
            (DdVariant::Primary, _) => (
                Some(c("neutral-100")),
                Some(c("neutral-100")),
                c("neutral-925"),
                None,
            ),
            (DdVariant::Secondary, DdIx::HoverMain) => (
                Some(c("neutral-850")),
                Some(c("neutral-875")),
                c("neutral-0"),
                None,
            ),
            (DdVariant::Secondary, DdIx::HoverCaret) => (
                Some(c("neutral-875")),
                Some(c("neutral-850")),
                c("neutral-0"),
                None,
            ),
            (DdVariant::Secondary, DdIx::Open) => (
                Some(c("neutral-875")),
                Some(c("neutral-800")),
                c("neutral-0"),
                None,
            ),
            (DdVariant::Secondary, _) => (
                Some(c("neutral-875")),
                Some(c("neutral-875")),
                c("neutral-0"),
                None,
            ),
            (DdVariant::Outline, DdIx::HoverMain) => (
                Some(c("white-a4")),
                None,
                c("neutral-0"),
                Some(c("neutral-650")),
            ),
            (DdVariant::Outline, DdIx::HoverCaret) => (
                None,
                Some(c("white-a8")),
                c("neutral-0"),
                Some(c("neutral-650")),
            ),
            (DdVariant::Outline, _) => (None, None, c("neutral-0"), Some(c("neutral-700"))),
            (DdVariant::Ghost, DdIx::HoverMain) => {
                (Some(c("white-a4")), None, c("neutral-0"), None)
            }
            (DdVariant::Ghost, DdIx::HoverCaret) => {
                (None, Some(c("white-a4")), c("neutral-0"), None)
            }
            (DdVariant::Ghost, _) => (None, None, c("neutral-0"), None),
        };
        let opacity = if ix == DdIx::Disabled { 0.4 } else { 1.0 };
        let main_icon = if ix == DdIx::Loading {
            icon(IconName::LoaderCircle, 14.).text_color(ink)
        } else {
            icon(glyph, 14.).text_color(ink)
        };
        let mut main = h_flex()
            .h(px(32.))
            .px(px(12.))
            .gap(px(6.))
            .items_center()
            .opacity(opacity)
            .child(main_icon)
            .child(txt(12., 14., FontWeight::MEDIUM, ink, label.into()));
        if let Some(bg) = main_bg {
            main = main.bg(bg);
        }
        if let Some(line) = outline {
            main = main.border(px(1.)).border_color(line);
        }
        if ix == DdIx::FocusMain {
            main = main.border(px(2.)).border_color(c("neutral-200"));
        }
        let mut caret = h_flex()
            .h(px(32.))
            .px(px(8.))
            .items_center()
            .opacity(opacity)
            .child(icon(IconName::ChevronsUpDown, 12.).text_color(ink));
        if let Some(bg) = caret_bg {
            caret = caret.bg(bg);
        }
        if let Some(line) = outline {
            caret = caret.border(px(1.)).border_color(line);
        }
        // Outer clip gives the exact 6px-0-0-6 / 0-6-6-0 corner split.
        h_flex()
            .gap(px(1.))
            .rounded(px(6.))
            .overflow_hidden()
            .child(main)
            .child(caret)
    }

    // ── M12 · Hover card ─────────────────────────────────────────────────────
    /// Floating card: popover fill, rx12, 0 8 24 black-a60 shadow, padding 12,
    /// gap 12, w300 — no arrow.
    pub fn hover_card(content: Div, mode: Mode) -> Div {
        use gpui_kit::BoxShadow;
        div()
            .w(px(300.))
            .rounded(px(12.))
            .bg(r(mode, "popover"))
            .p(px(12.))
            .flex()
            .flex_col()
            .gap(px(12.))
            .refine_style(&StyleRefinement {
                box_shadow: Some(vec![
                    BoxShadow::new(px(0.), px(8.), c("black-a60")).blur_radius(px(24.)),
                ]),
                ..Default::default()
            })
            .child(content)
    }

    /// Card head: leading icon + text column (title 12/500, sub 11/400 muted).
    pub fn hc_head(
        glyph: IconName,
        title: impl Into<SharedString>,
        sub: impl Into<SharedString>,
        mode: Mode,
    ) -> Div {
        h_flex()
            .gap(px(12.))
            .items_center()
            .child(icon(glyph, 16.).text_color(r(mode, "foreground")))
            .child(
                v_flex()
                    .gap(px(2.))
                    .child(txt(
                        12.,
                        14.,
                        FontWeight::MEDIUM,
                        r(mode, "foreground"),
                        title.into(),
                    ))
                    .child(txt(
                        11.,
                        15.,
                        FontWeight::NORMAL,
                        r(mode, "muted-foreground"),
                        sub.into(),
                    )),
            )
    }

    /// Stat column: overline label 10/500 muted + amount (digits 13/500 + currency
    /// 11/400 muted, pl3).
    pub fn hc_stat(
        label: impl Into<SharedString>,
        digits: impl Into<SharedString>,
        currency: impl Into<SharedString>,
        ink: gpui_kit::Hsla,
        mode: Mode,
    ) -> Div {
        v_flex()
            .gap(px(2.))
            .child(txt(
                10.,
                12.,
                FontWeight::MEDIUM,
                r(mode, "muted-foreground"),
                label.into(),
            ))
            .child(
                h_flex()
                    .gap(px(1.))
                    .items_end()
                    .child(txt(13., 16., FontWeight::MEDIUM, ink, digits.into()))
                    .child(div().pl(px(3.)).child(txt(
                        11.,
                        15.,
                        FontWeight::NORMAL,
                        r(mode, "muted-foreground"),
                        currency.into(),
                    ))),
            )
    }

