use crate::{Span, TokenSpan};

#[derive(Debug, Clone, PartialEq)]
pub struct Component {
    pub name: String,
    pub states: Vec<StateDecl>,
    pub view: Element,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StateDecl {
    pub name: String,
    pub ty: PrimitiveType,
    pub initial: Expr,
    pub span: Span,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrimitiveType {
    Bool,
    Int,
    Float,
    String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Element {
    pub name: String,
    pub positional: Vec<Expr>,
    pub attributes: Vec<Attribute>,
    pub children: Vec<Element>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Attribute {
    pub name: String,
    pub value: AttributeValue,
    pub span: TokenSpan,
}

#[derive(Debug, Clone, PartialEq)]
pub enum AttributeValue {
    Expression(Expr),
    Action(Action),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Action {
    pub target: String,
    pub increment: Expr,
    pub span: TokenSpan,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Bool(bool),
    Int(i64),
    Float(f64),
    String(String),
    Binding(String),
}
