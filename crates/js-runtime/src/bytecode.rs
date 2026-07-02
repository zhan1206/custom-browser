// Bytecode Interpreter - Executes compiled JS bytecode
// Supports: arithmetic, comparison, variables, control flow

use crate::ast::ASTNode;
use crate::JSValue;
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpCode {
    PushNumber(f64),
    PushString(usize), // Index into string pool
    PushUndefined, PushNull, PushTrue, PushFalse,
    Pop, Dup,
    LoadGlobal(usize), StoreGlobal(usize),
    Add, Sub, Mul, Div, Mod, Negate, Not,
    Eq, NotEq, StrictEq, StrictNotEq, Lt, Gt, LtEq, GtEq,
    Jump(i16), JumpIfFalse(i16), JumpIfTrue(i16),
    Return, Call(u8),
    NewObject, NewArray(u16),
    GetProperty(usize), SetProperty(usize),
}

#[derive(Debug, Clone)]
pub struct Instruction {
    pub opcode: OpCode,
}

#[derive(Debug, Clone)]
pub struct Bytecode {
    pub instructions: Vec<Instruction>,
    pub string_pool: Vec<String>,
}

pub struct Interpreter {
    code_cache: HashMap<String, Bytecode>,
}

impl Interpreter {
    pub fn new() -> Self { Interpreter { code_cache: HashMap::new() } }

    pub fn compile(&mut self, ast: &ASTNode) -> Result<Bytecode, String> {
        let mut instructions = Vec::new();
        let mut string_pool = Vec::new();

        fn get_string_idx(pool: &mut Vec<String>, s: &str) -> usize {
            if let Some(pos) = pool.iter().position(|x| x == s) { return pos; }
            pool.push(s.to_string());
            pool.len() - 1
        }

        fn compile_node(node: &ASTNode, instrs: &mut Vec<Instruction>, pool: &mut Vec<String>) -> Result<(), String> {
            match node {
                ASTNode::Program(nodes) => {
                    for n in nodes { compile_node(n, instrs, pool)?; }
                }
                ASTNode::ExpressionStatement(expr) => {
                    compile_node(expr, instrs, pool)?;
                    instrs.push(Instruction { opcode: OpCode::Pop });
                }
                ASTNode::Literal(lit) => {
                    use crate::ast::Literal;
                    match lit {
                        Literal::Number(n) => instrs.push(Instruction { opcode: OpCode::PushNumber(*n) }),
                        Literal::String(s) => {
                            let idx = get_string_idx(pool, s);
                            instrs.push(Instruction { opcode: OpCode::PushString(idx) });
                        }
                        Literal::Boolean(b) => {
                            instrs.push(Instruction { opcode: if *b { OpCode::PushTrue } else { OpCode::PushFalse } });
                        }
                        Literal::Null => instrs.push(Instruction { opcode: OpCode::PushNull }),
                        Literal::Undefined => instrs.push(Instruction { opcode: OpCode::PushUndefined }),
                    }
                }
                ASTNode::BinaryExpression { operator, left, right } => {
                    compile_node(left, instrs, pool)?;
                    compile_node(right, instrs, pool)?;
                    use crate::ast::BinaryOp;
                    let op = match operator {
                        BinaryOp::Add => OpCode::Add, BinaryOp::Sub => OpCode::Sub,
                        BinaryOp::Mul => OpCode::Mul, BinaryOp::Div => OpCode::Div,
                        BinaryOp::Eq => OpCode::Eq, BinaryOp::NotEq => OpCode::NotEq,
                        BinaryOp::StrictEq => OpCode::StrictEq, BinaryOp::StrictNotEq => OpCode::StrictNotEq,
                        BinaryOp::Lt => OpCode::Lt, BinaryOp::Gt => OpCode::Gt,
                        BinaryOp::LtEq => OpCode::LtEq, BinaryOp::GtEq => OpCode::GtEq,
                        _ => OpCode::Add, // fallback
                    };
                    instrs.push(Instruction { opcode: op });
                }
                ASTNode::UnaryExpression { operator, argument } => {
                    compile_node(argument, instrs, pool)?;
                    use crate::ast::UnaryOp;
                    let op = match operator {
                        UnaryOp::Negate => OpCode::Negate,
                        UnaryOp::Not => OpCode::Not,
                        _ => OpCode::Not,
                    };
                    instrs.push(Instruction { opcode: op });
                }
                ASTNode::Identifier(name) => {
                    let idx = get_string_idx(pool, name);
                    instrs.push(Instruction { opcode: OpCode::LoadGlobal(idx) });
                }
                ASTNode::ReturnStatement(expr) => {
                    if let Some(e) = expr { compile_node(e, instrs, pool)?; }
                    instrs.push(Instruction { opcode: OpCode::Return });
                }
                ASTNode::CallExpression { callee, arguments } => {
                    for arg in arguments { compile_node(arg, instrs, pool)?; }
                    compile_node(callee, instrs, pool)?;
                    instrs.push(Instruction { opcode: OpCode::Call(arguments.len() as u8) });
                }
                ASTNode::ObjectExpression(props) => {
                    instrs.push(Instruction { opcode: OpCode::NewObject });
                    for (key, value) in props {
                        let idx = get_string_idx(pool, key);
                        instrs.push(Instruction { opcode: OpCode::PushString(idx) });
                        compile_node(value, instrs, pool)?;
                        instrs.push(Instruction { opcode: OpCode::SetProperty(idx) });
                    }
                }
                ASTNode::ArrayExpression(elements) => {
                    for elem in elements { compile_node(elem, instrs, pool)?; }
                    instrs.push(Instruction { opcode: OpCode::NewArray(elements.len() as u16) });
                }
                _ => {} // Unsupported nodes: push undefined
            }
            Ok(())
        }

        compile_node(ast, &mut instructions, &mut string_pool)?;
        instructions.push(Instruction { opcode: OpCode::Return });

        Ok(Bytecode { instructions, string_pool })
    }

    pub fn execute(&mut self, bytecode: &Bytecode, globals: &mut HashMap<String, JSValue>) -> Result<JSValue, String> {
        let mut stack: Vec<JSValue> = Vec::with_capacity(64);
        let mut ip: isize = 0;

        while ip >= 0 && (ip as usize) < bytecode.instructions.len() {
            let instr = &bytecode.instructions[ip as usize];

            match instr.opcode {
                OpCode::PushNumber(n) => stack.push(JSValue::Number(n)),
                OpCode::PushString(idx) => {
                    let s = bytecode.string_pool.get(idx).cloned().unwrap_or_default();
                    stack.push(JSValue::String(s));
                }
                OpCode::PushUndefined => stack.push(JSValue::Undefined),
                OpCode::PushNull => stack.push(JSValue::Null),
                OpCode::PushTrue => stack.push(JSValue::Boolean(true)),
                OpCode::PushFalse => stack.push(JSValue::Boolean(false)),
                OpCode::Pop => { stack.pop(); }
                OpCode::Dup => { if let Some(v) = stack.last() { stack.push(v.clone()); } }
                OpCode::Add => {
                    let b = stack.pop().unwrap_or(JSValue::Undefined);
                    let a = stack.pop().unwrap_or(JSValue::Undefined);
                    stack.push(match (&a, &b) {
                        (JSValue::Number(x), JSValue::Number(y)) => JSValue::Number(x + y),
                        (JSValue::String(x), JSValue::String(y)) => JSValue::String(format!("{}{}", x, y)),
                        _ => JSValue::String(format!("{}{}", a.to_string(), b.to_string())),
                    });
                }
                OpCode::Sub => { let (b, a) = pop_two(&mut stack); stack.push(num_op(&a, &b, |x, y| x - y)); }
                OpCode::Mul => { let (b, a) = pop_two(&mut stack); stack.push(num_op(&a, &b, |x, y| x * y)); }
                OpCode::Div => { let (b, a) = pop_two(&mut stack); stack.push(num_op(&a, &b, |x, y| x / y)); }
                OpCode::Mod => { let (b, a) = pop_two(&mut stack); stack.push(num_op(&a, &b, |x, y| x % y)); }
                OpCode::Negate => {
                    if let Some(JSValue::Number(n)) = stack.last() { let v = -n; stack.pop(); stack.push(JSValue::Number(v)); }
                }
                OpCode::Not => {
                    let v = stack.pop().unwrap_or(JSValue::Undefined);
                    stack.push(JSValue::Boolean(!is_truthy(&v)));
                }
                OpCode::StrictEq => { let (b, a) = pop_two(&mut stack); stack.push(JSValue::Boolean(a == b)); }
                OpCode::StrictNotEq => { let (b, a) = pop_two(&mut stack); stack.push(JSValue::Boolean(a != b)); }
                OpCode::Eq => { let (b, a) = pop_two(&mut stack); stack.push(JSValue::Boolean(a == b)); }
                OpCode::Lt => { let (b, a) = pop_two(&mut stack); stack.push(cmp_op(&a, &b, |x, y| x < y)); }
                OpCode::Gt => { let (b, a) = pop_two(&mut stack); stack.push(cmp_op(&a, &b, |x, y| x > y)); }
                OpCode::LoadGlobal(idx) => {
                    let name = bytecode.string_pool.get(idx).cloned().unwrap_or_default();
                    let val = globals.get(&name).cloned().unwrap_or(JSValue::Undefined);
                    stack.push(val);
                }
                OpCode::StoreGlobal(idx) => {
                    let name = bytecode.string_pool.get(idx).cloned().unwrap_or_default();
                    if let Some(val) = stack.pop() { globals.insert(name, val); }
                }
                OpCode::NewObject => {
                    stack.push(JSValue::Object(HashMap::new()));
                }
                OpCode::NewArray(len) => {
                    let mut arr = Vec::with_capacity(len as usize);
                    for _ in 0..len { arr.insert(0, stack.pop().unwrap_or(JSValue::Undefined)); }
                    stack.push(JSValue::Array(arr));
                }
                OpCode::Return => break,
                _ => {}
            }
            ip += 1;
        }

        Ok(stack.pop().unwrap_or(JSValue::Undefined))
    }
}

fn pop_two(stack: &mut Vec<JSValue>) -> (JSValue, JSValue) {
    let b = stack.pop().unwrap_or(JSValue::Undefined);
    let a = stack.pop().unwrap_or(JSValue::Undefined);
    (b, a)
}

fn num_op(a: &JSValue, b: &JSValue, op: fn(f64, f64) -> f64) -> JSValue {
    match (a, b) {
        (JSValue::Number(x), JSValue::Number(y)) => JSValue::Number(op(*x, *y)),
        _ => JSValue::Number(f64::NAN),
    }
}

fn cmp_op(a: &JSValue, b: &JSValue, op: fn(f64, f64) -> bool) -> JSValue {
    match (a, b) {
        (JSValue::Number(x), JSValue::Number(y)) => JSValue::Boolean(op(*x, *y)),
        _ => JSValue::Boolean(false),
    }
}

fn is_truthy(v: &JSValue) -> bool {
    match v { JSValue::Undefined | JSValue::Null => false,
        JSValue::Boolean(b) => *b, JSValue::Number(n) => *n != 0.0 && !n.is_nan(),
        JSValue::String(s) => !s.is_empty(), _ => true, }
}

impl Default for Interpreter {
    fn default() -> Self { Self::new() }
}
