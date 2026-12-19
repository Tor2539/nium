#![forbid(unsafe_code)]

use nium::{Cx, El, Env, Runtime, col, el, text};

#[derive(Default)]
struct State {
    activated: bool,
}

fn view(_state: &State, _: &mut Cx<State>) -> El {
    let theme = nium::tok::theme(true);
    col()
        .w_full()
        .h_full()
        .center()
        .gap(12.0)
        .fill(theme.bg)
        .child(text("Nium — เรนเดอร์ภาษาไทย").color(theme.text))
        .child(
            el().key("nium/activate")
                .role("button")
                .label("Activate Nium")
                .focusable(true)
                .size(156.0, 36.0)
                .fill(nium::tok::accent(0, true))
                .on_press(|state: &mut State| state.activated = true),
        )
}

#[test]
fn public_facade_preserves_text_and_retained_input_behavior() {
    let env = Env {
        system_dark: true,
        scale: 2.0,
    };
    let mut runtime = Runtime::new(State::default(), view, (420.0, 180.0), env);
    runtime.frame(0.0);

    assert!(runtime.find_by_role("button", "Activate Nium").is_ok());
    assert!(
        runtime
            .elements()
            .into_iter()
            .filter_map(|element| element.text)
            .any(|label| label == "Nium — เรนเดอร์ภาษาไทย")
    );

    runtime.click("nium/activate");

    assert!(runtime.state.activated);
}
