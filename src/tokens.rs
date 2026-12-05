#[derive(Debug, PartialEq, Clone)]
pub enum Token {
    Number(i32),
    Plus,
    Minus,
    Asterisk,
    ForwardSlash,
    LeftBracket,
    RightBracket,
    Semicolon,
    EOF,
}
