#![forbid(unsafe_code)]

use nium_lang::{TokenKind, lex};

#[test]
fn lexes_component_tokens_and_unicode_strings() {
    let tokens = lex("component Counter { state count: Int = 0 Text(\"เพิ่ม 1\") }").unwrap();
    assert!(matches!(&tokens[0].kind, TokenKind::Ident(value) if value == "component"));
    assert!(matches!(&tokens[1].kind, TokenKind::Ident(value) if value == "Counter"));
    assert!(
        tokens
            .iter()
            .any(|token| matches!(token.kind, TokenKind::Colon))
    );
    assert!(
        tokens
            .iter()
            .any(|token| matches!(&token.kind, TokenKind::String(value) if value == "เพิ่ม 1"))
    );
}

#[test]
fn lexes_add_assignment_and_float_literals() {
    let tokens = lex("gap: 12.5 on_press: count += 1").unwrap();
    assert!(
        tokens
            .iter()
            .any(|token| matches!(token.kind, TokenKind::Float(value) if value == 12.5))
    );
    assert!(
        tokens
            .iter()
            .any(|token| matches!(token.kind, TokenKind::PlusAssign))
    );
}

#[test]
fn reports_line_and_column_for_unterminated_string() {
    let errors = lex("component X {\n Text(\"ไทย)\n}").unwrap_err();
    let error = errors.first().unwrap();
    assert_eq!(error.code, "E_UNTERMINATED_STRING");
    assert_eq!(error.span.line, 2);
    assert_eq!(error.span.column, 7);
}

#[test]
fn rejects_non_ascii_identifiers_instead_of_misreading_them() {
    let errors = lex("component นิอุม {}").unwrap_err();
    assert_eq!(errors.first().unwrap().code, "E_UNEXPECTED_CHARACTER");
}
