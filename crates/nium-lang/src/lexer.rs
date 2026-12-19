use crate::{Diagnostic, Span, Token, TokenKind};

pub fn lex(source: &str) -> Result<Vec<Token>, Vec<Diagnostic>> {
    Lexer::new(source).run()
}

struct Lexer<'a> {
    source: &'a str,
    index: usize,
    line: usize,
    column: usize,
    tokens: Vec<Token>,
    errors: Vec<Diagnostic>,
}

impl<'a> Lexer<'a> {
    fn new(source: &'a str) -> Self {
        Self {
            source,
            index: 0,
            line: 1,
            column: 1,
            tokens: Vec::new(),
            errors: Vec::new(),
        }
    }

    fn run(mut self) -> Result<Vec<Token>, Vec<Diagnostic>> {
        while self.index < self.source.len() {
            self.skip_space_and_comments();
            let Some(ch) = self.peek() else { break };
            let start = self.mark();
            if ch.is_ascii_alphabetic() || ch == '_' {
                self.lex_identifier(start);
            } else if ch.is_ascii_digit() {
                self.lex_number(start);
            } else {
                self.lex_symbol_or_string(start, ch);
            }
        }
        if self.errors.is_empty() {
            let span = self.mark();
            self.tokens.push(Token {
                kind: TokenKind::Eof,
                span,
            });
            Ok(self.tokens)
        } else {
            Err(self.errors)
        }
    }

    fn skip_space_and_comments(&mut self) {
        loop {
            if self.peek().is_some_and(char::is_whitespace) {
                self.bump();
            } else if self.remaining().starts_with("//") {
                while self.peek().is_some_and(|ch| ch != '\n') {
                    self.bump();
                }
            } else {
                break;
            }
        }
    }

    fn lex_identifier(&mut self, start: Span) {
        while self
            .peek()
            .is_some_and(|ch| ch.is_ascii_alphanumeric() || ch == '_')
        {
            self.bump();
        }
        self.push(
            TokenKind::Ident(self.source[start.start..self.index].to_owned()),
            start,
        );
    }

    fn lex_number(&mut self, start: Span) {
        while self.peek().is_some_and(|ch| ch.is_ascii_digit()) {
            self.bump();
        }
        let mut is_float = false;
        if self.peek() == Some('.')
            && self.source[self.index + 1..]
                .chars()
                .next()
                .is_some_and(|ch| ch.is_ascii_digit())
        {
            is_float = true;
            self.bump();
            while self.peek().is_some_and(|ch| ch.is_ascii_digit()) {
                self.bump();
            }
        }
        let text = &self.source[start.start..self.index];
        if is_float {
            match text.parse::<f64>() {
                Ok(value) if value.is_finite() => self.push(TokenKind::Float(value), start),
                _ => self.error("E_INVALID_NUMBER", "invalid finite Float literal", start),
            }
        } else {
            match text.parse::<i64>() {
                Ok(value) => self.push(TokenKind::Int(value), start),
                _ => self.error("E_INVALID_NUMBER", "Integer literal exceeds i64", start),
            }
        }
    }

    fn lex_symbol_or_string(&mut self, start: Span, ch: char) {
        let simple = match ch {
            '{' => Some(TokenKind::LBrace),
            '}' => Some(TokenKind::RBrace),
            '(' => Some(TokenKind::LParen),
            ')' => Some(TokenKind::RParen),
            ',' => Some(TokenKind::Comma),
            ':' => Some(TokenKind::Colon),
            _ => None,
        };
        if let Some(kind) = simple {
            self.bump();
            self.push(kind, start);
            return;
        }
        match ch {
            '"' => self.lex_string(start),
            '+' => {
                self.bump();
                if self.peek() == Some('=') {
                    self.bump();
                    self.push(TokenKind::PlusAssign, start);
                } else {
                    self.push(TokenKind::Plus, start);
                }
            }
            '=' => {
                self.bump();
                self.push(TokenKind::Assign, start);
            }
            _ => {
                self.bump();
                self.error(
                    "E_UNEXPECTED_CHARACTER",
                    format!("unexpected character {ch:?}"),
                    start,
                );
            }
        }
    }

    fn lex_string(&mut self, start: Span) {
        self.bump();
        let mut value = String::new();
        while let Some(ch) = self.peek() {
            match ch {
                '"' => {
                    self.bump();
                    self.push(TokenKind::String(value), start);
                    return;
                }
                '\n' | '\r' => {
                    self.error(
                        "E_UNTERMINATED_STRING",
                        "unterminated string literal",
                        start,
                    );
                    return;
                }
                '\\' => {
                    self.bump();
                    let Some(escape) = self.bump() else {
                        self.error("E_UNTERMINATED_STRING", "unfinished string escape", start);
                        return;
                    };
                    match escape {
                        '"' => value.push('"'),
                        '\\' => value.push('\\'),
                        'n' => value.push('\n'),
                        'r' => value.push('\r'),
                        't' => value.push('\t'),
                        _ => {
                            self.error(
                                "E_INVALID_ESCAPE",
                                format!("unsupported escape \\{escape}"),
                                start,
                            );
                            return;
                        }
                    }
                }
                _ => {
                    value.push(ch);
                    self.bump();
                }
            }
        }
        self.error(
            "E_UNTERMINATED_STRING",
            "unterminated string literal",
            start,
        );
    }

    fn remaining(&self) -> &'a str {
        &self.source[self.index..]
    }

    fn peek(&self) -> Option<char> {
        self.remaining().chars().next()
    }

    fn bump(&mut self) -> Option<char> {
        let ch = self.peek()?;
        self.index += ch.len_utf8();
        if ch == '\n' {
            self.line += 1;
            self.column = 1;
        } else {
            self.column += 1;
        }
        Some(ch)
    }

    fn mark(&self) -> Span {
        Span {
            start: self.index,
            end: self.index,
            line: self.line,
            column: self.column,
        }
    }

    fn span_from(&self, start: Span) -> Span {
        Span {
            start: start.start,
            end: self.index,
            line: start.line,
            column: start.column,
        }
    }

    fn push(&mut self, kind: TokenKind, start: Span) {
        let span = self.span_from(start);
        self.tokens.push(Token { kind, span });
    }

    fn error(&mut self, code: &'static str, message: impl Into<String>, start: Span) {
        self.errors.push(Diagnostic {
            code,
            message: message.into(),
            span: self.span_from(start),
        });
    }
}
