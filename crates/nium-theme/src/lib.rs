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
                page: color("#0c0c0f"),
                sidebar: color("#111114"),
                panel: color("#151518"),
                panel_raised: color("#1b1b20"),
                control: color("#242429"),
                control_hover: color("#303036"),
                border: color("#303038"),
                text: color("#fafafa"),
                secondary_text: color("#a1a1aa"),
                accent: color("#7c3aed"),
                accent_hover: color("#8b5cf6"),
                on_accent: color("#ffffff"),
                focus: color("#a78bfa"),
            },
        }
    }

    pub fn light() -> Self {
        Self {
            dark: false,
            palette: Palette {
                page: color("#f7f7f8"),
                sidebar: color("#fafafa"),
                panel: color("#ffffff"),
                panel_raised: color("#ffffff"),
                control: color("#f0f0f2"),
                control_hover: color("#e4e4e7"),
                border: color("#e0e0e5"),
                text: color("#18181b"),
                secondary_text: color("#52525b"),
                accent: color("#7c3aed"),
                accent_hover: color("#6d28d9"),
                on_accent: color("#ffffff"),
                focus: color("#7c3aed"),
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
