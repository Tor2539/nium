#![forbid(unsafe_code)]

use nium::{Env, Key, KeyEvent, Runtime};
use nium_counter::{CounterState, counter_view};

fn runtime() -> Runtime<CounterState> {
    Runtime::new(
        CounterState::default(),
        counter_view,
        (480.0, 280.0),
        Env {
            system_dark: true,
            scale: 2.0,
        },
    )
}

fn texts(runtime: &Runtime<CounterState>) -> Vec<String> {
    runtime
        .elements()
        .into_iter()
        .filter_map(|element| element.text)
        .collect()
}

#[test]
fn source_generates_native_text_and_button() {
    let mut runtime = runtime();
    runtime.frame(0.0);
    let texts = texts(&runtime);
    assert!(texts.iter().any(|text| text == "Nium Counter — ตัวนับ"));
    assert!(texts.iter().any(|text| text == "0"));
    assert!(runtime.find_by_role("button", "เพิ่ม").is_ok());
}

#[test]
fn clicking_changes_state_and_visible_text() {
    let mut runtime = runtime();
    runtime.frame(0.0);
    runtime.click("counter/increment");
    runtime.frame(1.0 / 60.0);
    assert_eq!(runtime.state.count, 1);
    assert!(texts(&runtime).iter().any(|text| text == "1"));
}

#[test]
fn enter_activates_button_from_keyboard() {
    let mut runtime = runtime();
    runtime.frame(0.0);
    runtime.focus_by_role("button", "เพิ่ม");
    runtime.key(KeyEvent::from(Key::Enter));
    runtime.frame(1.0 / 60.0);
    assert_eq!(runtime.state.count, 1);
}
