// ============================================================
// Bytecode Interpreter (Ignition-style)
//
// Compiles AST to bytecode for efficient interpretation.
// Collects execution frequency data for JIT optimization.
// ============================================================

use crate::ast::ASTNode;
use std::collections::HashMap;

/// Bytecode instruction opcodes
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpCode {
    // Stack operations
    PushConst(u16),    // Push constant from pool
    PushUndefined,
    PushNull,
    PushTrue,
    PushFalse,
    Pop,
    Dup,

    // Variable access
    LoadGlobal(u16),   // Load global by name index
    StoreGlobal(u16),  // Store to global
    LoadLocal(u8),     // Load local by slot index
    StoreLocal(u8),    // Store to local

    // Arithmetic
    Add, Sub, Mul, Div, Mod,
    Negate, Not,

    // Comparison
    Eq, NotEq, StrictEq, StrictNotEq,
    Lt, Gt, LtEq, GtEq,

    // Control flow
    Jump(i16),         // Unconditional jump (offset)
    JumpIfFalse(i16),  // Conditional jump
    JumpIfTrue(i16),
    Call(u8),          // Function call (arg count)
    Return,

    // Object/Array
    NewObject,
    NewArray(u16),     // Array with N elements
    GetProperty(u16),  // Property access by name index
    SetProperty(u16),  // Property set by name index

    // Type checks
    TypeOf,
    InstanceOf,
}

/// A bytecode instruction
#[derive(Debug, Clone)]
pub struct Instruction {
    pub opcode: OpCode,
    pub line: u32,  // Source line for debugging
}

/// Compiled bytecode for a function/script
#[derive(Debug, Clone)]
pub struct Bytecode {
    pub instructions: Vec<Instruction>,
    pub constant_pool: Vec<crate::JSValue>,
    pub name_pool: Vec<String>,
    /// Execution count for hot code detection
    execution_count: u64,
}

/// Bytecode interpreter (Ignition-style)
pub struct Interpreter {
    /// Cached compiled bytecode for hot scripts
    code_cache: HashMap<String, Bytecode>,
}

impl Interpreter {
    pub fn new() -> Self {
        Interpreter {
            code_cache: HashMap::new(),
        }
    }

    /// Compile AST to bytecode
    pub fn compile(&mut self, ast: &ASTNode) -> Result<Bytecode, String> {
        let mut instructions = Vec::new();
        let mut constant_pool = Vec::new();
        let mut name_pool = Vec::new();

        self.compile_node(ast, &mut instructions, &mut constant_pool, &mut name_pool)?;

        // Add implicit return
        instructions.push(Instruction { opcode: OpCode::Return, line: 0 });

        Ok(Bytecode {
            instructions,
            constant_pool,
            name_pool,
            execution_count: 0,
        })
    }

    /// Execute bytecode
    pub fn execute(
        &mut self,
        bytecode: &Bytecode,
        globals: &mut HashMap<String, crate::JSValue>,
    ) -> Result<crate::JSValue, String> {
        let mut stack: Vec<crate::JSValue> = Vec::new();
        let mut locals: Vec<crate::JSValue> = vec![crate::JSValue::Undefined; 256];
        let mut ip: isize = 0; // Instruction pointer

        while ip >= 0 && (ip as usize) < bytecode.instructions.len() {
            let instr = &bytecode.instructions[ip as usize];

            match instr.opcode {
                OpCode::PushConst(idx) => {
                    if let Some(val) = bytecode.constant_pool.get(idx as usize) {
                        stack.push(val.clone());
                    }
                }
                OpCode::PushUndefined => stack.push(crate::JSValue::Undefined),
                OpCode::PushNull => stack.push(crate::JSValue::Null),
                OpCode::PushTrue => stack.push(crate::JSValue::Boolean(true)),
                OpCode::PushFalse => stack.push(crate::JSValue::Boolean(false)),

                OpCode::Add => {
                    let b = stack.pop().unwrap_or(crate::JSValue::Undefined);
                    let a = stack.pop().unwrap_or(crate::JSValue::Undefined);
                    stack.push(self.binary_add(&a, &b));
                }
                OpCode::Sub => {
                    let b = stack.pop().unwrap_or(crate::JSValue::Undefined);
                    let a = stack.pop().unwrap_or(crate::JSValue::Undefined);
                    stack.push(self.binary_arithmetic(&a, &b, |x, y| x - y));
                }
                OpCode::Mul => {
                    let b = stack.pop().unwrap_or(crate::JSValue::Undefined);
                    let a = stack.pop().unwrap_or(crate::JSValue::Undefined);
                    stack.push(self.binary_arithmetic(&a, &b, |x, y| x * y));
                }
                OpCode::Div => {
                    let b = stack.pop().unwrap_or(crate::JSValue::Undefined);
                    let a = stack.pop().unwrap_or(crate::JSValue::Undefined);
                    stack.push(self.binary_arithmetic(&a, &b, |x, y| x / y));
                }
                OpCode::Not => {
                    let a = stack.pop().unwrap_or(crate::JSValue::Undefined);
                    stack.push(crate::JSValue::Boolean(!self.is_truthy(&a)));
                }
                OpCode::StrictEq => {
                    let b = stack.pop().unwrap_or(crate::JSValue::Undefined);
                    let a = stack.pop().unwrap_or(crate::JSValue::Undefined);
                    stack.push(crate::JSValue::Boolean(a == b));
                }
                OpCode::Return => break,
                _ => {} // Other opcodes are stubs for now
            }

            ip += 1;
        }

        Ok(stack.pop().unwrap_or(crate::JSValue::Undefined))
    }

    /// Get execution count for hot code detection
    pub fn execution_count(&self, bytecode: &Bytecode) -> u64 {
        bytecode.execution_count
    }

    // ============================================================
    // Helpers
    // ============================================================

    fn compile_node(
        &self,
        node: &ASTNode,
        instructions: &mut Vec<Instruction>,
        constant_pool: &mut Vec<crate::JSValue>,
        name_pool: &mut Vec<String>,
    ) -> Result<(), String> {
        match node {
            ASTNode::Program(nodes) => {
                for n in nodes {
                    self.compile_node(n, instructions, constant_pool, name_pool)?;
                }
            }
            ASTNode::ExpressionStatement(expr) => {
                self.compile_node(expr, instructions, constant_pool, name_pool)?;
                instructions.push(Instruction { opcode: OpCode::Pop, line: 0 });
            }
            ASTNode::Literal(lit) => {
                let val = match lit {
                    crate::ast::Literal::Number(n) => crate::JSValue::Number(*n),
                    crate::ast::Literal::String(s) => crate::JSValue::String(s.clone()),
                    crate::ast::Literal::Boolean(b) => crate::JSValue::Boolean(*b),
                    crate::ast::Literal::Null => crate::JSValue::Null,
                    crate::ast::Literal::Undefined => crate::JSValue::Undefined,
                };
                let idx = constant_pool.len() as u16;
                constant_pool.push(val);
                instructions.push(Instruction { opcode: OpCode::PushConst(idx), line: 0 });
            }
            ASTNode::Identifier(_name) => {
                // For now, push undefined for identifiers
                instructions.push(Instruction { opcode: OpCode::PushUndefined, line: 0 });
            }
            _ => {
                // Other AST nodes not yet compiled
                instructions.push(Instruction { opcode: OpCode::PushUndefined, line: 0 });
            }
        }
        Ok(())
    }

    fn is_truthy(&self, val: &crate::JSValue) -> bool {
        match val {
            crate::JSValue::Undefined | crate::JSValue::Null => false,
            crate::JSValue::Boolean(b) => *b,
            crate::JSValue::Number(n) => *n != 0.0 && !n.is_nan(),
            crate::JSValue::String(s) => !s.is_empty(),
            _ => true,
        }
    }

    fn binary_add(&self, a: &crate::JSValue, b: &crate::JSValue) -> crate::JSValue {
        match (a, b) {
            (crate::JSValue::Number(x), crate::JSValue::Number(y)) => crate::JSValue::Number(x + y),
            (crate::JSValue::String(x), crate::JSValue::String(y)) => crate::JSValue::String(format!("{}{}", x, y)),
            _ => crate::JSValue::Number(f64::NAN),
        }
    }

    fn binary_arithmetic<F>(&self, a: &crate::JSValue, b: &crate::JSValue, op: F) -> crate::JSValue
    where F: Fn(f64, f64) -> f64
    {
        match (a, b) {
            (crate::JSValue::Number(x), crate::JSValue::Number(y)) => crate::JSValue::Number(op(*x, *y)),
            _ => crate::JSValue::Number(f64::NAN),
        }
    }
}

impl Default for Interpreter {
    fn default() -> Self {
        Self::new()
    }
}
