use crate::tokens::Token;
use std::fmt;


#[derive(Debug, PartialEq)]
pub enum LexerError {
    UnexpectedCharacter(char),
    InvalidNumber(String),
}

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

    fn get_next_token(&mut self) -> Result<Token, LexerError> {
        self.skip_whitespace();
        let ch: char = match self.advance() {
            Some(c) => c,
            None => return Ok(Token::EOF),
        };

        match ch {
            '0'..='9' => self.get_number(ch),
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

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_tokens(source: &str, expected: Result<Vec<Token>, LexerError>,) {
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
}
