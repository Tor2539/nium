use nium::{El, col, row};
use nium_kit_core::NiumKit;

use crate::{Density, ToolbarLayout};

/// A reusable arrangement for caller-owned actions in a toolbar or footer.
pub struct ActionBar {
    density: Density,
    layout: ToolbarLayout,
    actions: Vec<El>,
}

impl ActionBar {
    pub fn new() -> Self {
        Self {
            density: Density::Regular,
            layout: ToolbarLayout::Leading,
            actions: Vec::new(),
        }
    }

    pub fn density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }

    pub fn layout(mut self, layout: ToolbarLayout) -> Self {
        self.layout = layout;
        self
    }

    pub fn action(mut self, action: El) -> Self {
        self.actions.push(action);
        self
    }

    pub fn actions(mut self, actions: impl IntoIterator<Item = El>) -> Self {
        self.actions.extend(actions);
        self
    }

    pub fn build(self, k: &NiumKit) -> El {
        let gap = self.density.gap();
        let content = if self.layout == ToolbarLayout::Split {
            let split_at = self.actions.len().div_ceil(2);
            let mut actions = self.actions.into_iter();
            let leading = actions.by_ref().take(split_at).collect::<Vec<_>>();
            let trailing = actions.collect::<Vec<_>>();
            row()
                .key("split-actions")
                .w_full()
                .min_w(0.0)
                .center_y()
                .gap(gap)
                .child(row().key("leading").gap(gap).children(leading))
                .child(col().grow(1.0).a11y_hidden())
                .child(row().key("trailing").gap(gap).children(trailing))
        } else {
            let content = row()
                .key("actions")
                .w_full()
                .min_w(0.0)
                .center_y()
                .gap(gap)
                .children(self.actions);
            match self.layout {
                ToolbarLayout::Leading => content.justify_start(),
                ToolbarLayout::Centered => content.justify_center(),
                ToolbarLayout::End => content.justify_end(),
                ToolbarLayout::Wrapped => content.flex_wrap().justify_start(),
                ToolbarLayout::Split => unreachable!(),
            }
        };
        col()
            .role("toolbar")
            .label("Actions")
            .w_full()
            .max_w_full()
            .min_w(0.0)
            .padding(self.density.padding())
            .fill(k.c.bg_base)
            .border(1.0, k.c.border_base)
            .radius(k.radius.md)
            .child(content)
    }
}

impl Default for ActionBar {
    fn default() -> Self {
        Self::new()
    }
}
