// ============================================================
// JavaScript Runtime - Layered Architecture
//
// Parser (AST) → Interpreter (Bytecode/Ignition) → JIT Compiler (TurboFan)
// Garbage Collector: Generational (Scavenge + Mark-Sweep-Compact)
// Hidden Classes + Inline Caching for property access optimization
// ============================================================

pub mod engine;
pub mod dom_bindings;
pub mod console;
pub mod gc;
pub mod ast;
pub mod bytecode;
pub mod jit;
pub mod hidden_class;

/// JS value types
#[derive(Debug, Clone, PartialEq)]
pub enum JSValue {
    Undefined,
    Null,
    Boolean(bool),
    Number(f64),
    String(String),
    Object(JSObject),
    Array(Vec<JSValue>),
    Function(JSFunction),
    Symbol(String),
}

/// JS object with hidden class optimization
#[derive(Debug, Clone)]
pub struct JSObject {
    /// Hidden class reference for fast property access
    pub hidden_class: hidden_class::HiddenClassId,
    /// Property storage (array-backed for fast access)
    pub properties: Vec<JSValue>,
    /// Named property map (fallback for non-inline properties)
    pub named_properties: std::collections::HashMap<String, JSValue>,
}

/// JS function
#[derive(Debug, Clone)]
pub struct JSFunction {
    pub name: String,
    pub bytecode: Vec<u8>,
    pub param_count: usize,
}

/// JS Runtime with layered execution pipeline
pub struct JSRuntime {
    initialized: bool,
    /// Parser: JS source → AST
    parser: ast::Parser,
    /// Interpreter: AST → Bytecode execution
    interpreter: bytecode::Interpreter,
    /// JIT compiler: Hot bytecode → Native code
    jit_compiler: jit::JITCompiler,
    /// Garbage collector: Generational GC
    gc: gc::GarbageCollector,
    /// Global scope
    global_scope: std::collections::HashMap<String, JSValue>,
    /// Execution statistics
    total_executions: u64,
    total_jit_compilations: u64,
}

impl JSRuntime {
    pub fn new() -> Self {
        JSRuntime {
            initialized: false,
            parser: ast::Parser::new(),
            interpreter: bytecode::Interpreter::new(),
            jit_compiler: jit::JITCompiler::new(),
            gc: gc::GarbageCollector::new(),
            global_scope: std::collections::HashMap::new(),
            total_executions: 0,
            total_jit_compilations: 0,
        }
    }

    /// Initialize the JS runtime (parser + interpreter + GC)
    pub fn init(&mut self) -> Result<(), String> {
        // Initialize GC
        self.gc.init();

        // Register built-in globals
        self.register_builtins();

        self.initialized = true;
        Ok(())
    }

    /// Evaluate JavaScript code through the full pipeline:
    /// Parse → Compile to Bytecode → Interpret (with JIT for hot paths)
    pub fn evaluate(&mut self, script: &str) -> Result<String, String> {
        if !self.initialized {
            return Err("JS Runtime not initialized".to_string());
        }

        self.total_executions += 1;

        // Phase 1: Parse JS source into AST
        let ast = self.parser.parse(script)
            .map_err(|e| format!("Parse error: {}", e))?;

        // Phase 2: Compile AST to bytecode
        let bytecode = self.interpreter.compile(&ast)
            .map_err(|e| format!("Compile error: {}", e))?;

        // Phase 3: Execute bytecode
        // If this code has been executed many times, trigger JIT
        let execution_count = self.interpreter.execution_count(&bytecode);
        if execution_count > 100 {
            // Hot code path: JIT compile
            self.total_jit_compilations += 1;
            // TODO: JIT compile bytecode to native code
        }

        // Phase 4: Execute via interpreter
        let result = self.interpreter.execute(&bytecode, &mut self.global_scope)
            .map_err(|e| format!("Runtime error: {}", e))?;

        // Phase 5: Trigger GC if needed
        self.gc.maybe_collect();

        Ok(self.value_to_string(&result))
    }

    /// Register a global object (window, document, console, etc.)
    pub fn register_global(&mut self, name: &str, value: JSValue) {
        self.global_scope.insert(name.to_string(), value);
    }

    /// Get garbage collection statistics
    pub fn gc_stats(&self) -> gc::GCStats {
        self.gc.stats()
    }

    /// Force garbage collection
    pub fn force_gc(&mut self) {
        self.gc.collect();
    }

    /// Get execution statistics
    pub fn execution_stats(&self) -> ExecutionStats {
        ExecutionStats {
            total_executions: self.total_executions,
            total_jit_compilations: self.total_jit_compilations,
            gc_cycles: self.gc.cycle_count(),
            heap_size: self.gc.heap_size(),
        }
    }

    fn register_builtins(&mut self) {
        // Register console object
        let mut console_obj = JSObject {
            hidden_class: 0,
            properties: Vec::new(),
            named_properties: std::collections::HashMap::new(),
        };
        // console.log, console.warn, console.error would be native functions
        self.global_scope.insert("console".to_string(), JSValue::Object(console_obj));
        self.global_scope.insert("undefined".to_string(), JSValue::Undefined);
        self.global_scope.insert("NaN".to_string(), JSValue::Number(f64::NAN));
        self.global_scope.insert("Infinity".to_string(), JSValue::Number(f64::INFINITY));
    }

    fn value_to_string(&self, value: &JSValue) -> String {
        match value {
            JSValue::Undefined => "undefined".to_string(),
            JSValue::Null => "null".to_string(),
            JSValue::Boolean(b) => b.to_string(),
            JSValue::Number(n) => n.to_string(),
            JSValue::String(s) => s.clone(),
            JSValue::Object(_) => "[object Object]".to_string(),
            JSValue::Array(_) => "[object Array]".to_string(),
            JSValue::Function(_) => "[object Function]".to_string(),
            JSValue::Symbol(s) => format!("Symbol({})", s),
        }
    }
}

/// Execution statistics for monitoring
#[derive(Debug, Clone)]
pub struct ExecutionStats {
    pub total_executions: u64,
    pub total_jit_compilations: u64,
    pub gc_cycles: u64,
    pub heap_size: usize,
}

impl Default for JSRuntime {
    fn default() -> Self {
        Self::new()
    }
}
