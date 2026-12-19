use crate::tokens::{Keyword, Token};
use std::fmt;

#[derive(Debug, PartialEq)]
pub enum LexerError {
    UnexpectedCharacter(char),
    InvalidNumber(String),
}

// To avoid warnings saying that char and String are unused in LexerError
impl fmt::Display for LexerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LexerError::UnexpectedCharacter(ch) => {
                write!(f, "Unexpected character: '{ch}'")
            }

            LexerError::InvalidNumber(n) => {
                write!(f, "Invalid number: '{n}'")
            }
        }
    }
}

pub struct Lexer {
    source: Vec<char>,
    position: usize,
}

impl Lexer {
    pub fn new(source: &str) -> Self {
        Self {
            source: source.chars().collect(),
            position: 0,
        }
    }

    pub fn tokenise(&mut self) -> Result<Vec<Token>, LexerError> {
        let mut tokens: Vec<Token> = Vec::new();

        loop {
            let token: Token = self.get_next_token()?;
            if token == Token::EOF {
                tokens.push(token);
                break;
            }
            tokens.push(token);
        }

        Ok(tokens)
    }

    fn peek(&self) -> Option<char> {
        self.source.get(self.position).copied()
    }

    fn advance(&mut self) -> Option<char> {
        let ch = self.peek()?;
        self.position += 1;
        Some(ch)
    }

    fn skip_whitespace(&mut self) {
        while let Some(ch) = self.peek() {
            if !ch.is_whitespace() {
                break;
            }
            self.advance();
        }
    }

    fn get_number(&mut self, ch: char) -> Result<Token, LexerError> {
        let mut token: String = String::new();
        token.push(ch);

        while let Some(ch) = self.peek() {
            if !ch.is_ascii_digit() {
                break;
            }

            token.push(ch);
            self.advance();
        }
        match token.parse::<i32>() {
            Ok(n) => Ok(Token::Number(n)),
            Err(_) => Err(LexerError::InvalidNumber(token)),
        }
    }

    fn get_string(&mut self, ch: char) -> String {
        let mut token: String = String::new();
        token.push(ch);

        while let Some(ch) = self.peek() {
            if !(ch.is_ascii_alphanumeric() || ch == '_') {
                break;
            }

            token.push(ch);
            self.advance();
        }

        token
    }

    fn get_identifier_or_keyword(&mut self, ch: char) -> Token {
        let token: String = self.get_string(ch);
        ///////////////////////////////
        // Must generalise this later//
        ///////////////////////////////
        match token.as_str() {
            "u8" => Token::Keyword(Keyword::U8),
            _ => Token::Identifier(token),
        }
    }

    fn get_next_token(&mut self) -> Result<Token, LexerError> {
        self.skip_whitespace();
        let ch: char = match self.advance() {
            Some(c) => c,
            None => return Ok(Token::EOF),
        };

        match ch {
            '0'..='9' => self.get_number(ch),
            'a'..='z' | 'A'..='Z' => Ok(self.get_identifier_or_keyword(ch)),
            '=' => Ok(Token::Equals),
            '+' => Ok(Token::Plus),
            '-' => Ok(Token::Minus),
            '*' => Ok(Token::Asterisk),
            '/' => Ok(Token::ForwardSlash),
            '(' => Ok(Token::LeftBracket),
            ')' => Ok(Token::RightBracket),
            ';' => Ok(Token::Semicolon),

            _ => Err(LexerError::UnexpectedCharacter(ch)),
        }
    }
}

