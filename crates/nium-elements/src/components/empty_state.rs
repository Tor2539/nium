use nium::{El, col, row};
use nium_kit_core::NiumKit;

use crate::components::{caption, dot, heading};
use crate::model::tone_color;
use crate::{EmptyLayout, Tone};

/// A useful zero-content presentation with an optional caller-owned action.
pub struct EmptyState {
    title: String,
    description: String,
    tone: Tone,
    layout: EmptyLayout,
    action: Option<El>,
}

impl EmptyState {
    pub fn new(title: impl Into<String>, description: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            description: description.into(),
            tone: Tone::Neutral,
            layout: EmptyLayout::Centered,
            action: None,
        }
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    pub fn layout(mut self, layout: EmptyLayout) -> Self {
        self.layout = layout;
        self
    }

    pub fn action(mut self, action: El) -> Self {
        self.action = Some(action);
        self
    }

    pub fn build(self, k: &NiumKit) -> El {
        let color = tone_color(k, self.tone);
        let mark = row()
            .size(
                if self.layout == EmptyLayout::Compact {
                    28.0
                } else {
                    40.0
                },
                if self.layout == EmptyLayout::Compact {
                    28.0
                } else {
                    40.0
                },
            )
            .center()
            .radius(20.0)
            .fill(k.c.layer_02)
            .child(dot(color, 8.0))
            .a11y_hidden();
        let words = col()
            .key("empty-copy")
            .min_w(0.0)
            .gap(5.0)
            .child(heading(k, &self.title))
            .child(caption(k, &self.description));
        let content = match self.layout {
            EmptyLayout::Centered => col()
                .key("empty-centered")
                .w_full()
                .min_h(144.0)
                .center()
                .gap(12.0)
                .child(mark)
                .child(words.items_center().max_w(360.0))
                .children(self.action),
            EmptyLayout::Leading => row()
                .key("empty-leading")
                .w_full()
                .min_w(0.0)
                .center_y()
                .gap(14.0)
                .child(mark)
                .child(words.grow(1.0))
                .children(self.action),
            EmptyLayout::Compact => row()
                .key("empty-compact")
                .w_full()
                .min_w(0.0)
                .center_y()
                .gap(10.0)
                .child(mark)
                .child(words.grow(1.0))
                .children(self.action),
        };
        content
            .role("group")
            .label(self.title)
            .description(self.description)
            .padding(12.0)
            .radius(k.radius.lg)
            .fill(k.c.bg_deep)
    }
}
