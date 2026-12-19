#![forbid(unsafe_code)]

use nium::{Cx, El, Env, Key, KeyEvent, Runtime, col};
use nium_elements::{
    ControlSize, Density, EventAction, Family, FormColumns, PreviewValues, RecipeEvent,
    ShellContent, ShellDensity, ShellNavigation, SliderMode, State as VisualState, catalog,
};
use nium_kit_core::{NiumTheme, kit};

#[derive(Default)]
struct ButtonState {
    events: Vec<RecipeEvent>,
}

fn button_view(_: &ButtonState, _: &mut Cx<ButtonState>) -> El {
    let kit = kit(NiumTheme::dark());
    let recipe = catalog()
        .iter()
        .find(|recipe| {
            recipe.family() == Family::Button
                && matches!(
                    recipe.spec(),
                    nium_elements::RecipeSpec::Button {
                        size: ControlSize::Regular,
                        state: VisualState::Rest,
                        ..
                    }
                )
        })
        .expect("interactive button recipe");
    col().padding(20.0).child(
        recipe
            .preview(&kit, |state: &mut ButtonState, event| {
                state.events.push(event)
            })
            .key("test/button"),
    )
}

#[test]
fn native_button_preview_emits_pointer_and_keyboard_events() {
    let mut runtime = Runtime::new(
        ButtonState::default(),
        button_view,
        (360.0, 100.0),
        Env::new(true, 1.0),
    );
    runtime.frame(0.0);
    runtime.click("test/button");
    assert_eq!(runtime.state.events.len(), 1);
    assert_eq!(runtime.state.events[0].action, EventAction::Press);
    assert!(runtime.state.events[0].recipe_id.starts_with("button-"));

    runtime.focus_by_role("button", "Run native action");
    runtime.key(KeyEvent::from(Key::Enter));
    runtime.frame(1.0 / 60.0);
    assert_eq!(runtime.state.events.len(), 2);
}

struct SliderState {
    value: f32,
    changes: usize,
}

fn slider_view(state: &SliderState, _: &mut Cx<SliderState>) -> El {
    let kit = kit(NiumTheme::dark());
    let recipe = catalog()
        .iter()
        .find(|recipe| {
            recipe.family() == Family::Slider
                && matches!(
                    recipe.spec(),
                    nium_elements::RecipeSpec::Slider {
                        size: ControlSize::Regular,
                        state: VisualState::Rest,
                        mode: SliderMode::Knob,
                        ..
                    }
                )
        })
        .expect("interactive slider recipe");
    col().w_full().padding(20.0).child(
        recipe
            .preview_with_value(&kit, state.value, |state: &mut SliderState, event| {
                if let EventAction::Changed(value) = event.action {
                    state.value = value;
                    state.changes += 1;
                }
            })
            .key("test/slider-preview"),
    )
}

#[test]
fn controlled_slider_preview_preserves_keyboard_value_on_the_next_frame() {
    let mut runtime = Runtime::new(
        SliderState {
            value: 0.64,
            changes: 0,
        },
        slider_view,
        (420.0, 120.0),
        Env::new(true, 1.0),
    );
    runtime.frame(0.0);
    let before = runtime
        .elements()
        .into_iter()
        .find(|element| element.key.as_deref() == Some("knob"))
        .expect("native slider knob")
        .rect;
    runtime.focus_by_role("slider", "Element intensity");
    runtime.key(KeyEvent::from(Key::Right));
    runtime.frame(1.0 / 60.0);
    assert!(
        runtime.state.value > 0.64,
        "value must change: {}",
        runtime.state.value
    );
    assert_eq!(runtime.state.changes, 1);
    let after = runtime
        .elements()
        .into_iter()
        .find(|element| element.key.as_deref() == Some("knob"))
        .expect("native slider knob after input")
        .rect;
    assert!(
        after[0] > before[0],
        "controlled value must remain rendered: {before:?} -> {after:?}"
    );
}

#[derive(Default)]
struct FormState {
    values: PreviewValues,
}

fn form_view(state: &FormState, _: &mut Cx<FormState>) -> El {
    let kit = kit(NiumTheme::dark());
    let recipe = catalog()
        .iter()
        .find(|recipe| {
            matches!(
                recipe.spec(),
                nium_elements::RecipeSpec::FormGrid {
                    density: Density::Regular,
                    columns: FormColumns::Two,
                    inline_labels: false,
                }
            )
        })
        .expect("two-column form recipe");
    col().w_full().padding(20.0).child(
        recipe
            .preview_with_values(&kit, &state.values, |state: &mut FormState, event| {
                if let EventAction::FieldChanged { index, value } = event.action {
                    state.values.fields[index] = value;
                }
            })
            .key("test/form-preview"),
    )
}

fn knob(runtime: &Runtime<FormState>, slider_key: &str) -> [f32; 4] {
    runtime
        .elements()
        .into_iter()
        .find(|element| element.key.as_deref() == Some("knob") && element.path.contains(slider_key))
        .unwrap_or_else(|| panic!("missing knob for {slider_key}"))
        .rect
}

#[test]
fn all_form_grid_fields_keep_independent_values_and_rendered_knobs() {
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
    let mut runtime = Runtime::new(
        FormState::default(),
        form_view,
        (760.0, 640.0),
        Env::new(true, 1.0),
    );
    runtime.frame(0.0);
    for (index, label) in LABELS.iter().enumerate() {
        let before_values = runtime.state.values;
        let before_knob = knob(&runtime, &format!("form-slider-{index}"));
        runtime.focus_by_role("slider", label);
        runtime.key(KeyEvent::from(Key::Right));
        runtime.frame(1.0 / 60.0);
        assert!(
            runtime.state.values.fields[index] > before_values.fields[index],
            "field {label} did not change"
        );
        for other in 0..LABELS.len() {
            if other != index {
                assert_eq!(
                    runtime.state.values.fields[other], before_values.fields[other],
                    "changing {label} also changed field index {other}"
                );
            }
        }
        let after_knob = knob(&runtime, &format!("form-slider-{index}"));
        assert!(
            after_knob[0] > before_knob[0],
            "{label} snapped back after rendering"
        );
    }
}

fn top_tabs_view(_: &(), _: &mut Cx<()>) -> El {
    let kit = kit(NiumTheme::dark());
    let recipe = catalog()
        .iter()
        .find(|recipe| {
            matches!(
                recipe.spec(),
                nium_elements::RecipeSpec::DesktopShell {
                    navigation: ShellNavigation::TopTabs,
                    content: ShellContent::Single,
                    density: ShellDensity::Compact,
                }
            )
        })
        .expect("top-tabs desktop recipe");
    col()
        .w_full()
        .h_full()
        .child(recipe.preview(&kit, |_: &mut (), _| {}))
}

fn navigation_rect(runtime: &Runtime<()>, index: usize) -> [f32; 4] {
    let key = format!("navigation-{index}");
    runtime
        .elements()
        .into_iter()
        .find(|element| element.key.as_deref() == Some(key.as_str()))
        .expect("navigation item")
        .rect
}

#[test]
fn top_tabs_navigation_is_horizontal_not_a_vertical_sidebar() {
    let mut runtime = Runtime::new((), top_tabs_view, (900.0, 600.0), Env::new(true, 1.0));
    runtime.frame(0.0);
    let first = navigation_rect(&runtime, 0);
    let second = navigation_rect(&runtime, 1);
    assert!(
        second[0] > first[0] + 10.0,
        "second top tab must follow horizontally: {first:?} {second:?}"
    );
    assert!(
        (second[1] - first[1]).abs() < 1.0,
        "top tabs must share one row: {first:?} {second:?}"
    );
}
