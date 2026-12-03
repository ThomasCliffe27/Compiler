#[derive(Debug, PartialEq)]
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
