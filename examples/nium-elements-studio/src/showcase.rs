use nium::{El, TextStyle, col, row, text};
use nium_elements::{
    ButtonVariant, ControlSize, Density, EmptyLayout, EmptyState, FormColumns, FormGrid,
    MetricCard, MetricLayout, Panel, PanelSurface, Tone, Trend,
};
use nium_kit_controls::{Button, Slider, Switch};
use nium_kit_core::NiumKit;
use nium_kit_data::DescriptionList;
use nium_kit_feedback::{Badge, Callout, Progress};
use nium_kit_forms::TextInput;

use crate::{Page, State};

fn overview_header(kit: &NiumKit) -> El {
    row()
        .key("showcase/overview")
        .w_full()
        .min_w(0.0)
        .center_y()
        .gap(16.0)
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(8.0)
                .child(
                    text("Build a beautiful native desktop")
                        .font(TextStyle {
                            size: 32.0,
                            line_height: 40.0,
                            weight: 600.0,
                            ..kit.ty.body_medium
                        })
                        .color(kit.c.text_base)
                        .wrap(),
                )
                .child(
                    text("ชิ้นงาน UI ที่ใช้งานจริงสำหรับประกอบ Desktop ด้วย Rust — ปุ่ม กรอบ ฟอร์ม ข้อมูล และเลย์เอาต์ในชุดเดียว")
                        .font(kit.ty.body)
                        .color(kit.c.text_muted)
                        .wrap(),
                ),
        )
        .child(
            row()
                .gap(8.0)
                .center_y()
                .child(
                    Button::new("Browse 1,000 recipes")
                        .variant(ButtonVariant::Submit)
                        .control_size(ControlSize::Regular)
                        .on_press(|state: &mut State| {
                            state.page = Page::Catalog;
                            state.family = None;
                            state.offset = 0;
                        })
                        .build(kit)
                        .key("studio/browse"),
                )
                .child(
                    Button::new("About")
                        .variant(ButtonVariant::GhostMuted)
                        .control_size(ControlSize::Regular)
                        .on_press(|state: &mut State| state.dialog_open = true)
                        .build(kit)
                        .key("studio/dialog"),
                ),
        )
}

fn metrics(kit: &NiumKit) -> El {
    col()
        .key("showcase/metrics")
        .w_full()
        .min_w(0.0)
        .auto_fit_columns(190.0)
        .gap(12.0)
        .child(
            MetricCard::new("Native recipes", "1,000")
                .detail("Concrete renderable configurations")
                .tone(Tone::Accent)
                .trend(Trend::Up)
                .layout(MetricLayout::WithGauge)
                .build(kit),
        )
        .child(
            MetricCard::new("Families", "15")
                .detail("Actions, frames, data and desktop layouts")
                .layout(MetricLayout::WithStatus)
                .build(kit),
        )
        .child(
            MetricCard::new("Input methods", "2")
                .detail("Pointer and native keyboard events")
                .tone(Tone::Success)
                .trend(Trend::Flat)
                .layout(MetricLayout::Stacked)
                .build(kit),
        )
        .child(
            MetricCard::new("Appearances", "2")
                .detail("Neutral surfaces, violet accents, light and dark")
                .tone(Tone::Accent)
                .trend(Trend::Flat)
                .layout(MetricLayout::Inline)
                .build(kit),
        )
}

fn interactive_panel(state: &State, kit: &NiumKit) -> El {
    let run = Button::new("Run native action")
        .variant(ButtonVariant::Submit)
        .press_on_return(true)
        .on_press(|state: &mut State| {
            state.runs += 1;
            state.record(format!("Run native action #{}", state.runs));
        })
        .build(kit)
        .key("studio/run");
    let switch = Switch::new(state.active)
        .standard()
        .label("Preview mode")
        .on_toggle(|state: &mut State| {
            state.active = !state.active;
            state.record(if state.active {
                "Preview enabled"
            } else {
                "Preview paused"
            });
        })
        .build(kit)
        .key("studio/active");
    let slider = Slider::new("showcase-intensity", state.intensity)
        .range(0.0..=1.0)
        .step(0.01)
        .label("Accent intensity")
        .value_text(format!("{:.0} percent", state.intensity * 100.0))
        .fill()
        .on_change(|state: &mut State, value, done| {
            state.intensity = value;
            if done {
                state.record(format!("Intensity {:.0}%", value * 100.0));
            }
        })
        .build(kit)
        .key("studio/intensity");
    let input = TextInput::new(&state.workspace)
        .label("Workspace name")
        .placeholder("Workspace name")
        .width(None)
        .on_edit(|state: &mut State| &mut state.workspace)
        .build(kit)
        .key("studio/workspace");
    let fields = FormGrid::new()
        .columns(FormColumns::Two)
        .density(Density::Compact)
        .field("Workspace", input)
        .field_with_hint(
            "Accent",
            slider,
            "Arrow keys work when the slider is focused",
        )
        .build(kit);
    Panel::new()
        .surface(PanelSurface::Raised)
        .density(Density::Regular)
        .child(
            row()
                .w_full()
                .center_y()
                .gap(10.0)
                .child(
                    col().grow(1.0).min_w(0.0).gap(4.0).child(
                        text("Interactive controls")
                            .font(kit.ty.ui_medium)
                            .color(kit.c.text_base),
                    ),
                )
                .child(run),
        )
        .child(
            text("Real application state, not screenshot-only controls.")
                .font(kit.caption())
                .color(kit.c.text_muted),
        )
        .child(fields)
        .child(switch)
        .build(kit)
        .key("showcase/interactive")
}

fn state_panel(state: &State, kit: &NiumKit) -> El {
    Panel::new()
        .surface(PanelSurface::Base)
        .density(Density::Regular)
        .child(text("Live state inspector").font(kit.ty.ui_medium).color(kit.c.text_base))
        .child(
            Callout::success()
                .title("Application-owned state")
                .description("Every value below is read from the current studio state; no backend is implied.")
                .build(kit),
        )
        .child(
            Progress::new(Some(state.intensity))
                .label("Accent intensity")
                .show_value()
                .build(kit),
        )
        .child(
            DescriptionList::new()
                .label("Current values")
                .dividers(true)
                .item("Native actions", state.runs.to_string())
                .item("Preview mode", if state.active { "Enabled" } else { "Paused" })
                .item("Appearance", if state.dark { "Dark" } else { "Light" })
                .item("Workspace", if state.workspace.text.is_empty() { "Untitled" } else { &state.workspace.text })
                .build(kit),
        )
        .build(kit)
        .key("showcase/state")
}

fn event_panel(state: &State, kit: &NiumKit) -> El {
    if state.events.is_empty() {
        return EmptyState::new(
            "Your desktop is ready",
            "Press a button, move the slider or browse a recipe to create a real interaction event.",
        )
        .tone(Tone::Accent)
        .layout(EmptyLayout::Compact)
        .build(kit)
        .key("showcase/events");
    }
    let mut events = col().gap(7.0);
    for (index, event) in state.events.iter().enumerate() {
        events = events.child(
            row()
                .key(format!("event-{index}"))
                .gap(8.0)
                .center_y()
                .child(Badge::new((state.events.len() - index).to_string()).build(kit))
                .child(
                    text(event)
                        .font(kit.ty.ui)
                        .color(kit.c.text_base)
                        .wrap()
                        .grow(1.0)
                        .min_w(0.0),
                ),
        );
    }
    Panel::new()
        .surface(PanelSurface::Recessed)
        .child(
            text("Recent native events")
                .font(kit.ty.ui_medium)
                .color(kit.c.text_base),
        )
        .child(events)
        .build(kit)
        .key("showcase/events")
}

pub fn view(state: &State, kit: &NiumKit) -> El {
    col()
        .key("showcase")
        .w_full()
        .max_w_full()
        .min_w(0.0)
        .padding(24.0)
        .gap(20.0)
        .child(overview_header(kit))
        .child(metrics(kit))
        .child(
            col()
                .key("showcase/workspaces")
                .w_full()
                .min_w(0.0)
                .auto_fit_columns(320.0)
                .gap(16.0)
                .child(interactive_panel(state, kit))
                .child(state_panel(state, kit)),
        )
        .child(event_panel(state, kit))
}
