#![forbid(unsafe_code)]

use nium::{Cx, El, Env, Runtime, ScrollSpec, col};
use nium_elements::{EventAction, RecipeEvent, catalog};
use nium_kit_core::{NiumTheme, kit};

#[derive(Default)]
struct State {
    index: usize,
    events: usize,
    value: f32,
}

fn view(state: &State, _: &mut Cx<State>) -> El {
    let kit = kit(NiumTheme::dark());
    let recipe = &catalog()[state.index];
    col()
        .w_full()
        .h_full()
        .padding(24.0)
        .fill(kit.c.page)
        .child(
            recipe
                .preview(&kit, move |state: &mut State, event: RecipeEvent| {
                    state.events += 1;
                    if let EventAction::Changed(value) = event.action {
                        state.value = value;
                    }
                })
                .key("test/recipe")
                .max_w_full(),
        )
        .scroll(ScrollSpec::default())
}

#[test]
fn every_catalog_recipe_mounts_a_real_native_element_tree() {
    for index in 0..catalog().len() {
        let id = catalog()[index].id().to_owned();
        let mut runtime = Runtime::new(
            State {
                index,
                ..State::default()
            },
            view,
            (960.0, 640.0),
            Env::new(true, 1.0),
        );
        runtime.frame(0.0);
        assert!(
            runtime.find("test/recipe").is_some(),
            "recipe did not mount: {id}"
        );
        assert!(!runtime.elements().is_empty(), "empty native tree: {id}");
        assert!(
            runtime.duplicate_keys().is_empty(),
            "duplicate keys in {id}: {:?}",
            runtime.duplicate_keys()
        );
        assert!(
            runtime.overflow_warnings().is_empty(),
            "overflow in {id}: {:?}",
            runtime.overflow_warnings()
        );
    }
}
