use crate::ast::{DataType, Expression, Operator, Program, Statement};
use std::collections::HashMap;
use std::fmt;

#[derive(Debug, PartialEq)]
pub enum CodeGenError {
    RegistersFull,
    TriedToFreeUnusedRegister,
    UnsupportedOperator(Operator),
    VariableAlreadyDeclared(String),
    VariableNotDeclared(String),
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

            CodeGenError::VariableAlreadyDeclared(identifier) => {
                write!(
                    f,
                    "Variable with identifier '{}' has already been declared",
                    identifier
                )
            }

            CodeGenError::VariableNotDeclared(identifier) => {
                write!(
                    f,
                    "Variable with identifier '{}' has not been declared",
                    identifier
                )
            }
        }
    }
}

#[derive(PartialEq, Clone, Copy)]
pub enum RegAllocs {
    Unused,
    Used,
}

#[derive(PartialEq, Clone, Copy)]
pub struct Variable {
    pub address: u32,
    pub data_type: DataType,
}

pub struct CodeGen {
    regs: [RegAllocs; 16],
    instructions: Vec<String>,

    variables: HashMap<String, Variable>,
    next_address: u32,
}

impl Default for CodeGen {
    fn default() -> Self {
        Self {
            regs: [RegAllocs::Unused; 16],
            instructions: Vec::new(),

            variables: HashMap::new(),
            next_address: 0x4000,
        }
    }
}

impl CodeGen {
    pub fn new() -> Self {
        Self::default()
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
            Statement::Declaration {
                identifier,
                datatype,
                value,
            } => {
                let addr = self.allocate_variable(identifier.to_string(), *datatype)?;
                let reg = self.generate_expression(value)?;
                self.add_instr(format!("STOREA R{}, {:#x}", reg, addr));
                self.free_reg(reg)?;
            }

            Statement::Assignment { identifier, value } => {
                let variable: Variable = match self.variables.get(identifier) {
                    Some(variable) => *variable,
                    None => return Err(CodeGenError::VariableNotDeclared(identifier.to_string())),
                };
                let reg = self.generate_expression(value)?;
                self.add_instr(format!("STOREA R{}, {:#x}", reg, variable.address));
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
            }

            Expression::Identifier(identifier) => {
                let reg = self.alloc_reg()?;
                let variable: Variable = match self.variables.get(identifier) {
                    Some(variable) => *variable,
                    None => return Err(CodeGenError::VariableNotDeclared(identifier.to_string())),
                };
                self.add_instr(format!("LOADA R{}, {:#x}", reg, variable.address));
                Ok(reg)
            }

            Expression::Calculation {
                left,
                operator,
                right,
            } => {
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
            }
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

    fn allocate_variable(
        &mut self,
        identifier: String,
        data_type: DataType,
    ) -> Result<u32, CodeGenError> {
        if self.variables.contains_key(&identifier) {
            return Err(CodeGenError::VariableAlreadyDeclared(identifier));
        }

        let address: u32 = self.next_address;
        self.next_address += data_type.size();

        self.variables
            .insert(identifier, Variable { address, data_type });

        Ok(address)
    }
}
