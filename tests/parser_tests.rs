use compiler::lexer::Lexer;
use compiler::parser::{Parser, ParserError};
use compiler::ast::*;
use compiler::tokens::Token;

fn assert_program(source: &str, expected: Result<Program, ParserError>,) {
    let mut lexer: Lexer = Lexer::new(source);
    let tokens: Vec<Token> = lexer.tokenise().unwrap();

    let mut parser: Parser = Parser::new(tokens);

    assert_eq!(parser.parse(), expected);
}

#[test]
fn test_number() {
    assert_program(
        "27;",
        Ok(Program {
            statements: vec![
                Statement::Expression(
                    Expression::Number(27)
                )
            ],
        },
    ));
}

#[test]
fn test_addition() {
    assert_program(
        "(1 + 2);",
        Ok(Program {
            statements: vec![
                Statement::Expression(
                    Expression::Calculation {
                        left: Box::new(Expression::Number(1)),
                        operator: Operator::Add,
                        right: Box::new(Expression::Number(2)),
                    }
                )
            ],
        },
    ));
}

#[test]
fn test_nested_expression() {
    assert_program(
        "(1 + (2 * 3));",
        Ok(Program {
            statements: vec![
                Statement::Expression(
                    Expression::Calculation {
                        left: Box::new(Expression::Number(1)),
                        operator: Operator::Add,
                        right: Box::new(
                            Expression::Calculation {
                                left: Box::new(Expression::Number(2)),
                                operator: Operator::Multiply,
                                right: Box::new(Expression::Number(3)),
                            }
                        ),
                    }
                )
            ],
        },
    ));
}

#[test]
fn test_double_nested_expression() {
    assert_program(
        "((1 + 2) * (3 + 4));",
        Ok(Program {
            statements: vec![
                Statement::Expression(
                    Expression::Calculation {
                        left: Box::new(
                            Expression::Calculation {
                                left: Box::new(Expression::Number(1)),
                                operator: Operator::Add,
                                right: Box::new(Expression::Number(2)),
                            }
                        ),
                        operator: Operator::Multiply,
                        right: Box::new(
                            Expression::Calculation {
                                left: Box::new(Expression::Number(3)),
                                operator: Operator::Add,
                                right: Box::new(Expression::Number(4)),
                            }
                        ),
                    }
                )
            ],
        },
    ));
}

#[test]
fn test_empty_program() {
    assert_program(
        "",
        Ok(Program {
            statements: vec![],
        },
    ));
}

#[test]
fn test_multiple_statements() {
    assert_program(
        "(1 + 2); (3 / 4);",
        Ok(Program {
            statements: vec![
                Statement::Expression(
                    Expression::Calculation {
                        left: Box::new(Expression::Number(1)),
                        operator: Operator::Add,
                        right: Box::new(Expression::Number(2)),
                    }
                ),
                Statement::Expression(
                    Expression::Calculation {
                        left: Box::new(Expression::Number(3)),
                        operator: Operator::Divide,
                        right: Box::new(Expression::Number(4)),
                    }
                )
            ],
        },
    ));
}

#[test]
fn test_unexpected_token() {
    assert_program(
        "(1 + 2));",
        Err(ParserError::UnexpectedToken(Token::Semicolon, Token::RightBracket)),
    );
}

#[test]
fn test_expected_operator() {
    assert_program(
        "(1 2);",
        Err(ParserError::ExpectedOperator(Token::Number(2))),
    );
}

#[test]
fn test_expected_expression() {
    assert_program(
        "(+);",
        Err(ParserError::ExpectedExpression(Token::Plus)),
    );
}