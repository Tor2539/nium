#![forbid(unsafe_code)]

use nium_theme::{NiumTheme, contrast_ratio};

#[test]
fn default_palette_contrast_means_rgba_not_premultiplied_guessing() {
    let dark = NiumTheme::dark();
    let light = NiumTheme::light();
    for theme in [dark, light] {
        let palette = theme.palette;
        assert!(contrast_ratio(palette.text, palette.panel) >= 4.5);
        assert!(contrast_ratio(palette.secondary_text, palette.panel) >= 4.5);
        assert!(contrast_ratio(palette.on_accent, palette.accent) >= 4.5);
        assert!(contrast_ratio(palette.focus, palette.control) >= 3.0);
    }
}

#[test]
fn monochrome_contrast_reference_and_theme_separation_are_deterministic() {
    assert!(
        (contrast_ratio(nium_theme::color("#ffffff"), nium_theme::color("#000000")) - 21.0).abs()
            < 0.001
    );
    assert_ne!(
        NiumTheme::dark().palette.panel,
        NiumTheme::light().palette.panel
    );
    assert_eq!(NiumTheme::dark().palette, NiumTheme::dark().palette);
}
