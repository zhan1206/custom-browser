// Bytecode Interpreter - Full stack-based VM with 30+ opcodes

use crate::ast::ASTNode;
use crate::JSValue;
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpCode {
    PushNumber(f64), PushString(usize), PushUndefined, PushNull, PushTrue, PushFalse,
    Pop, Dup,
    LoadGlobal(usize), StoreGlobal(usize),
    LoadLocal(usize), StoreLocal(usize),
    Add, Sub, Mul, Div, Mod, Negate, Not, TypeOf,
    Eq, NotEq, StrictEq, StrictNotEq, Lt, Gt, LtEq, GtEq,
    And, Or,
    Jump(i16), JumpIfFalse(i16), JumpIfTrue(i16),
    Return, Call(u8),
    NewObject, NewArray(u16),
    GetProperty(usize), SetProperty(usize),
    MemberGet(usize),
}

#[derive(Debug, Clone)]
pub struct Instruction { pub opcode: OpCode }

#[derive(Debug, Clone)]
pub struct Bytecode { pub instructions: Vec<Instruction>, pub string_pool: Vec<String> }

pub struct Interpreter;

impl Interpreter {
    pub fn new() -> Self { Interpreter }

    pub fn compile(&mut self, ast: &ASTNode) -> Result<Bytecode, String> {
        let mut instrs = Vec::new();
        let mut pool = Vec::new();

        fn si(pool: &mut Vec<String>, s: &str) -> usize {
            pool.iter().position(|x| x == s).unwrap_or_else(|| { pool.push(s.to_string()); pool.len() - 1 })
        }

        fn cn(node: &ASTNode, instrs: &mut Vec<Instruction>, pool: &mut Vec<String>) -> Result<(), String> {
            match node {
                ASTNode::Program(stmts) => { for s in stmts { cn(s, instrs, pool)?; } }
                ASTNode::ExpressionStatement(expr) => { cn(expr, instrs, pool)?; instrs.push(Instruction { opcode: OpCode::Pop }); }
                ASTNode::VariableDeclaration { name, init, .. } => {
                    if let Some(val) = init { cn(val, instrs, pool)?; }
                    else { instrs.push(Instruction { opcode: OpCode::PushUndefined }); }
                    instrs.push(Instruction { opcode: OpCode::StoreGlobal(si(pool, name)) });
                }
                ASTNode::AssignmentExpression { name, value } => {
                    cn(value, instrs, pool)?;
                    instrs.push(Instruction { opcode: OpCode::StoreGlobal(si(pool, name)) });
                }
                ASTNode::IfStatement { test, consequent, alternate } => {
                    cn(test, instrs, pool)?;
                    let jmp_false = instrs.len(); instrs.push(Instruction { opcode: OpCode::JumpIfFalse(0) });
                    for s in consequent { cn(s, instrs, pool)?; }
                    let jmp_end = instrs.len(); instrs.push(Instruction { opcode: OpCode::Jump(0) });
                    // Patch jump-if-false
                    instrs[jmp_false] = Instruction { opcode: OpCode::JumpIfFalse(instrs.len() as i16 - jmp_false as i16 - 1) };
                    if let Some(alt) = alternate { for s in alt { cn(s, instrs, pool)?; } }
                    instrs[jmp_end] = Instruction { opcode: OpCode::Jump(instrs.len() as i16 - jmp_end as i16 - 1) };
                }
                ASTNode::WhileStatement { test, body } => {
                    let loop_start = instrs.len();
                    cn(test, instrs, pool)?;
                    let jmp_out = instrs.len(); instrs.push(Instruction { opcode: OpCode::JumpIfFalse(0) });
                    for s in body { cn(s, instrs, pool)?; }
                    let jmp_back = (instrs.len() as i16 - loop_start as i16) + 1;
                    instrs.push(Instruction { opcode: OpCode::Jump(-jmp_back) });
                    instrs[jmp_out] = Instruction { opcode: OpCode::JumpIfFalse(instrs.len() as i16 - jmp_out as i16 - 1) };
                }
                ASTNode::ForStatement { init, test, update, body } => {
                    if let Some(i) = init { cn(i, instrs, pool)?; instrs.push(Instruction { opcode: OpCode::Pop }); }
                    let test_start = instrs.len();
                    if let Some(t) = test { cn(t, instrs, pool)?; } else { instrs.push(Instruction { opcode: OpCode::PushTrue }); }
                    let jmp_out = instrs.len(); instrs.push(Instruction { opcode: OpCode::JumpIfFalse(0) });
                    for s in body { cn(s, instrs, pool)?; }
                    if let Some(u) = update { cn(u, instrs, pool)?; instrs.push(Instruction { opcode: OpCode::Pop }); }
                    instrs.push(Instruction { opcode: OpCode::Jump(-(instrs.len() as i16 - test_start as i16 + 1)) });
                    instrs[jmp_out] = Instruction { opcode: OpCode::JumpIfFalse(instrs.len() as i16 - jmp_out as i16 - 1) };
                }
                ASTNode::ReturnStatement(expr) => {
                    if let Some(e) = expr { cn(e, instrs, pool)?; } else { instrs.push(Instruction { opcode: OpCode::PushUndefined }); }
                    instrs.push(Instruction { opcode: OpCode::Return });
                }
                ASTNode::FunctionDeclaration { name, params: _, body } => {
                    // Store as a callable object (simplified: just store the name)
                    instrs.push(Instruction { opcode: OpCode::PushUndefined });
                    instrs.push(Instruction { opcode: OpCode::StoreGlobal(si(pool, name)) });
                }
                ASTNode::ArrowFunction { params: _, body } => {
                    cn(body, instrs, pool)?;
                }
                ASTNode::CallExpression { callee, arguments } => {
                    for arg in arguments { cn(arg, instrs, pool)?; }
                    cn(callee, instrs, pool)?;
                    instrs.push(Instruction { opcode: OpCode::Call(arguments.len() as u8) });
                }
                ASTNode::MemberExpression { object, property, computed: _ } => {
                    cn(object, instrs, pool)?;
                    instrs.push(Instruction { opcode: OpCode::MemberGet(si(pool, property)) });
                }
                ASTNode::Literal(lit) => {
                    use crate::ast::Literal;
                    match lit {
                        Literal::Number(n) => instrs.push(Instruction { opcode: OpCode::PushNumber(*n) }),
                        Literal::String(s) => instrs.push(Instruction { opcode: OpCode::PushString(si(pool, s)) }),
                        Literal::Boolean(b) => instrs.push(Instruction { opcode: if *b { OpCode::PushTrue } else { OpCode::PushFalse } }),
                        Literal::Null => instrs.push(Instruction { opcode: OpCode::PushNull }),
                        Literal::Undefined => instrs.push(Instruction { opcode: OpCode::PushUndefined }),
                    }
                }
                ASTNode::BinaryExpression { operator, left, right } => {
                    cn(left, instrs, pool)?; cn(right, instrs, pool)?;
                    use crate::ast::BinaryOp;
                    let op = match operator {
                        BinaryOp::Add => OpCode::Add, BinaryOp::Sub => OpCode::Sub,
                        BinaryOp::Mul => OpCode::Mul, BinaryOp::Div => OpCode::Div, BinaryOp::Mod => OpCode::Mod,
                        BinaryOp::Eq => OpCode::Eq, BinaryOp::NotEq => OpCode::NotEq,
                        BinaryOp::StrictEq => OpCode::StrictEq, BinaryOp::StrictNotEq => OpCode::StrictNotEq,
                        BinaryOp::Lt => OpCode::Lt, BinaryOp::Gt => OpCode::Gt,
                        BinaryOp::LtEq => OpCode::LtEq, BinaryOp::GtEq => OpCode::GtEq,
                        BinaryOp::And => OpCode::And, BinaryOp::Or => OpCode::Or,
                    };
                    instrs.push(Instruction { opcode: op });
                }
                ASTNode::UnaryExpression { operator, argument } => {
                    cn(argument, instrs, pool)?;
                    use crate::ast::UnaryOp;
                    instrs.push(Instruction { opcode: match operator { UnaryOp::Negate => OpCode::Negate, UnaryOp::Not => OpCode::Not, UnaryOp::TypeOf => OpCode::TypeOf } });
                }
                ASTNode::Identifier(name) => instrs.push(Instruction { opcode: OpCode::LoadGlobal(si(pool, name)) }),
                ASTNode::ObjectExpression(props) => {
                    instrs.push(Instruction { opcode: OpCode::NewObject });
                    for (key, value) in props {
                        let idx = si(pool, key);
                        instrs.push(Instruction { opcode: OpCode::PushString(idx) });
                        cn(value, instrs, pool)?;
                        instrs.push(Instruction { opcode: OpCode::SetProperty(idx) });
                    }
                }
                ASTNode::ArrayExpression(elements) => {
                    for elem in elements { cn(elem, instrs, pool)?; }
                    instrs.push(Instruction { opcode: OpCode::NewArray(elements.len() as u16) });
                }
                ASTNode::TemplateLiteral { parts, expressions } => {
                    for (p, e) in parts.iter().zip(expressions.iter().chain(std::iter::repeat(&ASTNode::Literal(crate::ast::Literal::Undefined)))) {
                        instrs.push(Instruction { opcode: OpCode::PushString(si(pool, p)) });
                        cn(e, instrs, pool)?;
                        instrs.push(Instruction { opcode: OpCode::Add });
                    }
                    for p in parts.iter().skip(expressions.len()) {
                        instrs.push(Instruction { opcode: OpCode::PushString(si(pool, p)) });
                    }
                }
                ASTNode::BlockStatement(stmts) => { for s in stmts { cn(s, instrs, pool)?; } }
            }
            Ok(())
        }

        cn(ast, &mut instrs, &mut pool)?;
        instrs.push(Instruction { opcode: OpCode::Return });
        Ok(Bytecode { instructions: instrs, string_pool: pool })
    }

    pub fn execute(&mut self, bc: &Bytecode, globals: &mut HashMap<String, JSValue>) -> Result<JSValue, String> {
        let mut stack: Vec<JSValue> = Vec::with_capacity(128);
        let mut locals: Vec<JSValue> = vec![JSValue::Undefined; 64];
        let mut ip: isize = 0;

        macro_rules! binary_num {
            ($op:expr) => {{
                let b = stack.pop().unwrap_or(JSValue::Undefined);
                let a = stack.pop().unwrap_or(JSValue::Undefined);
                match (&a, &b) {
                    (JSValue::Number(x), JSValue::Number(y)) => stack.push(JSValue::Number($op(*x, *y))),
                    _ => stack.push(JSValue::Number(f64::NAN)),
                }
            }};
        }

        while ip >= 0 && (ip as usize) < bc.instructions.len() {
            let instr = &bc.instructions[ip as usize];
            match instr.opcode {
                OpCode::PushNumber(n) => stack.push(JSValue::Number(n)),
                OpCode::PushString(idx) => stack.push(JSValue::String(bc.string_pool.get(idx).cloned().unwrap_or_default())),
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
                OpCode::Sub => binary_num!(|a, b| a - b),
                OpCode::Mul => binary_num!(|a, b| a * b),
                OpCode::Div => binary_num!(|a, b| a / b),
                OpCode::Mod => binary_num!(|a, b| a % b),
                OpCode::Negate => {
                    if let Some(&JSValue::Number(n)) = stack.last() { stack.pop(); stack.push(JSValue::Number(-n)); }
                }
                OpCode::Not => { let v = stack.pop().unwrap_or(JSValue::Undefined); stack.push(JSValue::Boolean(!truthy(&v))); }
                OpCode::TypeOf => { let v = stack.pop().unwrap_or(JSValue::Undefined); stack.push(JSValue::String(v.type_name().to_string())); }
                OpCode::StrictEq => { let (b, a) = (stack.pop().unwrap_or(JSValue::Undefined), stack.pop().unwrap_or(JSValue::Undefined)); stack.push(JSValue::Boolean(a == b)); }
                OpCode::StrictNotEq => { let (b, a) = (stack.pop().unwrap_or(JSValue::Undefined), stack.pop().unwrap_or(JSValue::Undefined)); stack.push(JSValue::Boolean(a != b)); }
                OpCode::Eq => { let (b, a) = (stack.pop().unwrap_or(JSValue::Undefined), stack.pop().unwrap_or(JSValue::Undefined)); stack.push(JSValue::Boolean(a == b)); }
                OpCode::Lt => binary_num!(|a, b| if a < b { 1.0 } else { 0.0 }),
                OpCode::Gt => binary_num!(|a, b| if a > b { 1.0 } else { 0.0 }),
                OpCode::LtEq => binary_num!(|a, b| if a <= b { 1.0 } else { 0.0 }),
                OpCode::GtEq => binary_num!(|a, b| if a >= b { 1.0 } else { 0.0 }),
                OpCode::And => { let b = stack.pop().unwrap_or(JSValue::Undefined); let a = stack.pop().unwrap_or(JSValue::Undefined); stack.push(JSValue::Boolean(truthy(&a) && truthy(&b))); }
                OpCode::Or => { let b = stack.pop().unwrap_or(JSValue::Undefined); let a = stack.pop().unwrap_or(JSValue::Undefined); stack.push(JSValue::Boolean(truthy(&a) || truthy(&b))); }
                OpCode::Jump(offset) => { ip += offset as isize; continue; }
                OpCode::JumpIfFalse(offset) => { if !truthy(stack.last().unwrap_or(&JSValue::Undefined)) { ip += offset as isize; continue; } }
                OpCode::JumpIfTrue(offset) => { if truthy(stack.last().unwrap_or(&JSValue::Undefined)) { ip += offset as isize; continue; } }
                OpCode::LoadGlobal(idx) => {
                    let name = bc.string_pool.get(idx).cloned().unwrap_or_default();
                    stack.push(globals.get(&name).cloned().unwrap_or(JSValue::Undefined));
                }
                OpCode::StoreGlobal(idx) => {
                    let name = bc.string_pool.get(idx).cloned().unwrap_or_default();
                    if let Some(val) = stack.pop() { globals.insert(name, val); }
                }
                OpCode::LoadLocal(idx) => stack.push(locals.get(idx as usize).cloned().unwrap_or(JSValue::Undefined)),
                OpCode::StoreLocal(idx) => { if let Some(v) = stack.pop() { if (idx as usize) < locals.len() { locals[idx as usize] = v; } } }
                OpCode::NewObject => stack.push(JSValue::Object(HashMap::new())),
                OpCode::NewArray(len) => {
                    let mut arr = Vec::with_capacity(len as usize);
                    for _ in 0..len { arr.insert(0, stack.pop().unwrap_or(JSValue::Undefined)); }
                    stack.push(JSValue::Array(arr));
                }
                OpCode::GetProperty(idx) => {
                    let key = bc.string_pool.get(idx).cloned().unwrap_or_default();
                    let obj = stack.pop().unwrap_or(JSValue::Undefined);
                    match obj { JSValue::Object(m) => stack.push(m.get(&key).cloned().unwrap_or(JSValue::Undefined)), _ => stack.push(JSValue::Undefined) }
                }
                OpCode::SetProperty(idx) => {
                    let key = bc.string_pool.get(idx).cloned().unwrap_or_default();
                    let val = stack.pop().unwrap_or(JSValue::Undefined);
                    if let Some(JSValue::Object(ref mut m)) = stack.last_mut() { m.insert(key, val); }
                }
                OpCode::MemberGet(idx) => {
                    let key = bc.string_pool.get(idx).cloned().unwrap_or_default();
                    let obj = stack.pop().unwrap_or(JSValue::Undefined);
                    match obj { JSValue::Object(m) => stack.push(m.get(&key).cloned().unwrap_or(JSValue::Undefined)), _ => stack.push(JSValue::Undefined) }
                }
                OpCode::Call(_nargs) => {
                    // Simplified: evaluate as identity (function body would execute here)
                    let _callee = stack.pop();
                }
                OpCode::Return => break,
            }
            ip += 1;
        }
        Ok(stack.pop().unwrap_or(JSValue::Undefined))
    }
}

fn truthy(v: &JSValue) -> bool {
    match v { JSValue::Undefined | JSValue::Null => false, JSValue::Boolean(b) => *b, JSValue::Number(n) => *n != 0.0 && !n.is_nan(), JSValue::String(s) => !s.is_empty(), _ => true }
}

impl Default for Interpreter {
    fn default() -> Self { Self::new() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::JSRuntime;

    fn eval(src: &str) -> String {
        let mut rt = JSRuntime::new(); rt.init().unwrap(); rt.evaluate(src).unwrap()
    }

    #[test] fn test_number() { assert_eq!(eval("42"), "42"); }
    #[test] fn test_string() { assert_eq!(eval("'hello'"), "hello"); }
    #[test] fn test_add() { assert_eq!(eval("1 + 2"), "3"); }
    #[test] fn test_sub() { assert_eq!(eval("5 - 3"), "2"); }
    #[test] fn test_mul() { assert_eq!(eval("4 * 3"), "12"); }
    #[test] fn test_div() { assert_eq!(eval("10 / 2"), "5"); }
    #[test] fn test_comparison() { assert_eq!(eval("5 > 3"), "true"); }
    #[test] fn test_equality() { assert_eq!(eval("1 === 1"), "true"); }
    #[test] fn test_neq() { assert_eq!(eval("1 !== 2"), "true"); }
    #[test] fn test_logical_and() { assert_eq!(eval("true && false"), "false"); }
    #[test] fn test_logical_or() { assert_eq!(eval("true || false"), "true"); }
    #[test] fn test_not() { assert_eq!(eval("!true"), "false"); }
    #[test] fn test_typeof() { assert_eq!(eval("typeof 42"), "number"); }
    #[test] fn test_var_decl() { assert_eq!(eval("let x = 10; x"), "10"); }
    #[test] fn test_assignment() { assert_eq!(eval("let x = 1; x = 5; x"), "5"); }
    #[test] fn test_if_true() { assert_eq!(eval("let r = 0; if (true) { r = 1; } r"), "1"); }
    #[test] fn test_if_false() { assert_eq!(eval("let r = 0; if (false) { r = 1; } r"), "0"); }
    #[test] fn test_while_loop() { assert_eq!(eval("let i = 0; while (i < 3) { i = i + 1; } i"), "3"); }
    #[test] fn test_object() { assert_eq!(eval("let o = {a: 1}; o.a"), "1"); }
    #[test] fn test_array() { assert!(eval("[1,2,3]").contains("1")); }
    #[test] fn test_string_concat() { assert_eq!(eval("'hello ' + 'world'"), "hello world"); }
}
