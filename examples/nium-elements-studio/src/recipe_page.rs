use nium::{El, col};
use nium_elements::{
    ButtonVariant, ControlSize, Density, EventAction, HeaderLeading, PageHeader, Panel,
    PanelSurface,
};
use nium_kit_controls::Button;
use nium_kit_core::NiumKit;
use nium_kit_data::DescriptionList;
use nium_kit_feedback::{Badge, Callout};

use crate::{Page, State};

pub fn view(state: &State, kit: &NiumKit, index: usize) -> El {
    let recipe = &nium_elements::catalog()[index];
    let preview =
        recipe.preview_with_values(kit, &state.preview_values, |state: &mut State, event| {
            state.runs += 1;
            match &event.action {
                EventAction::Changed(value) => {
                    state.intensity = *value;
                    state.preview_values.primary = *value;
                }
                EventAction::FieldChanged { index, value } => {
                    state.preview_values.fields[*index] = *value;
                }
                _ => {}
            }
            state.record(format!("{} · {:?}", recipe.id(), event.action));
        });
    let details = DescriptionList::new()
        .label("Recipe metadata")
        .dividers(true)
        .item("Stable ID", recipe.id())
        .item("Family", recipe.family().as_str())
        .item("Category", recipe.category().as_str())
        .item("Number", format!("{} of 1,000", recipe.number()))
        .item("Tags", recipe.tags().join(", "))
        .build(kit);
    col()
        .key("recipe-page")
        .w_full()
        .max_w_full()
        .min_w(0.0)
        .padding(20.0)
        .gap(14.0)
        .child(
            PageHeader::new(recipe.name())
                .description(recipe.summary())
                .leading(HeaderLeading::BackButton)
                .leading_action(
                    Button::new("‹ Catalog")
                        .variant(ButtonVariant::GhostMuted)
                        .control_size(ControlSize::Small)
                        .on_press(|state: &mut State| state.page = Page::Catalog)
                        .build(kit)
                        .key("studio/back-to-catalog"),
                )
                .density(Density::Compact)
                .build(kit),
        )
        .child(
            col()
                .key("recipe/layout")
                .w_full()
                .min_w(0.0)
                .auto_fit_columns(340.0)
                .gap(14.0)
                .child(
                    Panel::new()
                        .surface(PanelSurface::Raised)
                        .density(Density::Comfortable)
                        .child(
                            col()
                                .gap(8.0)
                                .child(
                                    nium::row()
                                        .gap(8.0)
                                        .child(Badge::new("LIVE NATIVE PREVIEW").build(kit))
                                        .child(Badge::new(recipe.family().as_str()).build(kit)),
                                )
                                .child(preview.key("studio/recipe-preview").padding(12.0).w_full()),
                        )
                        .build(kit),
                )
                .child(
                    Panel::new()
                        .surface(PanelSurface::Base)
                        .child(
                            Callout::info()
                                .title("Use the same configuration in your app")
                                .description("Preview events return to studio state. Composition builders also accept caller-owned content directly.")
                                .build(kit),
                        )
                        .child(details)
                        .build(kit),
                ),
        )
}
