#![forbid(unsafe_code)]

use nium::{Env, Key, KeyEvent, Runtime};
use nium_kit_gallery::{State, view};

fn runtime() -> Runtime<State> {
    Runtime::new(State::default(), view, (1100.0, 760.0), Env::new(true, 2.0))
}

fn text(runtime: &Runtime<State>, needle: &str) -> bool {
    runtime.elements().into_iter().any(|element| {
        !element.exiting
            && element
                .text
                .as_deref()
                .is_some_and(|text| text.contains(needle))
    })
}

#[test]
fn every_family_renders_with_thai_content_and_native_semantics() {
    let mut runtime = runtime();
    runtime.frame(0.0);
    for expected in [
        "Nium UI Lab",
        "8 families",
        "Native Markdown",
        "component.nium",
        "Native Markdown สำหรับข้อความและรหัส",
    ] {
        assert!(
            text(&runtime, expected),
            "missing rendered content: {expected}"
        );
    }
    assert!(runtime.find_by_role("button", "Run native action").is_ok());
    assert!(runtime.find_by_role("textbox", "Workspace name").is_ok());
    assert!(
        runtime
            .accessibility_json()
            .to_string()
            .contains("Workspace name")
    );
}

#[test]
fn controls_and_switch_mutate_their_owned_state() {
    let mut runtime = runtime();
    runtime.frame(0.0);
    runtime.click("gallery/run");
    assert_eq!(runtime.state.runs, 1);
    runtime.focus_by_role("button", "Run native action");
    runtime.key(KeyEvent::from(Key::Enter));
    runtime.frame(1.0 / 60.0);
    assert_eq!(runtime.state.runs, 2);
    runtime.click("gallery/active");
    assert!(!runtime.state.active);
}

#[test]
fn text_input_accepts_native_keyboard_edits() {
    let mut runtime = runtime();
    runtime.frame(0.0);
    runtime.focus_by_role("textbox", "Workspace name");
    for character in "Nium".chars() {
        runtime.key(KeyEvent::from(Key::Text(character.to_string())));
        runtime.frame(1.0 / 60.0);
    }
    assert_eq!(runtime.state.draft.text, "Nium");
}

#[test]
fn dialog_opens_and_closes_without_being_part_of_inactive_a11y_tree() {
    let mut runtime = runtime();
    runtime.frame(0.0);
    assert!(runtime.find_by_role("dialog", "About Nium").is_err());
    runtime.click("gallery/about");
    assert!(runtime.state.dialog_open);
    assert!(runtime.find_by_role("dialog", "About Nium").is_ok());
    runtime.key(KeyEvent::from(Key::Escape));
    runtime.frame(1.0 / 60.0);
    assert!(!runtime.state.dialog_open);
    assert!(runtime.find_by_role("dialog", "About Nium").is_err());
}
