mod action_bar;
mod desktop_shell;
mod empty_state;
mod form_grid;
mod metric_card;
mod page_header;
mod panel;

pub use action_bar::ActionBar;
pub use desktop_shell::DesktopShell;
pub use empty_state::EmptyState;
pub use form_grid::FormGrid;
pub use metric_card::MetricCard;
pub use page_header::PageHeader;
pub use panel::Panel;

use nium::{Color, El, TextStyle, el, text};
use nium_kit_core::NiumKit;

pub(crate) fn caption(k: &NiumKit, value: impl nium::IntoTextStr) -> El {
    text(value).font(k.caption()).color(k.c.text_muted).wrap()
}

pub(crate) fn heading(k: &NiumKit, value: impl nium::IntoTextStr) -> El {
    text(value).font(k.ty.ui_medium).color(k.c.text_base).wrap()
}

pub(crate) fn display(k: &NiumKit, value: impl nium::IntoTextStr) -> El {
    text(value)
        .font(TextStyle {
            size: k.text_size(30.0),
            line_height: k.text_size(36.0),
            ..k.ty.body_medium
        })
        .color(k.c.text_base)
}

pub(crate) fn dot(color: Color, diameter: f32) -> El {
    el().size(diameter, diameter)
        .radius(diameter * 0.5)
        .fill(color)
        .a11y_hidden()
}
