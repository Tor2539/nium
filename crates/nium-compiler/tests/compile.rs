#![forbid(unsafe_code)]

use nium_compiler::compile_source;

const COUNTER: &str = r#"
component Counter {
    state count: Int = 0

    view {
        Column(gap: 12, padding: 24) {
            Text(count)
            Button(
                key: "counter/increment",
                label: "เพิ่ม",
                on_press: count += 1,
            )
        }
    }
}
"#;

#[test]
fn generates_deterministic_typed_rust_counter() {
    let generated = compile_source(COUNTER).unwrap();
    assert!(generated.starts_with("#[forbid(unsafe_code)]\npub mod counter {"));
    assert!(generated.contains("pub struct CounterState"));
    assert!(generated.contains("pub count: i64"));
    assert!(generated.contains("#[derive(Default)]"));
    assert!(generated.contains("format!(\"{}\", state.count)"));
    assert!(generated.contains("state.count += 1"));
    assert!(generated.contains("nium_kit_controls::Button::new("));
    assert!(generated.contains("nium_kit_core::kit(NiumTheme::dark())"));
    assert!(generated.contains("pub fn app() -> nium::AppSpec<CounterState>"));
    assert_eq!(generated, compile_source(COUNTER).unwrap());
}

#[test]
fn preserves_nonzero_state_initializers_in_manual_default() {
    let generated =
        compile_source("component Score { state count: Int = 7 view { Text(count) } }").unwrap();
    assert!(generated.contains("impl Default for ScoreState"));
    assert!(generated.contains("count: 7"));
    assert!(!generated.contains("#[derive(Default)]"));
}

#[test]
fn rejects_mismatched_state_initializer() {
    let source = "component Bad { state count: Int = \"wrong\" view { Text(count) } }";
    assert_eq!(
        compile_source(source).unwrap_err()[0].code,
        "E_STATE_TYPE_MISMATCH"
    );
}

#[test]
fn rejects_state_initializer_that_depends_on_another_binding() {
    let source =
        "component Bad { state first: Int = 0 state second: Int = first view { Text(second) } }";
    assert_eq!(
        compile_source(source).unwrap_err()[0].code,
        "E_STATE_INITIALIZER_NOT_LITERAL"
    );
}

#[test]
fn rejects_unknown_view_binding() {
    let source = "component Bad { state count: Int = 0 view { Text(missing) } }";
    assert_eq!(
        compile_source(source).unwrap_err()[0].code,
        "E_UNKNOWN_BINDING"
    );
}

#[test]
fn rejects_increment_on_string_state() {
    let source = r#"component Bad {
        state label: String = "wrong"
        view {
            Button(key: "bad", label: "Bad", on_press: label += 1)
        }
    }"#;
    assert_eq!(
        compile_source(source).unwrap_err()[0].code,
        "E_ACTION_TYPE_MISMATCH"
    );
}

#[test]
fn rejects_duplicate_state() {
    let source = "component Bad { state count: Int = 0 state count: Int = 1 view { Text(count) } }";
    assert_eq!(
        compile_source(source).unwrap_err()[0].code,
        "E_DUPLICATE_STATE"
    );
}

#[test]
fn rejects_unknown_element() {
    let source = "component Bad { view { Canvas { } } }";
    assert_eq!(
        compile_source(source).unwrap_err()[0].code,
        "E_UNKNOWN_ELEMENT"
    );
}

#[test]
fn rejects_unknown_attribute() {
    let source = "component Bad { view { Row(width: 10) { } } }";
    assert_eq!(
        compile_source(source).unwrap_err()[0].code,
        "E_UNKNOWN_ATTRIBUTE"
    );
}
