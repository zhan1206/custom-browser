// JavaScript Runtime - Embedded JS engine with built-in interpreter
//
// Supports: basic expressions, arithmetic, string operations, object literals
// Architecture: AST → Bytecode → Interpreter (with built-in fallback)
// QuickJS FFI integration point for production use

pub mod engine;
pub mod dom_bindings;
pub mod console;
pub mod ast;
pub mod bytecode;
pub mod gc;

use std::collections::HashMap;

/// JS value types
#[derive(Debug, Clone, PartialEq)]
pub enum JSValue {
    Undefined,
    Null,
    Boolean(bool),
    Number(f64),
    String(String),
    Object(HashMap<String, JSValue>),
    Array(Vec<JSValue>),
}

impl JSValue {
    pub fn type_name(&self) -> &str {
        match self { JSValue::Undefined => "undefined", JSValue::Null => "null",
            JSValue::Boolean(_) => "boolean", JSValue::Number(_) => "number",
            JSValue::String(_) => "string", JSValue::Object(_) => "object",
            JSValue::Array(_) => "array", }
    }

    pub fn to_string(&self) -> String {
        match self { JSValue::Undefined => "undefined".into(), JSValue::Null => "null".into(),
            JSValue::Boolean(b) => b.to_string(), JSValue::Number(n) => n.to_string(),
            JSValue::String(s) => s.clone(), JSValue::Object(_) => "[object Object]".into(),
            JSValue::Array(arr) => format!("[{}]", arr.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(", ")), }
    }
}

/// JS Runtime with built-in interpreter
pub struct JSRuntime {
    initialized: bool,
    interpreter: bytecode::Interpreter,
    global_scope: HashMap<String, JSValue>,
}

impl JSRuntime {
    pub fn new() -> Self {
        JSRuntime { initialized: false, interpreter: bytecode::Interpreter::new(), global_scope: HashMap::new() }
    }

    pub fn init(&mut self) -> Result<(), String> {
        self.register_builtins();
        self.initialized = true;
        Ok(())
    }

    /// Evaluate JavaScript expression through AST → Bytecode → Interpreter
    pub fn evaluate(&mut self, script: &str) -> Result<String, String> {
        if !self.initialized { return Err("JS Runtime not initialized".into()); }

        // Parse
        let ast = ast::Parser::new().parse(script)
            .map_err(|e| format!("Parse error: {}", e))?;

        // Compile
        let bytecode = self.interpreter.compile(&ast)
            .map_err(|e| format!("Compile error: {}", e))?;

        // Execute
        let result = self.interpreter.execute(&bytecode, &mut self.global_scope)
            .map_err(|e| format!("Runtime error: {}", e))?;

        Ok(result.to_string())
    }

    pub fn register_global(&mut self, name: &str, value: JSValue) {
        self.global_scope.insert(name.to_string(), value);
    }

    fn register_builtins(&mut self) {
        self.global_scope.insert("undefined".into(), JSValue::Undefined);
        self.global_scope.insert("NaN".into(), JSValue::Number(f64::NAN));
        self.global_scope.insert("Infinity".into(), JSValue::Number(f64::INFINITY));
        // console is registered via dom_bindings
    }
}

impl Default for JSRuntime {
    fn default() -> Self { Self::new() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_evaluate_number() {
        let mut rt = JSRuntime::new();
        rt.init().unwrap();
        assert_eq!(rt.evaluate("42").unwrap(), "42");
    }

    #[test]
    fn test_evaluate_string() {
        let mut rt = JSRuntime::new();
        rt.init().unwrap();
        assert_eq!(rt.evaluate("'hello'").unwrap(), "hello");
    }

    #[test]
    fn test_evaluate_arithmetic() {
        let mut rt = JSRuntime::new();
        rt.init().unwrap();
        let result = rt.evaluate("1 + 2").unwrap();
        assert!(result.contains("3"));
    }
}
