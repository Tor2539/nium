#![forbid(unsafe_code)]

use nium_lang::{AttributeValue, Expr, PrimitiveType, parse_component};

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
fn parses_typed_state_nested_elements_and_button_action() {
    let component = parse_component(COUNTER).unwrap();
    assert_eq!(component.name, "Counter");
    assert_eq!(component.states.len(), 1);
    assert_eq!(component.states[0].name, "count");
    assert_eq!(component.states[0].ty, PrimitiveType::Int);
    assert_eq!(component.view.name, "Column");
    assert_eq!(component.view.children.len(), 2);

    let button = &component.view.children[1];
    assert_eq!(button.name, "Button");
    assert!(matches!(
        &button.attributes[2].value,
        AttributeValue::Action(action) if action.target == "count" && action.increment == Expr::Int(1)
    ));
    assert!(
        matches!(component.view.children[0].positional[0], Expr::Binding(ref name) if name == "count")
    );
}

#[test]
fn rejects_more_than_one_component() {
    let error = parse_component("component A { view { Text(\"A\") } } component B {}").unwrap_err();
    assert_eq!(error.first().unwrap().code, "E_TRAILING_TOKENS");
}
