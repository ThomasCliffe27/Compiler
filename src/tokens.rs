#[derive(Debug, PartialEq, Clone)]
pub enum Token {
    Number(i32),
    Identifier(String),
    Keyword(Keyword),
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

#[derive(Debug, PartialEq, Clone)]
pub enum Keyword {
    U8,
}
