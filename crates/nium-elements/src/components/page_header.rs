use nium::{El, TextStyle, col, row, text};
use nium_kit_core::NiumKit;

use crate::components::{caption, dot};
use crate::{Density, HeaderLeading};

/// A page title region with breadcrumb/back treatments and caller-owned actions.
pub struct PageHeader {
    title: String,
    description: Option<String>,
    density: Density,
    leading: HeaderLeading,
    leading_action: Option<El>,
    actions: Vec<El>,
}

impl PageHeader {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            description: None,
            density: Density::Regular,
            leading: HeaderLeading::None,
            leading_action: None,
            actions: Vec::new(),
        }
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }

    pub fn leading(mut self, leading: HeaderLeading) -> Self {
        self.leading = leading;
        self
    }

    /// Supply the interactive control for a back button or another custom leading treatment.
    pub fn leading_action(mut self, action: El) -> Self {
        self.leading_action = Some(action);
        self
    }

    pub fn action(mut self, action: El) -> Self {
        self.actions.push(action);
        self
    }

    pub fn build(self, k: &NiumKit) -> El {
        let leading = self.leading_action.or_else(|| match self.leading {
            HeaderLeading::None => None,
            HeaderLeading::Icon => Some(
                row()
                    .key("header-icon")
                    .size(32.0, 32.0)
                    .center()
                    .radius(k.radius.md)
                    .fill(k.c.layer_02)
                    .child(dot(k.c.text_accent, 10.0)),
            ),
            HeaderLeading::Breadcrumb => Some(
                row()
                    .key("breadcrumbs")
                    .role("navigation")
                    .label("Breadcrumb")
                    .gap(6.0)
                    .child(caption(k, "Workspace"))
                    .child(caption(k, "/"))
                    .child(caption(k, "Elements")),
            ),
            HeaderLeading::BackButton => Some(
                text("‹ Back")
                    .key("back-label")
                    .font(k.ty.ui_medium)
                    .color(k.c.text_muted),
            ),
        });
        let title_size = match self.density {
            Density::Mini | Density::Compact => 20.0,
            Density::Regular => 24.0,
            Density::Comfortable | Density::Spacious => 28.0,
        };
        let title = col()
            .key("heading")
            .grow(1.0)
            .min_w(0.0)
            .gap(5.0)
            .child(
                text(self.title.clone())
                    .key("title")
                    .font(TextStyle {
                        size: k.text_size(title_size),
                        line_height: k.text_size(title_size + 6.0),
                        ..k.ty.body_medium
                    })
                    .color(k.c.text_base)
                    .wrap(),
            )
            .children(self.description.map(|description| caption(k, description)));
        col()
            .role("group")
            .label(self.title)
            .w_full()
            .max_w_full()
            .min_w(0.0)
            .gap(self.density.gap())
            .children(leading)
            .child(
                row()
                    .key("title-row")
                    .w_full()
                    .min_w(0.0)
                    .center_y()
                    .gap(self.density.gap())
                    .child(title)
                    .child(
                        row()
                            .key("actions")
                            .gap(8.0)
                            .center_y()
                            .children(self.actions),
                    ),
            )
            .padding(self.density.padding())
            .fill(k.c.bg_base)
            .border(1.0, k.c.border_base)
            .radius(k.radius.lg)
    }
}
