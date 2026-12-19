use std::mem::discriminant;

use crate::{
    Action, Attribute, AttributeValue, Component, Diagnostic, Element, Expr, PrimitiveType,
    StateDecl, Token, TokenKind, TokenSpan, lex,
};

pub fn parse_component(source: &str) -> Result<Component, Vec<Diagnostic>> {
    let tokens = lex(source)?;
    Parser {
        tokens,
        position: 0,
    }
    .component()
    .map_err(|error| vec![error])
}

struct Parser {
    tokens: Vec<Token>,
    position: usize,
}

impl Parser {
    fn component(&mut self) -> Result<Component, Diagnostic> {
        self.keyword("component")?;
        let name = self.identifier()?;
        self.simple(TokenKind::LBrace)?;
        let mut states = Vec::new();
        while self.peek_keyword("state") {
            states.push(self.state()?);
        }
        self.keyword("view")?;
        self.simple(TokenKind::LBrace)?;
        let view = self.element()?;
        self.simple(TokenKind::RBrace)?;
        self.simple(TokenKind::RBrace)?;
        if !self.at(TokenKind::Eof) {
            return Err(self.error("E_TRAILING_TOKENS", "expected exactly one component"));
        }
        Ok(Component { name, states, view })
    }

    fn state(&mut self) -> Result<StateDecl, Diagnostic> {
        self.keyword("state")?;
        let name = self.identifier()?;
        self.simple(TokenKind::Colon)?;
        let ty = self.primitive_type()?;
        self.simple(TokenKind::Assign)?;
        let initial = self.expression()?;
        let span = self.current().span;
        self.eat(TokenKind::Semicolon);
        Ok(StateDecl {
            name,
            ty,
            initial,
            span,
        })
    }

    fn primitive_type(&mut self) -> Result<PrimitiveType, Diagnostic> {
        let span = self.current().span;
        match self.identifier()?.as_str() {
            "Bool" => Ok(PrimitiveType::Bool),
            "Int" => Ok(PrimitiveType::Int),
            "Float" => Ok(PrimitiveType::Float),
            "String" => Ok(PrimitiveType::String),
            other => Err(Diagnostic {
                code: "E_UNKNOWN_TYPE",
                message: format!("unknown primitive type {other}"),
                span,
            }),
        }
    }

    fn element(&mut self) -> Result<Element, Diagnostic> {
        let span = self.current().span;
        let name = self.identifier().map_err(|_| Diagnostic {
            code: "E_EXPECTED_ELEMENT",
            message: "expected an element name".into(),
            span,
        })?;
        let mut positional = Vec::new();
        let mut attributes = Vec::new();
        if self.eat(TokenKind::LParen) {
            while !self.at(TokenKind::RParen) {
                if self.is_attribute() {
                    attributes.push(self.attribute()?);
                } else {
                    positional.push(self.expression()?);
                }
                if !self.eat(TokenKind::Comma) && !self.at(TokenKind::RParen) {
                    return Err(self.expected("expected ',' or ')' after element argument"));
                }
            }
            self.simple(TokenKind::RParen)?;
        }
        let mut children = Vec::new();
        if self.eat(TokenKind::LBrace) {
            while !self.at(TokenKind::RBrace) {
                children.push(self.element()?);
            }
            self.simple(TokenKind::RBrace)?;
        }
        Ok(Element {
            name,
            positional,
            attributes,
            children,
            span,
        })
    }

    fn is_attribute(&self) -> bool {
        matches!(self.current().kind, TokenKind::Ident(_))
            && matches!(
                self.tokens.get(self.position + 1).map(|token| &token.kind),
                Some(TokenKind::Colon)
            )
    }

    fn attribute(&mut self) -> Result<Attribute, Diagnostic> {
        let start = self.position;
        let name = self.identifier()?;
        self.simple(TokenKind::Colon)?;
        let value = if matches!(
            self.tokens.get(self.position + 1).map(|token| &token.kind),
            Some(TokenKind::PlusAssign)
        ) {
            let action_start = self.position;
            let target = self.identifier()?;
            self.simple(TokenKind::PlusAssign)?;
            let increment = self.expression()?;
            AttributeValue::Action(Action {
                target,
                increment,
                span: self.span_from(action_start),
            })
        } else {
            AttributeValue::Expression(self.expression()?)
        };
        Ok(Attribute {
            name,
            value,
            span: self.span_from(start),
        })
    }

    fn expression(&mut self) -> Result<Expr, Diagnostic> {
        let token = self.current().clone();
        self.position += 1;
        match token.kind {
            TokenKind::Int(value) => Ok(Expr::Int(value)),
            TokenKind::Float(value) => Ok(Expr::Float(value)),
            TokenKind::String(value) => Ok(Expr::String(value)),
            TokenKind::Ident(value) if value == "true" => Ok(Expr::Bool(true)),
            TokenKind::Ident(value) if value == "false" => Ok(Expr::Bool(false)),
            TokenKind::Ident(value) => Ok(Expr::Binding(value)),
            _ => Err(Diagnostic {
                code: "E_EXPECTED_EXPRESSION",
                message: "expected a literal or binding".into(),
                span: token.span,
            }),
        }
    }

    fn identifier(&mut self) -> Result<String, Diagnostic> {
        match self.current().kind.clone() {
            TokenKind::Ident(value) => {
                self.position += 1;
                Ok(value)
            }
            _ => Err(self.expected("expected an identifier")),
        }
    }

    fn keyword(&mut self, expected: &str) -> Result<(), Diagnostic> {
        if self.peek_keyword(expected) {
            self.position += 1;
            Ok(())
        } else {
            Err(self.expected(format!("expected {expected}")))
        }
    }

    fn peek_keyword(&self, expected: &str) -> bool {
        matches!(&self.current().kind, TokenKind::Ident(value) if value == expected)
    }

    fn simple(&mut self, expected: TokenKind) -> Result<(), Diagnostic> {
        if self.at(expected.clone()) {
            self.position += 1;
            Ok(())
        } else {
            Err(self.expected(format!("expected {expected:?}")))
        }
    }

    fn eat(&mut self, expected: TokenKind) -> bool {
        if self.at(expected) {
            self.position += 1;
            true
        } else {
            false
        }
    }

    fn at(&self, expected: TokenKind) -> bool {
        discriminant(&self.current().kind) == discriminant(&expected)
    }

    fn current(&self) -> &Token {
        &self.tokens[self.position.min(self.tokens.len().saturating_sub(1))]
    }

    fn span_from(&self, start: usize) -> TokenSpan {
        let first = self.tokens[start].span;
        let end = self.tokens[self.position.saturating_sub(1)].span.end;
        TokenSpan {
            start: first.start,
            end,
            line: first.line,
            column: first.column,
        }
    }

    fn expected(&self, message: impl Into<String>) -> Diagnostic {
        self.error("E_EXPECTED_TOKEN", message)
    }

    fn error(&self, code: &'static str, message: impl Into<String>) -> Diagnostic {
        Diagnostic {
            code,
            message: message.into(),
            span: self.current().span,
        }
    }
}
