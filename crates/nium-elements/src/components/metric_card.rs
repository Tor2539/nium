use nium::{Color, El, col, row, text};
use nium_kit_core::NiumKit;
use nium_kit_feedback::{Badge, BadgeVariant, Progress};

use crate::components::{Panel, caption, display};
use crate::model::tone_color;
use crate::{Density, MetricLayout, PanelSurface, Tone, Trend};

/// A compact measure with a caller-supplied label, value and supporting detail.
pub struct MetricCard {
    label: String,
    value: String,
    detail: Option<String>,
    tone: Tone,
    trend: Trend,
    layout: MetricLayout,
}

impl MetricCard {
    pub fn new(label: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            value: value.into(),
            detail: None,
            tone: Tone::Neutral,
            trend: Trend::Flat,
            layout: MetricLayout::Stacked,
        }
    }

    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    pub fn trend(mut self, trend: Trend) -> Self {
        self.trend = trend;
        self
    }

    pub fn layout(mut self, layout: MetricLayout) -> Self {
        self.layout = layout;
        self
    }

    fn trend_text(&self) -> &'static str {
        match self.trend {
            Trend::Up => "↗ 12.4%",
            Trend::Flat => "→ 0.0%",
            Trend::Down => "↘ 3.1%",
        }
    }

    fn badge_variant(&self) -> BadgeVariant {
        match self.tone {
            Tone::Neutral => BadgeVariant::Neutral,
            Tone::Accent => BadgeVariant::Accent,
            Tone::Success => BadgeVariant::Success,
            Tone::Danger => BadgeVariant::Danger,
        }
    }

    fn build_content(&self, k: &NiumKit, color: Color) -> El {
        let trend = text(self.trend_text()).font(k.ty.small_medium).color(color);
        let value = display(k, &self.value).min_w(0.0);
        let label = caption(k, &self.label).min_w(0.0);
        match self.layout {
            MetricLayout::Stacked => col()
                .key("metric-stacked")
                .gap(6.0)
                .child(label)
                .child(value)
                .child(trend),
            MetricLayout::Inline => row()
                .key("metric-inline")
                .w_full()
                .min_w(0.0)
                .center_y()
                .gap(12.0)
                .child(label.grow(1.0))
                .child(value)
                .child(trend),
            MetricLayout::WithGauge => col()
                .key("metric-gauge")
                .gap(6.0)
                .child(label)
                .child(value)
                .child(
                    Progress::new(Some(match self.trend {
                        Trend::Up => 0.76,
                        Trend::Flat => 0.50,
                        Trend::Down => 0.28,
                    }))
                    .height(6.0)
                    .color(color)
                    .build(k),
                )
                .child(trend),
            MetricLayout::WithStatus => col()
                .key("metric-status")
                .gap(6.0)
                .child(label)
                .child(value)
                .child(
                    Badge::new(self.trend_text())
                        .variant(self.badge_variant())
                        .build(k)
                        .self_start(),
                ),
        }
    }

    pub fn build(self, k: &NiumKit) -> El {
        let color = tone_color(k, self.tone);
        let mut panel = Panel::new()
            .surface(PanelSurface::Raised)
            .density(Density::Regular)
            .child(self.build_content(k, color));
        if let Some(detail) = self.detail {
            panel = panel.child(caption(k, detail));
        }
        panel
            .build(k)
            .label(format!("{}: {}", self.label, self.value))
    }
}
