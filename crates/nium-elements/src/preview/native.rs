use nium::El;
use nium_kit_controls::{Button, ControlSize, IconButton, Link, Slider};
use nium_kit_core::NiumKit;
use nium_kit_data::{DescriptionList, ListRow};
use nium_kit_feedback::{Badge, Callout};

use super::EventSink;
use crate::{RecipeSpec, SliderMode};

pub(super) fn build<S: 'static>(
    spec: &RecipeSpec,
    k: &NiumKit,
    value: f32,
    events: EventSink<S>,
) -> Option<El> {
    let element = match spec {
        RecipeSpec::Button {
            variant,
            size,
            state,
        } => Button::new("Run native action")
            .variant(*variant)
            .control_size(*size)
            .state(*state)
            .press_on_return(true)
            .on_press(events.press())
            .build(k),
        RecipeSpec::IconButton {
            variant,
            size,
            state,
        } => IconButton::new(k.glyph.copy)
            .label("Copy element")
            .variant(*variant)
            .control_size(*size)
            .state(*state)
            .press_on_return(true)
            .on_press(events.press())
            .build(k),
        RecipeSpec::Link {
            variant,
            underline,
            size,
            state,
        } => Link::new("Open element details")
            .variant(*variant)
            .underline(*underline)
            .control_size(*size)
            .state(*state)
            .on_press(events.press())
            .build(k),
        RecipeSpec::Slider { size, state, mode } => {
            let slider = Slider::new("recipe-slider", value)
                .range(0.0..=1.0)
                .step(0.01)
                .label("Element intensity")
                .value_text(format!("{:.0} percent", value.clamp(0.0, 1.0) * 100.0))
                .control_size(*size)
                .state(*state)
                .fill()
                .on_change(events.changed());
            let slider = if *mode == SliderMode::Knobless {
                slider.knobless()
            } else {
                slider
            };
            slider.build(k).max_w(520.0)
        }
        RecipeSpec::ListRow {
            size,
            state,
            selected,
        } => ListRow::new("Nium Elements")
            .description("A native, reusable row with real selection semantics.")
            .control_size(*size)
            .state(*state)
            .selected(*selected)
            .trailing_accessory(Badge::new(if *selected { "Selected" } else { "Ready" }).build(k))
            .chevron()
            .on_press(events.press())
            .build(k)
            .max_w(560.0),
        RecipeSpec::Badge {
            variant,
            standard,
            high_contrast,
            icon,
        } => {
            let badge = Badge::new("Ready").variant(*variant);
            let badge = if *standard { badge.standard() } else { badge };
            let badge = if *high_contrast {
                badge.high_contrast()
            } else {
                badge
            };
            let badge = if *icon {
                badge.icon(k.glyph.check)
            } else {
                badge
            };
            badge.build(k)
        }
        RecipeSpec::Callout {
            variant,
            appearance,
            action,
        } => {
            let callout = Callout::new()
                .variant(*variant)
                .appearance(*appearance)
                .title("Workspace status")
                .description("This native callout is composed from semantic feedback tokens.");
            let callout = if *action {
                callout.action(
                    Button::new("Review")
                        .control_size(ControlSize::Small)
                        .on_press(events.press())
                        .build(k),
                )
            } else {
                callout
            };
            callout.build(k).max_w(620.0)
        }
        RecipeSpec::DescriptionList {
            size,
            layout,
            dividers,
        } => DescriptionList::new()
            .label("Element details")
            .control_size(*size)
            .layout(*layout)
            .dividers(*dividers)
            .item("Component", "Desktop composer")
            .item("Renderer", "Native GPU")
            .item_mono("Recipe", "nium-elements")
            .item("State", "Ready")
            .build(k)
            .max_w(560.0),
        _ => return None,
    };
    Some(element)
}
