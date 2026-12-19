#![forbid(unsafe_code)]
//! Nium language source model and parser.

mod ast;
mod lexer;
mod parser;

pub use ast::{
    Action, Attribute, AttributeValue, Component, Element, Expr, PrimitiveType, StateDecl,
};
pub use lexer::lex;
pub use parser::parse_component;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
    pub line: usize,
    pub column: usize,
}

pub type TokenSpan = Span;

#[derive(Debug, Clone, PartialEq)]
pub struct Diagnostic {
    pub code: &'static str,
    pub message: String,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    Ident(String),
    Int(i64),
    Float(f64),
    String(String),
    LBrace,
    RBrace,
    LParen,
    RParen,
    Comma,
    Colon,
    Semicolon,
    Plus,
    PlusAssign,
    Assign,
    Eof,
}
