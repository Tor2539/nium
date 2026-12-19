#![forbid(unsafe_code)]

use nium::{Cx, El, Env, Runtime};
use nium_kit_controls::{Button, ButtonVariant, NiumTheme, Switch, kit};

#[derive(Default)]
struct State {
    runs: i64,
    active: bool,
}

fn view(state: &State, _: &mut Cx<State>) -> El {
    let kit = kit(NiumTheme::dark());
    nium::col()
        .w_full()
        .h_full()
        .center()
        .gap(16.0)
        .fill(kit.c.page)
        .child(
            Button::new("Run")
                .variant(ButtonVariant::Contrast)
                .press_on_return(true)
                .on_press(|state: &mut State| state.runs += 1)
                .build(&kit)
                .key("controls/run"),
        )
        .child(
            Switch::new(state.active)
                .standard()
                .label("Active")
                .on_toggle(|state: &mut State| state.active = !state.active)
                .build(&kit)
                .key("controls/active"),
        )
}

#[test]
fn button_supports_pointer_and_keyboard_activation() {
    let mut runtime = Runtime::new(State::default(), view, (440.0, 240.0), Env::new(true, 2.0));
    runtime.frame(0.0);
    runtime.click("controls/run");
    assert_eq!(runtime.state.runs, 1);
    runtime.focus_by_role("button", "Run");
    runtime.key(nium::KeyEvent::from(nium::Key::Enter));
    runtime.frame(1.0 / 60.0);
    assert_eq!(runtime.state.runs, 2);
}

#[test]
fn switch_changes_owned_state_off_and_on() {
    let mut runtime = Runtime::new(State::default(), view, (440.0, 240.0), Env::new(true, 2.0));
    runtime.frame(0.0);
    runtime.click("controls/active");
    assert!(runtime.state.active);
    runtime.click("controls/active");
    assert!(!runtime.state.active);
}
