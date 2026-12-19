use nium::{El, col, row, text};
use nium_kit_controls::{Button, ButtonVariant, ControlSize, Slider};
use nium_kit_core::NiumKit;
use nium_kit_feedback::Badge;

use super::EventSink;
use crate::components::{caption, heading};
use crate::*;

pub(super) fn build<S: 'static>(
    spec: &RecipeSpec,
    k: &NiumKit,
    values: &PreviewValues,
    events: EventSink<S>,
) -> El {
    match spec {
        RecipeSpec::Panel {
            surface,
            density,
            corner,
        } => Panel::new()
            .surface(*surface)
            .density(*density)
            .corner(*corner)
            .child(heading(k, "Composable desktop panel"))
            .child(caption(
                k,
                "Caller-owned content sits inside a real tokenised native frame.",
            ))
            .child(
                row().gap(8.0).child(Badge::new("Reusable").build(k)).child(
                    Badge::new("Native")
                        .variant(nium_kit_feedback::BadgeVariant::Accent)
                        .build(k),
                ),
            )
            .build(k)
            .max_w(560.0),
        RecipeSpec::MetricCard {
            tone,
            trend,
            layout,
        } => MetricCard::new("Active projects", "128")
            .detail("Sample content for this recipe; applications supply their own values.")
            .tone(*tone)
            .trend(*trend)
            .layout(*layout)
            .build(k)
            .max_w(440.0),
        RecipeSpec::EmptyState {
            tone,
            layout,
            action,
        } => {
            let empty = EmptyState::new(
                "No saved views",
                "Create a reusable view from the current desktop composition.",
            )
            .tone(*tone)
            .layout(*layout);
            let empty = if *action {
                empty.action(
                    Button::new("Create view")
                        .variant(ButtonVariant::Submit)
                        .on_press(events.press())
                        .build(k),
                )
            } else {
                empty
            };
            empty.build(k).max_w(620.0)
        }
        RecipeSpec::PageHeader {
            density,
            leading,
            action,
        } => {
            let mut header = PageHeader::new("Component library")
                .description("Native building blocks for a polished desktop workspace.")
                .density(*density)
                .leading(*leading);
            if *leading == HeaderLeading::BackButton {
                header = header.leading_action(
                    Button::new("‹ Back")
                        .variant(ButtonVariant::Ghost)
                        .on_press(events.navigate("back"))
                        .build(k),
                );
            }
            if *action {
                header = header.action(
                    Button::new("New element")
                        .variant(ButtonVariant::Submit)
                        .control_size(ControlSize::Small)
                        .on_press(events.press())
                        .build(k),
                );
            }
            header.build(k).max_w(760.0)
        }
        RecipeSpec::FormGrid {
            density,
            columns,
            inline_labels,
        } => {
            let mut form = FormGrid::new()
                .density(*density)
                .columns(*columns)
                .inline_labels(*inline_labels);
            const LABELS: &[&str] = &[
                "Workspace",
                "Density",
                "Accent",
                "Contrast",
                "Radius",
                "Spacing",
                "Opacity",
                "Scale",
            ];
            for (index, label) in LABELS.iter().enumerate() {
                let slider = Slider::new(format!("form-slider-{index}"), values.fields[index])
                    .range(0.0..=1.0)
                    .step(0.01)
                    .label(*label)
                    .hide_label()
                    .control_size(ControlSize::Small)
                    .fill()
                    .on_change(events.field_changed(index))
                    .build(k);
                form = form.field(*label, slider);
            }
            form.build(k).max_w(820.0)
        }
        RecipeSpec::Toolbar { density, layout } => {
            let mut bar = ActionBar::new().density(*density).layout(*layout);
            for (index, label) in ["New", "Duplicate", "Share", "More"]
                .into_iter()
                .enumerate()
            {
                let variant = match index {
                    0 => ButtonVariant::Submit,
                    1 => ButtonVariant::Neutral,
                    2 => ButtonVariant::Outline,
                    _ => ButtonVariant::GhostMuted,
                };
                bar = bar.action(
                    Button::new(label)
                        .variant(variant)
                        .control_size(ControlSize::Small)
                        .on_press(events.press())
                        .build(k),
                );
            }
            bar.build(k).max_w(760.0)
        }
        RecipeSpec::DesktopShell {
            navigation,
            content,
            density,
        } => {
            let mut shell = DesktopShell::new()
                .navigation(*navigation)
                .content_layout(*content)
                .density(*density);
            for (index, destination) in ["overview", "elements", "layouts", "settings"]
                .into_iter()
                .enumerate()
            {
                let label = if *navigation == ShellNavigation::Rail {
                    format!("{:02}", index + 1)
                } else {
                    match destination {
                        "overview" => "Overview".to_owned(),
                        "elements" => "Elements".to_owned(),
                        "layouts" => "Layouts".to_owned(),
                        _ => "Settings".to_owned(),
                    }
                };
                shell = shell.navigation_items([Button::new(label)
                    .variant(if index == 0 {
                        ButtonVariant::Neutral
                    } else {
                        ButtonVariant::Ghost
                    })
                    .control_size(ControlSize::Small)
                    .on_press(events.navigate(destination))
                    .build(k)
                    .w_full()]);
            }
            for index in 0..6 {
                let card = Panel::new()
                    .surface(if index == 0 {
                        PanelSurface::Accent
                    } else {
                        PanelSurface::Raised
                    })
                    .density(Density::Compact)
                    .child(
                        col()
                            .w_full()
                            .min_w(0.0)
                            .gap(5.0)
                            .child(
                                text(format!("Workspace block {}", index + 1))
                                    .font(k.ty.ui_medium)
                                    .color(k.c.text_base)
                                    .wrap(),
                            )
                            .child(caption(k, "Native content supplied by the application.")),
                    )
                    .build(k);
                shell = shell.content([card]);
            }
            shell.build(k).max_w(900.0)
        }
        _ => unreachable!("native recipes are handled before composed recipes"),
    }
}
