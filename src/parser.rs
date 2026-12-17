use crate::tokens::Token;
use crate::ast::*;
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
                write!(f, "Expected: '{:?}', Found '{:?}'", expected.clone(), found.clone())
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

            ParserError::ExpectedKeyword(token) => {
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
            tokens: tokens,
            position: 0,
        }
    }

    pub fn parse(&mut self) -> Result<Program, ParserError> {
        match self.parse_program() {
            Ok(program) => return Ok(program),
            Err(e) => return Err(e),
        };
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

            Some(token) => Err(ParserError::UnexpectedToken(
                expected,
                token.clone(),
            )),

            None => Err(ParserError::UnexpectedEndOfInput())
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
                    right: Box::new(right) 
                })
            },

            Some(token) => Err(ParserError::ExpectedExpression(token)),

            None => Err(ParserError::UnexpectedEndOfInput()),
        }
    }

    fn parse_statement(&mut self) -> Result<Statement, ParserError> {
        // if matches!(self.peek(), Some(Token::Keyword(_))) {
        //     let dataType: DataType = match self.advance() {
        //         Ok(Token::Keyword("u8")) => DataType::U8,
        //         _ => return Err(ParserError::UnknownKeyword())
        //     }
        // }
        let expression: Expression = self.parse_expression()?;
        self.expect(Token::Semicolon)?;
        Ok(Statement::Expression(expression))
    }

    fn parse_program(&mut self) -> Result<Program, ParserError> {
        let mut statements: Vec<Statement> = Vec::new();

        while match self.peek() {
            Some(token) => token.clone(),
            None => return  Err(ParserError::UnexpectedEndOfInput()),
        } != Token::EOF {
            statements.push(self.parse_statement()?);
        }

        self.expect(Token::EOF)?;

        Ok(Program{statements})
    }
}