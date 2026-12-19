use nium::{El, col, row, text};
use nium_elements::{
    ButtonVariant, ControlSize, Density, FormColumns, FormGrid, PageHeader, Panel, PanelSurface,
};
use nium_kit_controls::Button;
use nium_kit_core::NiumKit;
use nium_kit_data::ListRow;
use nium_kit_feedback::{Badge, Callout};
use nium_kit_forms::TextInput;

use crate::{Page, State};

const PAGE_SIZE: usize = 12;

pub fn view(state: &State, kit: &NiumKit) -> El {
    let recipes = state.visible_recipes();
    let total = recipes.len();
    let last_offset = total.saturating_sub(1) / PAGE_SIZE * PAGE_SIZE;
    let start = state.offset.min(last_offset);
    let end = (start + PAGE_SIZE).min(total);
    let title = state
        .family
        .map_or("All native elements".to_owned(), |family| {
            format!("{} recipes", family.as_str())
        });
    let mut page = col()
        .key("catalog")
        .w_full()
        .max_w_full()
        .min_w(0.0)
        .padding(20.0)
        .gap(14.0)
        .child(
            PageHeader::new(title)
                .description(format!(
                    "Showing {}–{} of {total} matching recipes",
                    if total == 0 { 0 } else { start + 1 },
                    end
                ))
                .density(Density::Compact)
                .action(
                    Button::new("Showcase")
                        .variant(ButtonVariant::GhostMuted)
                        .control_size(ControlSize::Small)
                        .on_press(|state: &mut State| state.page = Page::Showcase)
                        .build(kit),
                )
                .build(kit),
        );
    let search = TextInput::new(&state.query)
        .label("Search 1,000 recipes")
        .placeholder("Search 1,000 recipes")
        .leading_icon(kit.glyph.search)
        .width(None)
        .on_edit(|state: &mut State| &mut state.query)
        .on_change(|state: &mut State, _| state.offset = 0)
        .build(kit)
        .key("studio/search");
    let search_form = FormGrid::new()
        .columns(FormColumns::One)
        .inline_labels(false)
        .field("Find by family, style, size, state or layout", search)
        .build(kit);
    page = page.child(
        Panel::new()
            .surface(PanelSurface::Base)
            .density(Density::Compact)
            .child(search_form)
            .child(
                row()
                    .gap(8.0)
                    .child(Badge::new(format!("{total} matches")).build(kit))
                    .children(state.family.map(|family| {
                        Button::new(format!("{} ×", family.as_str()))
                            .variant(ButtonVariant::GhostMuted)
                            .control_size(ControlSize::Small)
                            .on_press(|state: &mut State| {
                                state.family = None;
                                state.offset = 0;
                            })
                            .build(kit)
                            .key("studio/clear-family")
                    })),
            )
            .build(kit),
    );
    if total == 0 {
        page = page.child(
            Callout::neutral()
                .title("No matching recipes")
                .description("Try a broader family, tone, size, state or layout query.")
                .build(kit),
        );
    }
    let mut results = col().key("studio/results").w_full().min_w(0.0).gap(6.0);
    for (visible_index, recipe) in recipes[start..end].iter().enumerate() {
        let recipe_index = recipe.number() - 1;
        results = results.child(
            ListRow::new(recipe.name())
                .description(format!("{} · {}", recipe.id(), recipe.category().as_str()))
                .control_size(ControlSize::Small)
                .trailing_accessory(Badge::new(recipe.family().as_str()).build(kit))
                .chevron()
                .on_press(move |state: &mut State| {
                    state.page = Page::Recipe {
                        index: recipe_index,
                    }
                })
                .build(kit)
                .key(format!("studio/result-{visible_index}")),
        );
    }
    if total > PAGE_SIZE {
        page = page.child(
            row()
                .key("studio/pagination")
                .w_full()
                .center_y()
                .gap(8.0)
                .child(
                    Button::new("‹ Previous")
                        .disabled(start == 0)
                        .control_size(ControlSize::Small)
                        .on_press(|state: &mut State| {
                            state.offset = state.offset.saturating_sub(PAGE_SIZE)
                        })
                        .build(kit)
                        .key("studio/previous-page"),
                )
                .child(
                    text(format!(
                        "Page {} of {}",
                        start / PAGE_SIZE + 1,
                        total.div_ceil(PAGE_SIZE)
                    ))
                    .font(kit.caption())
                    .color(kit.c.text_muted)
                    .grow(1.0)
                    .center(),
                )
                .child(
                    Button::new("Next ›")
                        .disabled(start == last_offset)
                        .control_size(ControlSize::Small)
                        .on_press(move |state: &mut State| {
                            state.offset = (state.offset + PAGE_SIZE).min(last_offset);
                        })
                        .build(kit)
                        .key("studio/next-page"),
                ),
        );
    }
    page.child(results)
}
