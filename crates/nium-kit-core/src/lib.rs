#![forbid(unsafe_code)]
//! Theme integration for Nium-native component families.

pub use nium_theme::NiumTheme;
pub use rune_kit_core::{Kit as NiumKit, root};
use rune_kit_core::{PaletteFocus, PaletteSeed};

/// Resolve Nium-owned tokens without discarding the native kit's accessible derived styles.
pub fn kit(theme: NiumTheme) -> NiumKit {
    let palette = theme.palette;
    let seed = PaletteSeed {
        bg: palette.page,
        fg: palette.text,
        accent: palette.accent,
    };
    let mut native = NiumKit::from_palette_focus(seed, PaletteFocus::Custom(palette.focus));
    native.c.bg_deep = palette.sidebar;
    native.c.bg_base = palette.panel;
    native.c.layer_01 = palette.panel_raised;
    native.c.bg_button_neutral = palette.control;
    native.c.hover = palette.control_hover;
    native.c.text_muted = palette.secondary_text;
    native.c.border_base = palette.border;
    native.c.border_focus = palette.focus;
    native.dark = theme.dark;
    native
}
