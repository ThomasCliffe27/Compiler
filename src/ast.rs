#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Operator {
    Add,
    Subtract,
    Multiply,
    Divide,
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum DataType {
    U8,
}

impl DataType {
    pub fn size(&self) -> u32 {
        match self {
            DataType::U8 => 1,
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum Expression {
    Number(i32),
    Identifier(String),
    Calculation {
        left: Box<Expression>,
        operator: Operator,
        right: Box<Expression>,
    },
}

#[derive(Debug, PartialEq)]
pub enum Statement {
    Declaration {
        identifier: String,
        datatype: DataType,
        value: Expression,
    },
    Assignment {
        identifier: String,
        value: Expression,
    },
}

#[derive(Debug, PartialEq)]
pub struct Program {
    pub statements: Vec<Statement>,
}
