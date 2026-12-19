use std::collections::BTreeMap;

use nium_lang::{
    Action, AttributeValue, Component, Diagnostic, Element, Expr, PrimitiveType, Span,
};

pub(crate) struct TypedComponent<'a> {
    pub source: &'a Component,
    pub state_types: BTreeMap<&'a str, PrimitiveType>,
}

pub(crate) fn validate(component: &Component) -> Result<TypedComponent<'_>, Diagnostic> {
    let mut state_types = BTreeMap::new();
    for state in &component.states {
        if state_types.contains_key(state.name.as_str()) {
            return Err(error(
                "E_DUPLICATE_STATE",
                format!("state {} is declared twice", state.name),
                state.span,
            ));
        }
        if let Expr::Binding(binding) = &state.initial {
            return Err(error(
                "E_STATE_INITIALIZER_NOT_LITERAL",
                format!("state initializers must be literals, got binding {binding}"),
                state.span,
            ));
        }
        let initializer_type = expression_type(&state.initial, &state_types, state.span)?;
        if state.ty != initializer_type {
            return Err(error(
                "E_STATE_TYPE_MISMATCH",
                format!(
                    "state {} expects {:?}, got {:?}",
                    state.name, state.ty, initializer_type
                ),
                state.span,
            ));
        }
        state_types.insert(state.name.as_str(), state.ty);
    }
    validate_element(&component.view, &state_types)?;
    Ok(TypedComponent {
        source: component,
        state_types,
    })
}

fn validate_element(
    element: &Element,
    types: &BTreeMap<&str, PrimitiveType>,
) -> Result<(), Diagnostic> {
    match element.name.as_str() {
        "Column" | "Row" => {
            if !element.positional.is_empty() {
                return Err(error(
                    "E_INVALID_ARGUMENT",
                    "containers accept named attributes, not positional values",
                    element.span,
                ));
            }
        }
        "Text" => {
            if element.positional.len() != 1 {
                return Err(error(
                    "E_INVALID_ARGUMENT",
                    "Text requires exactly one content expression",
                    element.span,
                ));
            }
            if !element.attributes.is_empty() {
                return Err(error(
                    "E_UNKNOWN_ATTRIBUTE",
                    "Text styling attributes are not in language 0.1",
                    element.span,
                ));
            }
        }
        "Button" => {
            if !element.positional.is_empty() {
                return Err(error(
                    "E_INVALID_ARGUMENT",
                    "Button accepts named attributes only",
                    element.span,
                ));
            }
        }
        _ => {
            return Err(error(
                "E_UNKNOWN_ELEMENT",
                format!("unknown element {}", element.name),
                element.span,
            ));
        }
    }
    if element.name == "Text" || element.name == "Button" {
        if !element.children.is_empty() {
            return Err(error(
                "E_INVALID_CHILDREN",
                format!("{} must be a leaf element", element.name),
                element.span,
            ));
        }
    }

    let mut seen = BTreeMap::new();
    for attribute in &element.attributes {
        if seen.insert(attribute.name.as_str(), true).is_some() {
            return Err(error(
                "E_DUPLICATE_ATTRIBUTE",
                format!("attribute {} is repeated", attribute.name),
                attribute.span,
            ));
        }
        let container = element.name == "Column" || element.name == "Row";
        let button = element.name == "Button";
        if !(container && matches!(attribute.name.as_str(), "gap" | "padding"))
            && !(button && matches!(attribute.name.as_str(), "key" | "label" | "on_press"))
        {
            return Err(error(
                "E_UNKNOWN_ATTRIBUTE",
                format!(
                    "attribute {} is not valid on {}",
                    attribute.name, element.name
                ),
                attribute.span,
            ));
        }
        if container {
            let AttributeValue::Expression(expression) = &attribute.value else {
                return Err(error(
                    "E_ATTRIBUTE_TYPE_MISMATCH",
                    "style attributes require numeric expressions",
                    attribute.span,
                ));
            };
            let ty = expression_type(expression, types, attribute.span)?;
            if !matches!(ty, PrimitiveType::Int | PrimitiveType::Float) {
                return Err(error(
                    "E_ATTRIBUTE_TYPE_MISMATCH",
                    format!("{} requires Int or Float", attribute.name),
                    attribute.span,
                ));
            }
        } else {
            match (&*attribute.name, &attribute.value) {
                ("key", AttributeValue::Expression(Expr::String(value))) if !value.is_empty() => {}
                ("key", _) => {
                    return Err(error(
                        "E_INVALID_KEY",
                        "Button key must be a non-empty string literal",
                        attribute.span,
                    ));
                }
                ("label", AttributeValue::Expression(expression)) => {
                    if expression_type(expression, types, attribute.span)? != PrimitiveType::String
                    {
                        return Err(error(
                            "E_ATTRIBUTE_TYPE_MISMATCH",
                            "Button label must be String",
                            attribute.span,
                        ));
                    }
                }
                ("label", _) => {
                    return Err(error(
                        "E_ATTRIBUTE_TYPE_MISMATCH",
                        "Button label must be String",
                        attribute.span,
                    ));
                }
                ("on_press", AttributeValue::Action(action)) => validate_action(action, types)?,
                ("on_press", _) => {
                    return Err(error(
                        "E_ACTION_REQUIRED",
                        "on_press requires a += action",
                        attribute.span,
                    ));
                }
                _ => {
                    return Err(error(
                        "E_UNKNOWN_ATTRIBUTE",
                        "invalid Button attribute",
                        attribute.span,
                    ));
                }
            }
        }
    }
    if element.name == "Button" {
        for required in ["key", "label", "on_press"] {
            if !seen.contains_key(required) {
                return Err(error(
                    "E_REQUIRED_ATTRIBUTE",
                    format!("Button requires {required}"),
                    element.span,
                ));
            }
        }
    }
    for positional in &element.positional {
        expression_type(positional, types, element.span)?;
    }
    for child in &element.children {
        validate_element(child, types)?;
    }
    Ok(())
}

fn validate_action(
    action: &Action,
    types: &BTreeMap<&str, PrimitiveType>,
) -> Result<(), Diagnostic> {
    let target_type = types.get(action.target.as_str()).copied().ok_or_else(|| {
        error(
            "E_UNKNOWN_BINDING",
            format!("unknown action target {}", action.target),
            action.span,
        )
    })?;
    let value_type = expression_type(&action.increment, types, action.span)?;
    if target_type != value_type
        || !matches!(target_type, PrimitiveType::Int | PrimitiveType::Float)
    {
        return Err(error(
            "E_ACTION_TYPE_MISMATCH",
            format!(
                "action requires matching numeric {:?} operands",
                target_type
            ),
            action.span,
        ));
    }
    Ok(())
}

pub(crate) fn expression_type(
    expression: &Expr,
    types: &BTreeMap<&str, PrimitiveType>,
    span: Span,
) -> Result<PrimitiveType, Diagnostic> {
    match expression {
        Expr::Bool(_) => Ok(PrimitiveType::Bool),
        Expr::Int(_) => Ok(PrimitiveType::Int),
        Expr::Float(_) => Ok(PrimitiveType::Float),
        Expr::String(_) => Ok(PrimitiveType::String),
        Expr::Binding(name) => types
            .get(name.as_str())
            .copied()
            .ok_or_else(|| error("E_UNKNOWN_BINDING", format!("unknown binding {name}"), span)),
    }
}

fn error(code: &'static str, message: impl Into<String>, span: Span) -> Diagnostic {
    Diagnostic {
        code,
        message: message.into(),
        span,
    }
}
