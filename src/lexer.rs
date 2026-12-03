use crate::tokens::Token;

pub struct Lexer {
    source: Vec<char>,
    position: usize,
}

impl Lexer {
    pub fn new(source: &String) -> Self {
        Self {
            source: source.chars().collect(),
            position: 0,
        }
    }

    pub fn tokenise(&mut self) -> Vec<Token> {
        let mut tokens: Vec<Token> = Vec::new();

        loop {
            let token: Token = self.get_next_token();
            if token == Token::EOF {
                tokens.push(token);
                break;
            }
            tokens.push(token);
        }

        tokens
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

    fn get_number(&mut self, ch: char) -> Token {
        let mut token: String = String::new();
        token.push(ch);

        while let Some(ch) = self.peek() {
            if !ch.is_ascii_digit() {
                break;
            }

            token.push(ch);
            self.advance();
        }

        Token::Number(token.parse::<i32>().unwrap())
    }

    fn get_next_token(&mut self) -> Token {
        self.skip_whitespace();
        let ch: char = match self.advance() {
            Some(c) => c,
            None => return Token::EOF,
        };

        match ch {
            '0'..='9' => self.get_number(ch),
            '+' => Token::Plus,
            '-' => Token::Minus,
            '*' => Token::Asterisk,
            '/' => Token::ForwardSlash,
            '(' => Token::LeftBracket,
            ')' => Token::RightBracket,
            ';' => Token::Semicolon,

            _ => panic!("Unexpected character: {}", ch),
        }
    }
}
