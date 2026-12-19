#![forbid(unsafe_code)]

use nium_kit_core::{NiumTheme, kit};

#[test]
fn seed_tokens_become_native_kit_surfaces_controls_and_focus() {
    let theme = NiumTheme::dark();
    let native = kit(theme);
    assert_eq!(native.c.page, theme.palette.page);
    assert_eq!(native.c.bg_deep, theme.palette.sidebar);
    assert_eq!(native.c.bg_base, theme.palette.panel);
    assert_eq!(native.c.layer_01, theme.palette.panel_raised);
    assert_eq!(native.c.bg_button_neutral, theme.palette.control);
    assert_eq!(native.c.hover, theme.palette.control_hover);
    assert_eq!(native.c.text_muted, theme.palette.secondary_text);
    assert_eq!(native.c.border_focus, theme.palette.focus);
    assert!(native.dark);
}

#[test]
fn modern_type_and_control_metrics_are_shared_by_all_nium_components() {
    for theme in [NiumTheme::dark(), NiumTheme::light()] {
        let native = kit(theme);
        assert_eq!(native.ty.ui.size, 14.0);
        assert_eq!(native.ty.small.size, 12.0);
        assert_eq!(native.radius.md, 8.0);
        assert_eq!(
            native
                .metrics
                .button
                .expect("button metrics")
                .regular
                .height,
            32.0
        );
        assert_eq!(
            native
                .metrics
                .icon_button
                .expect("icon metrics")
                .regular
                .size,
            32.0
        );
        assert_eq!(native.metrics.field.expect("field metrics").height, 32.0);
        assert_eq!(native.c.submit_fg, theme.palette.on_accent);
        assert_eq!(native.c.submit_icon, theme.palette.on_accent);
        assert!(
            nium_theme::contrast_ratio(native.c.text_accent, native.c.bg_base) >= 4.5,
            "accent text contrast is {:.3} with dark={}",
            nium_theme::contrast_ratio(native.c.text_accent, native.c.bg_base),
            native.dark,
        );
    }
}

#[test]
fn light_and_dark_kits_do_not_share_luminance() {
    let dark = kit(NiumTheme::dark());
    let light = kit(NiumTheme::light());
    assert_ne!(dark.c.page.luminance(), light.c.page.luminance());
    assert_ne!(dark.dark, light.dark);
}
