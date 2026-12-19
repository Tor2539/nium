#![forbid(unsafe_code)]
//! Theme integration for Nium-native component families.

pub use nium_theme::NiumTheme;
use rune_kit_core::{
    ButtonMetrics, BySize, FieldMetrics, IconButtonMetrics, PaletteFocus, PaletteSeed,
};
pub use rune_kit_core::{Kit as NiumKit, root};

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
    native.c.border_muted = palette.border;
    native.c.text_faint = palette.secondary_text;
    native.c.submit_fg = palette.on_accent;
    native.c.submit_icon = palette.on_accent;
    native.c.text_accent = if theme.dark {
        nium_theme::color("#a78bfa")
    } else {
        palette.accent_hover
    };
    native.c.icon_accent = native.c.text_accent;
    native.dark = theme.dark;

    native.ty.ui.size = 14.0;
    native.ty.ui_medium.size = 14.0;
    native.ty.ui_compact.size = 14.0;
    native.ty.small.size = 12.0;
    native.ty.small.line_height = 16.0;
    native.ty.small_medium.size = 12.0;
    native.ty.small_medium.line_height = 16.0;
    native.radius = rune_kit_core::Radius {
        xs: 3.0,
        sm: 6.0,
        md: 8.0,
        lg: 12.0,
        xl: 16.0,
    };
    apply_control_metrics(&mut native);
    native
}

fn apply_control_metrics(native: &mut NiumKit) {
    let radius = native.radius;
    let button = |height, padding_x, radius, icon| ButtonMetrics {
        height,
        padding_x,
        radius,
        icon,
    };
    native.metrics.button = Some(BySize {
        mini: button(24.0, 8.0, radius.sm, 12.0),
        small: button(28.0, 10.0, radius.sm, 14.0),
        regular: button(32.0, 12.0, radius.md, 16.0),
        large: button(36.0, 14.0, radius.md, 16.0),
        extra_large: button(40.0, 16.0, radius.lg, 18.0),
    });
    native.metrics.icon_button = Some(BySize {
        mini: IconButtonMetrics {
            size: 24.0,
            radius: radius.sm,
            icon: 12.0,
        },
        small: IconButtonMetrics {
            size: 28.0,
            radius: radius.sm,
            icon: 14.0,
        },
        regular: IconButtonMetrics {
            size: 32.0,
            radius: radius.md,
            icon: 16.0,
        },
        large: IconButtonMetrics {
            size: 36.0,
            radius: radius.md,
            icon: 16.0,
        },
        extra_large: IconButtonMetrics {
            size: 40.0,
            radius: radius.lg,
            icon: 18.0,
        },
    });
    native.metrics.field = Some(FieldMetrics {
        height: 32.0,
        large_height: 40.0,
        padding_x: 12.0,
        radius: radius.md,
        focus_width: 2.0,
        focus_offset: 1.0,
    });
}
