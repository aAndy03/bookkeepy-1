// SPDX-License-Identifier: GPL-3.0-or-later
//! The design-language **toolkit** — how any component (existing gpui-kit or new
//! Bookkeepy widget) gets the exact design look without re-deriving it (RULE-UI-005/007).
//!
//! Two layers, in order:
//!
//! 1. **The theme bridge** (`crate::theme`) is the primary method: it maps every
//!    `ThemeConfig` seat to a `data/theme/` token, so the stock components' defaults
//!    already ARE the design language. A new component that only uses themed seats
//!    needs nothing from here.
//! 2. **These preset modules** cover what the config cannot reach — per-family
//!    builders that take the component's own public API and pin the sheet-exact
//!    geometry/fills from the tokens. Prefer adding a preset here over styling at
//!    a call site: one place, token-driven, testable.
//!
//! Token names are the TOKENS · Bookkeepy v1 sheet's (`surface-raised`, `control`,
//! `white-a8`, `space-8`, radius role `card` …). No value originates in code: every
//! color/size resolves through the active theme mode's `data/theme/*.toml` tokens; a
//! corrupted token degrades to the component's own themed fallback instead of panicking
//! (RULE-DATA-001/003).
use bookkeepy_primary_data::theme::{Mode, colors, palette, radii, spacing};
use gpui_kit::component::button::{Button, ButtonRounded, ButtonVariant, ButtonVariants as _};
use gpui_kit::component::color_picker::ColorPicker;
use gpui_kit::component::theme::try_parse_color;
use gpui_kit::component::{Sizable as _, Size};
use gpui_kit::{Hsla, Styled as _, px};
/// Resolve a raw token value into a [`Hsla`]; `None` degrades to the component's own
/// themed fallback (RULE-DATA-003: corrupted data never panics the UI).
/// Public so gallery call-sites can pin sheet-exact token colors where a component has
/// no theme seat for them.
pub fn token_hsla(value: &str) -> Option<Hsla> {
    try_parse_color(value).ok()
}
/// Resolve a semantic color role of `mode` (e.g. `"surface-raised"`) into a [`Hsla`].
pub fn role_hsla(mode: Mode, role: &str) -> Option<Hsla> {
    colors(mode).get(role).and_then(token_hsla)
}
/// Resolve a raw palette alias (e.g. `"white-a8"`, `"cyan-900"`) into a [`Hsla`].
pub fn prim_hsla(alias: &str) -> Option<Hsla> {
    palette().get(alias).and_then(|s| token_hsla(s))
}
/// A radius role (`control`, `card`, `popover`, `dialog` …) as px (TOKENS §05 roles).
pub fn radius_role(name: &str) -> f32 {
    radii().roles.get(name).copied().unwrap_or(6) as f32
}
/// A radius tier (`sm`, `md`, `lg`, `viewport` …) as px (TOKENS §05 tiers).
pub fn radius_tier(name: &str) -> f32 {
    radii().tiers.get(name).copied().unwrap_or(6) as f32
}
/// A spacing scale token (`"space-8"` = 32px) as u32 (TOKENS §04 scale).
pub fn space(step: &str) -> u32 {
    spacing().scale.get(step).copied().unwrap_or(8)
}
#[cfg(test)]
pub use actions::solid_danger;
pub use controls::{ControlSize, button_size, color_picker_size, icon_button_size};

/// Action presets — states the gpui variant API does not carry.
pub mod actions;
/// Composed atoms — the design-language atoms the gallery showcases AND the app reuses
/// (doc 04 §4.9 / ADR-0017: one component set, the gallery is only a harness). These are
/// the ATOMS · 01 building blocks where gpui-kit's stock component cannot express the
/// drawn design (suffix at caption size, highlight well, external-link glyph, duotone
/// weight) — each is a thin composition over the styled component + tokens, so there is
/// exactly one place to change the look.
pub mod atoms;
/// Choice-control specimens — ATOMS · 02 checkbox / radio / switch / toggle / slider.
///
/// gpui-kit 0.11 draws these controls' inner track/indicator as CHILD elements fed by
/// theme seats (so the live rest/on cells are pixel-right through the theme bridge),
/// but hover/pressed/focus are live-only pseudo-states with no state flag. The gallery
/// matrix therefore paints those columns with these composed specimens — same tokens,
/// same geometry as the sheet — while the rest/on/mixed cells stay LIVE components you
/// can click. All colors resolve through roles/aliases, never literals.
pub mod choice;
/// Control presets — the ATOMS · 01 control-size scale (20/24/32/40px with radii
/// sm/md/md/lg = 4/6/6/8). The old sheets drew the scale on buttons only; gpui-kit 0.11
/// carries more size-aware components, and every one of them is sized through this
/// scale, so the whole gallery stays on the same ladder.
pub mod controls;
/// Display presets — badges/tags/avatars per ATOMS · 02 + TOKENS §02: tags are pills on
/// the hue wells (900) with the light tint (300) as ink; the neutral tag sits on
/// `control`; avatars are borderless circles.
pub mod display;
/// Feedback presets — alert banners are the design's hue WELL fills (900) with NO border
/// and the card radius (MOLECULES · 02 alert: rx16 in the semantic well, light glyph).
/// gpui's alert bg is a 4% hue wash; this pins the drawn well fill per tone.
pub mod feedback;
/// Feedback specimens — ATOMS · 03 progress / spinner / skeleton / tooltip / scrollbar
/// painted plates. Live variants (stock `Progress`/`Spinner`/`Skeleton`, real tooltips,
/// real scrollbars) ride the theme seats; these compositions pin the sheet-exact values
/// for the static gallery cells.
pub mod feedback2;
/// Field specimens — ATOMS · 03 input / number input / textarea. The LIVE text input
/// (`Input::new(&state)`) renders rest/focus through the theme seats; hover, loading,
/// disabled, invalid and readonly have no live flag in gpui 0.11, so the gallery paints
/// those columns with these composed cells — same tokens, same geometry as the sheet.
pub mod fields;
/// Media & misc atoms — ATOMS · 04 sheet: OTP cells, image frames, rating stars,
/// marker rows. Painted specimens pin the sheet-exact geometry from the tokens; the
/// gallery's rest cells use the live stock `OtpInput` / `img()` / `Rating` / `Marker`.
pub mod media;
/// Shell presets — TEMPLATES · shell + ORGANISMS · 01, so the app shell and any new
/// window build identically from the tokens: one call per shell region.
pub mod shell;
/// Surface presets — the design's panel surfaces (TOKENS §02 surfaces: `surface`
/// #171717 spec panels, `surface-raised` #1c1c1c cards, `popover` #222222 floating
/// panels). All borderless — the design language avoids hard separators.
pub mod surface;
// ── MOLECULES · 01 — popover / menu / select / combobox ──────────────────────
/// Popup surfaces + menu rows (MOLECULES · 01). The floating panel: `popover`
/// fill (#222 dark), hairline `border-subtle`, 0 8 24 black-a60 shadow, rx12,
/// padding 4 for lists / 12 for popover cards.
pub mod popups;
// ── MOLECULES · 01 — date picker ──────────────────────────────────────────────
/// Date-picker calendar pieces (MOLECULES · 01).
pub mod pickers;
// ── MOLECULES · 01 — tabs / empty ─────────────────────────────────────────────
/// Group/disclosure/feedback molecule presets — MOLECULES · 02 sheet
/// (toggle group, radio group, input group, dropdown button, hover card,
/// collapsible, accordion, alert, description list, clipboard, pagination,
/// stepper). Painted cells pin the sheet-exact geometry; rest cells in the
/// gallery are the live stock components.
pub mod groups;
/// Tabs + empty states (MOLECULES · 01).
pub mod structure;
// ── MOLECULES · 03 — calendar, time field, color picker, attachment ───────────
/// M20–M23 sheet presets (references/designlanguage MOLECULES · 03). Day cells
/// reuse [`super::pickers::day_cell`] — its state colors match this sheet 1:1.
pub mod temporal;
// ── ORGANISMS · 01 — title bar, sidebar, dialog, alert, notification, table ───
/// COMPONENTS · bookkeepy custom — the app's own atoms/molecules/board parts (C1–C10).
/// Each painter is token-driven and reusable anywhere in the app, not just the gallery.
pub mod custom;
/// O1–O8 sheet presets (references/designlanguage ORGANISMS · 01).
pub mod organisms;
/// Live-primitive restyle layer ("primitives" of the design language, RULE-UI-005/007):
/// wrappers that pin the design's px metrics on STOCK gpui-kit components so the live
/// elements render 1:1 with the sheet even though the app's rem root is the 12px `body`
/// token (gpui-kit's rem-based ladders assume 16px). Use these at every call site instead
/// of restating values.
pub mod primitives;
#[cfg(test)]
mod tests;
