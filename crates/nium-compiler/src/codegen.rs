use std::collections::BTreeMap;
use std::fmt::Write as _;

use nium_lang::{Action, AttributeValue, Element, Expr, PrimitiveType};

use crate::hir::TypedComponent;

pub(crate) fn generate(component: &TypedComponent<'_>) -> String {
    let module_name = snake_case(&component.source.name);
    let mut output =
        format!("#[forbid(unsafe_code)]\npub mod {module_name} {{\nuse nium::{{Cx, El}};\n\n");
    state_declaration(&mut output, component);
    view_function(&mut output, component);
    output.push_str("}\n");
    output
}

fn state_declaration(output: &mut String, component: &TypedComponent<'_>) {
    let source = component.source;
    let derive_default = source
        .states
        .iter()
        .all(|state| is_default_literal(&state.initial));
    if derive_default {
        output.push_str("#[derive(Default)]\n");
    }
    writeln!(output, "pub struct {}State {{", source.name).unwrap();
    for state in &source.states {
        writeln!(output, "    pub {}: {},", state.name, rust_type(state.ty)).unwrap();
    }
    output.push_str("}\n\n");
    if derive_default {
        return;
    }
    writeln!(output, "impl Default for {}State {{", source.name).unwrap();
    writeln!(output, "    fn default() -> Self {{\n        Self {{").unwrap();
    for state in &source.states {
        writeln!(
            output,
            "            {}: {},",
            state.name,
            state_value(&state.initial)
        )
        .unwrap();
    }
    output.push_str("        }\n    }\n}\n\n");
}

fn view_function(output: &mut String, component: &TypedComponent<'_>) {
    let source = component.source;
    let function_name = snake_case(&source.name);
    writeln!(
        output,
        "pub fn {function_name}_view(state: &{}State, _: &mut Cx<{}State>) -> El {{",
        source.name, source.name
    )
    .unwrap();
    output.push_str("    let theme = nium::tok::theme(true);\n    ");
    output.push_str(&element_value(
        &source.view,
        &source.name,
        &component.state_types,
    ));
    output.push_str("\n}\n\n");
    writeln!(
        output,
        "pub fn app() -> nium::AppSpec<{}State> {{",
        source.name
    )
    .unwrap();
    writeln!(output, "    nium::AppSpec::new(\"{}\", (480.0, 280.0), {}State::default, {function_name}_view)\n}}", source.name, source.name).unwrap();
}

fn element_value(
    element: &Element,
    component: &str,
    types: &BTreeMap<&str, PrimitiveType>,
) -> String {
    match element.name.as_str() {
        "Column" | "Row" => {
            let mut output = if element.name == "Column" {
                "nium::col().w_full().h_full().center()".to_owned()
            } else {
                "nium::row()".to_owned()
            };
            for attribute in &element.attributes {
                let AttributeValue::Expression(expression) = &attribute.value else {
                    unreachable!("validated style")
                };
                write!(
                    output,
                    ".{}({})",
                    attribute.name,
                    numeric_value(expression, types)
                )
                .unwrap();
            }
            for child in &element.children {
                write!(output, ".child({})", element_value(child, component, types)).unwrap();
            }
            output
        }
        "Text" => text_expression(&element.positional[0], types),
        "Button" => button_expression(element, component),
        _ => unreachable!("validated element"),
    }
}

fn button_expression(element: &Element, component: &str) -> String {
    let mut output = "nium::el()".to_owned();
    for attribute in &element.attributes {
        match (attribute.name.as_str(), &attribute.value) {
            ("key", AttributeValue::Expression(Expr::String(key))) => {
                write!(output, ".key({key:?})").unwrap();
            }
            ("label", AttributeValue::Expression(label)) => {
                write!(
                    output,
                    ".label({}).focusable(true).press_on_return().min_h(44.0).center().padding(8.0f32)",
                    string_reference(label)
                )
                .unwrap();
            }
            ("on_press", AttributeValue::Action(action)) => {
                write!(
                    output,
                    ".on_press(|state: &mut {component}State| {{ {} }})",
                    action_value(action)
                )
                .unwrap();
            }
            _ => unreachable!("validated Button"),
        }
    }
    output.push_str(".fill(nium::tok::accent(0, true))");
    let label = element
        .attributes
        .iter()
        .find(|attribute| attribute.name == "label")
        .expect("validated label");
    let AttributeValue::Expression(expression) = &label.value else {
        unreachable!("validated label")
    };
    write!(
        output,
        ".child(nium::text({}).color(theme.text))",
        string_reference(expression)
    )
    .unwrap();
    output
}

fn text_expression(expression: &Expr, types: &BTreeMap<&str, PrimitiveType>) -> String {
    match expression {
        Expr::String(value) => format!("nium::text({value:?})"),
        Expr::Binding(name) if types.get(name.as_str()) == Some(&PrimitiveType::String) => {
            format!("nium::text(state.{name}.as_str())")
        }
        _ => format!(
            "nium::text(format!(\"{{}}\", {}))",
            value_reference(expression)
        ),
    }
}

fn string_reference(expression: &Expr) -> String {
    match expression {
        Expr::String(value) => format!("{value:?}"),
        Expr::Binding(name) => format!("state.{name}.as_str()"),
        _ => unreachable!("validated String expression"),
    }
}

fn numeric_value(expression: &Expr, types: &BTreeMap<&str, PrimitiveType>) -> String {
    match expression {
        Expr::Int(value) => format!("{value}.0f32"),
        Expr::Float(value) => format!("{value:?}f32"),
        Expr::Binding(name)
            if matches!(
                types.get(name.as_str()),
                Some(PrimitiveType::Int | PrimitiveType::Float)
            ) =>
        {
            format!("state.{name} as f32")
        }
        _ => unreachable!("validated numeric expression"),
    }
}

fn action_value(action: &Action) -> String {
    format!(
        "state.{} += {};",
        action.target,
        value_reference(&action.increment)
    )
}

fn value_reference(expression: &Expr) -> String {
    match expression {
        Expr::Bool(value) => value.to_string(),
        Expr::Int(value) => value.to_string(),
        Expr::Float(value) => format!("{value:?}"),
        Expr::String(value) => format!("{value:?}"),
        Expr::Binding(name) => format!("state.{name}"),
    }
}

fn state_value(expression: &Expr) -> String {
    match expression {
        Expr::String(value) => format!("{value:?}.to_owned()"),
        _ => value_reference(expression),
    }
}

fn is_default_literal(expression: &Expr) -> bool {
    match expression {
        Expr::Bool(value) => !value,
        Expr::Int(value) => *value == 0,
        Expr::Float(value) => value.to_bits() == 0,
        Expr::String(value) => value.is_empty(),
        Expr::Binding(_) => false,
    }
}

fn rust_type(ty: PrimitiveType) -> &'static str {
    match ty {
        PrimitiveType::Bool => "bool",
        PrimitiveType::Int => "i64",
        PrimitiveType::Float => "f64",
        PrimitiveType::String => "String",
    }
}

fn snake_case(name: &str) -> String {
    let mut output = String::new();
    for (index, character) in name.chars().enumerate() {
        if character.is_ascii_uppercase() {
            if index > 0 {
                output.push('_');
            }
            output.push(character.to_ascii_lowercase());
        } else {
            output.push(character);
        }
    }
    output
}
