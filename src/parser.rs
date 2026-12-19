use crate::ast::*;
use crate::tokens::{Keyword, Token};
use std::fmt;

#[derive(Debug, PartialEq)]
pub enum ParserError {
    UnexpectedToken(Token, Token),
    UnexpectedEndOfInput(),
    ExpectedOperator(Token),
    ExpectedExpression(Token),
    UnknownKeyword(Token),
}

impl fmt::Display for ParserError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParserError::UnexpectedToken(expected, found) => {
                write!(
                    f,
                    "Expected: '{:?}', Found '{:?}'",
                    expected.clone(),
                    found.clone()
                )
            }

            ParserError::UnexpectedEndOfInput() => {
                write!(f, "Enexpected end of input")
            }

            ParserError::ExpectedOperator(token) => {
                write!(f, "Expected operator, found: '{:?}'", token.clone())
            }

            ParserError::ExpectedExpression(token) => {
                write!(f, "Expected expression, found: '{:?}'", token.clone())
            }

            ParserError::UnknownKeyword(token) => {
                write!(f, "Unknown keyword: '{:?}'", token.clone())
            }
        }
    }
}

pub struct Parser {
    tokens: Vec<Token>,
    position: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self {
            tokens,
            position: 0,
        }
    }

    pub fn parse(&mut self) -> Result<Program, ParserError> {
        Ok(self.parse_program()?)
    }

    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.position)
    }

    fn advance(&mut self) -> Option<Token> {
        let token: Token = self.peek()?.clone();
        self.position += 1;
        Some(token)
    }

    fn expect(&mut self, expected: Token) -> Result<(), ParserError> {
        match self.peek() {
            Some(token) if *token == expected => {
                self.advance();
                Ok(())
            }

            Some(token) => Err(ParserError::UnexpectedToken(expected, token.clone())),

            None => Err(ParserError::UnexpectedEndOfInput()),
        }
    }

    fn parse_operator(&mut self) -> Result<Operator, ParserError> {
        let token: Token = match self.advance() {
            Some(token) => token,
            None => return Err(ParserError::UnexpectedEndOfInput()),
        };

        match token {
            Token::Plus => Ok(Operator::Add),
            Token::Minus => Ok(Operator::Subtract),
            Token::Asterisk => Ok(Operator::Multiply),
            Token::ForwardSlash => Ok(Operator::Divide),

            _ => Err(ParserError::ExpectedOperator(token)),
        }
    }

    fn parse_expression(&mut self) -> Result<Expression, ParserError> {
        match self.advance() {
            Some(Token::Number(n)) => Ok(Expression::Number(n)),
            Some(Token::Identifier(s)) => Ok(Expression::Identifier(s)),
            Some(Token::LeftBracket) => {
                let left: Expression = self.parse_expression()?;
                let operator: Operator = self.parse_operator()?;
                let right: Expression = self.parse_expression()?;

                self.expect(Token::RightBracket)?;

                Ok(Expression::Calculation {
                    left: Box::new(left),
                    operator,
                    right: Box::new(right),
                })
            }

            Some(token) => Err(ParserError::ExpectedExpression(token)),

            None => Err(ParserError::UnexpectedEndOfInput()),
        }
    }

    fn parse_statement(&mut self) -> Result<Statement, ParserError> {
        let token: Token = match self.peek() {
            Some(token) => token.clone(),
            None => return Err(ParserError::UnexpectedEndOfInput()),
        };
        let data_type: Option<DataType> = match token {
            Token::Keyword(Keyword::U8) => Some(DataType::U8),
            _ => None,
        };
        if data_type.is_some() {
            self.advance();
        }
        let token: Token = match self.advance() {
            Some(token) => token,
            None => return Err(ParserError::UnexpectedEndOfInput()),
        };
        let identifier: String = match token {
            Token::Identifier(s) => s,
            _ => {
                return Err(ParserError::UnexpectedToken(
                    Token::Identifier("Identifier".to_string()),
                    token,
                ));
            }
        };
        self.expect(Token::Equals)?;
        let expression: Expression = self.parse_expression()?;
        self.expect(Token::Semicolon)?;
        if let Some(data) = data_type {
            Ok(Statement::Declaration {
                identifier,
                datatype: data,
                value: expression,
            })
        } else {
            Ok(Statement::Assignment {
                identifier,
                value: expression,
            })
        }
    }

    fn parse_program(&mut self) -> Result<Program, ParserError> {
        let mut statements: Vec<Statement> = Vec::new();

        while match self.peek() {
            Some(token) => token.clone(),
            None => return Err(ParserError::UnexpectedEndOfInput()),
        } != Token::EOF
        {
            statements.push(self.parse_statement()?);
        }

        self.expect(Token::EOF)?;

        Ok(Program { statements })
    }
}

