#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Operator {
    Add,
    Subtract,
    Multiply,
    Divide,
}

#[derive(Debug, PartialEq)]
pub enum Expression {
    Number(i32),
    Calculation {
        left: Box<Expression>,
        operator: Operator,
        right: Box<Expression>
    }
}

#[derive(Debug, PartialEq)]
pub enum Statement {
    Expression(Expression)
}

#[derive(Debug, PartialEq)]
pub struct Program {
    pub statements: Vec<Statement>,
}
