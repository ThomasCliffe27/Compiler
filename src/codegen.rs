use crate::ast::{Expression, Statement, Program, Operator};
use std::fmt;

#[derive(Debug, PartialEq)]
pub enum CodeGenError {
    RegistersFull,
    TriedToFreeUnusedRegister,
    UnsupportedOperator(Operator),
}

impl fmt::Display for CodeGenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CodeGenError::RegistersFull => {
                write!(f, "No available registers")
            }

            CodeGenError::TriedToFreeUnusedRegister => {
                write!(f, "Tried to free an unused register")
            }

            CodeGenError::UnsupportedOperator(operator) => {
                write!(f, "Unsupported operator: '{:?}'", operator)
            }
        }
    }
}

#[derive(PartialEq, Clone, Copy)]
pub enum RegAllocs {
    Unused,
    Used
}

pub struct CodeGen {
    regs: [RegAllocs; 16],
    instructions: Vec<String>,
}

impl CodeGen {
    pub fn new() -> Self {
        Self {
            regs: [RegAllocs::Unused; 16],
            instructions: Vec::new(),
        }
    }

    pub fn get_assembly(&self) -> String {
        self.instructions.join("\n")
    }

    pub fn generate_program(&mut self, program: &Program) -> Result<(), CodeGenError> {
        for statement in &program.statements {
            self.generate_statement(statement)?;
        }
        self.add_instr("HALT".to_string());
        Ok(())
    }

    fn generate_statement(&mut self, statement: &Statement) -> Result<(), CodeGenError> {
        match statement {
            Statement::Expression(expr) => {
                let reg = self.generate_expression(expr)?;
                self.free_reg(reg)?;
            }
        }

        Ok(())
    }

    fn generate_expression(&mut self, expression: &Expression) -> Result<u8, CodeGenError> {
        match expression {
            Expression::Number(n) => {
                let reg = self.alloc_reg()?;
                self.add_instr(format!("LOADI R{}, {}", reg, n));
                Ok(reg)
            },

            Expression::Calculation{left, operator, right} => {
                let instruction = match operator {
                    Operator::Add => "ADD",
                    Operator::Subtract => "SUB",
                    _ => return Err(CodeGenError::UnsupportedOperator(*operator)),
                };
                
                let lhs = self.generate_expression(left)?;
                let rhs = self.generate_expression(right)?;

                self.add_instr(format!("{} R{}, R{}, R{}", instruction, lhs, lhs, rhs));
                self.free_reg(rhs)?;
                Ok(lhs)
            },
        }
    }

    fn add_instr(&mut self, instruction: String) {
        self.instructions.push(instruction);
    }

    fn alloc_reg(&mut self) -> Result<u8, CodeGenError> {
        for i in 0..self.regs.len() {
            if self.regs[i] == RegAllocs::Unused {
                self.regs[i] = RegAllocs::Used;
                return Ok(i as u8);
            }
        }
        Err(CodeGenError::RegistersFull)
    }

    fn free_reg(&mut self, reg: u8) -> Result<(), CodeGenError> {
        if self.regs[reg as usize] == RegAllocs::Used {
            self.regs[reg as usize] = RegAllocs::Unused;
            return Ok(());
        }
        Err(CodeGenError::TriedToFreeUnusedRegister)
    }
}