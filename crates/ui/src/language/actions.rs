// SPDX-License-Identifier: GPL-3.0-or-later
/// Action presets — states the gpui variant API does not carry.
use super::*;

/// Paint `button` as a solid fill of `variant`: `bg` at rest, `fg` as ink.
///
/// The variant itself stays applied — gpui-kit's `InteractiveElement::hover`
/// pseudo-state is a single slot the component claims inside its render, so an
/// instance override would panic ("hover style already set"); hover/press keep the
/// variant's own overlays (the tint @ ~20-40%, drawn over the refined fill), which
/// is the design's brightening press feedback on a solid surface.
fn solid_fill(
    button: Button,
    variant: ButtonVariant,
    bg: Option<Hsla>,
    fg: Option<Hsla>,
) -> Button {
    let mut button = button.with_variant(variant);
    if let Some(bg) = bg {
        button = button.bg(bg);
    }
    if let Some(fg) = fg {
        button = button.text_color(fg);
    }
    button
}

/// The design's pressed danger — solid red with the white glyph (ATOMS · 01: danger
/// is "calm until touched; subtle at rest, solid only when pressed"). gpui's
/// `danger()` renders the calm rest state; this paints the pressed fill for pressed
/// previews and confirm-destruct flows that must start loud.
pub fn solid_danger(button: Button, mode: Mode) -> Button {
    solid_fill(
        button,
        ButtonVariant::Danger,
        role_hsla(mode, "danger"),
        role_hsla(mode, "on-solid"),
    )
}

/// Paint a button as a FORCED interaction specimen (the gallery matrix's hover /
/// pressed columns, which are otherwise live-only and read as "rest" in a static
/// view). bg/fg come from the same roles the theme seats map to, so the forced
/// cell is pixel-identical to the real state.
pub fn forced_interaction(
    button: Button,
    variant: ButtonVariant,
    pressed: bool,
    mode: Mode,
) -> Button {
    let (bg, fg) = match variant {
        ButtonVariant::Primary => {
            if pressed {
                ("primary-active", "primary-foreground")
            } else {
                ("primary-hover", "primary-foreground")
            }
        }
        ButtonVariant::Danger => ("danger", "on-solid"),
        // outline is a ghost plate with a border (ATOMS · 01: hover/pressed are
        // white-alpha washes, not the solid control fill)
        ButtonVariant::Default => {
            if pressed {
                ("ghost-active", "icon-hover")
            } else {
                ("ghost-hover", "icon-hover")
            }
        }
        ButtonVariant::Ghost => {
            if pressed {
                ("ghost-active", "icon-hover")
            } else {
                ("ghost-hover", "icon-hover")
            }
        }
        _ => {
            if pressed {
                ("control-active", "icon")
            } else {
                ("control-hover", "icon-hover")
            }
        }
    };
    solid_fill(button, variant, role_hsla(mode, bg), role_hsla(mode, fg))
}
