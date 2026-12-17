#[derive(Debug, PartialEq, Clone)]
pub enum Token {
    Number(i32),
    Identifier(String),
    Keyword(String),
    Equals,
    Plus,
    Minus,
    Asterisk,
    ForwardSlash,
    LeftBracket,
    RightBracket,
    Semicolon,
    EOF,
}
