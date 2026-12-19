#![forbid(unsafe_code)]
//! Nium-owned design tokens with deterministic contrast measurement.
//!
//! The palette is self-contained and carries no external application or model integration.

pub use rune_core::Color;
use rune_core::color::hex;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    pub page: Color,
    pub sidebar: Color,
    pub panel: Color,
    pub panel_raised: Color,
    pub control: Color,
    pub control_hover: Color,
    pub border: Color,
    pub text: Color,
    pub secondary_text: Color,
    pub accent: Color,
    pub accent_hover: Color,
    pub on_accent: Color,
    pub focus: Color,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NiumTheme {
    pub dark: bool,
    pub palette: Palette,
}

impl NiumTheme {
    pub fn dark() -> Self {
        Self {
            dark: true,
            palette: Palette {
                page: color("#101218"),
                sidebar: color("#14161e"),
                panel: color("#181b24"),
                panel_raised: color("#202431"),
                control: color("#232836"),
                control_hover: color("#2c3347"),
                border: color("#30384a"),
                text: color("#f1f3fa"),
                secondary_text: color("#aeb6ce"),
                accent: color("#afa4ee"),
                accent_hover: color("#c0b6f5"),
                on_accent: color("#181322"),
                focus: color("#c9bcff"),
            },
        }
    }

    pub fn light() -> Self {
        Self {
            dark: false,
            palette: Palette {
                page: color("#eef0f5"),
                sidebar: color("#f8f8fc"),
                panel: color("#ffffff"),
                panel_raised: color("#ffffff"),
                control: color("#e9ebf4"),
                control_hover: color("#e0e3f0"),
                border: color("#d1d5e1"),
                text: color("#222633"),
                secondary_text: color("#535d76"),
                accent: color("#7663c8"),
                accent_hover: color("#6856b6"),
                on_accent: color("#ffffff"),
                focus: color("#5b45b5"),
            },
        }
    }
}

/// Parse one authored RGB/ARGB token. Invalid design-token literals are programmer errors.
pub fn color(value: &str) -> Color {
    hex(value).unwrap_or_else(|| panic!("invalid Nium color literal {value}"))
}

/// Perceptual WCAG contrast ratio based on the renderer's linear-light luminance.
pub fn contrast_ratio(foreground: Color, background: Color) -> f32 {
    let (foreground, background) = (foreground.luminance(), background.luminance());
    (foreground.max(background) + 0.05) / (foreground.min(background) + 0.05)
}
