use compiler::lexer::{Lexer, LexerError};
use compiler::tokens::Token;

fn assert_tokens(source: &str, expected: Result<Vec<Token>, LexerError>) {
    let mut lexer = Lexer::new(source);

    assert_eq!(lexer.tokenise(), expected);
}

#[test]
fn test_number() {
    assert_tokens(
        "123",
        Ok(vec![Token::Number(123), Token::EOF])
    );
}

#[test]
fn test_operators() {
    assert_tokens(
        "+-*/",
        Ok(vec![
            Token::Plus,
            Token::Minus,
            Token::Asterisk,
            Token::ForwardSlash,
            Token::EOF,
        ])
    );
}

#[test]
fn test_expression() {
    assert_tokens(
        "12 + (34 * 5);",
        Ok(vec![
            Token::Number(12),
            Token::Plus,
            Token::LeftBracket,
            Token::Number(34),
            Token::Asterisk,
            Token::Number(5),
            Token::RightBracket,
            Token::Semicolon,
            Token::EOF,
        ])
    );
}

#[test]
fn test_empty_source() {
    assert_tokens(
        "",
        Ok(vec![Token::EOF])
    )
}

#[test]
fn test_unexpected_character() {
    assert_tokens(
        "12 ! 34",
        Err(LexerError::UnexpectedCharacter('!')),
    );
}

#[test]
fn test_integer_overflow() {
    assert_tokens(
        "2147483648",
        Err(LexerError::InvalidNumber("2147483648".to_string())),
    );
}