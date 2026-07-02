// ============================================================
// JS Engine Integration - QuickJS / V8 FFI wrapper
//
// Abstract engine interface allowing swap between:
// - QuickJS (lightweight, easy embedding)
// - V8 (high performance)
// - SpiderMonkey (Mozilla)
// ============================================================

/// JS engine trait - abstract interface for any JS engine
pub trait JSEngine {
    fn init(&mut self) -> Result<(), String>;
    fn eval(&mut self, script: &str) -> Result<String, String>;
    fn register_function(&mut self, name: &str, func: Box<dyn Fn(Vec<String>) -> String>);
    fn set_global(&mut self, name: &str, value: &str);
    fn get_global(&self, name: &str) -> Option<String>;
    fn gc(&mut self);
    fn shutdown(&mut self);
}

/// QuickJS engine wrapper (lightweight, pure C implementation)
pub struct QuickJSEngine {
    initialized: bool,
    /// Would hold QuickJS runtime context via FFI
    // runtime: *mut quickjs_sys::JSRuntime,
    // context: *mut quickjs_sys::JSContext,
}

impl QuickJSEngine {
    pub fn new() -> Self {
        QuickJSEngine {
            initialized: false,
        }
    }

    /// Get engine name and version
    pub fn version() -> &'static str {
        "QuickJS 2024-01-13 (pending integration)"
    }
}

impl JSEngine for QuickJSEngine {
    fn init(&mut self) -> Result<(), String> {
        // TODO: Initialize QuickJS runtime via FFI
        // let rt = unsafe { quickjs_sys::JS_NewRuntime() };
        // let ctx = unsafe { quickjs_sys::JS_NewContext(rt) };
        self.initialized = true;
        Ok(())
    }

    fn eval(&mut self, script: &str) -> Result<String, String> {
        if !self.initialized {
            return Err("QuickJS engine not initialized".to_string());
        }
        // TODO: Execute JS via QuickJS FFI
        // let result = unsafe { quickjs_sys::JS_Eval(self.context, script) };
        Err(format!("QuickJS integration pending. Script was: {}...", &script[..script.len().min(50)]))
    }

    fn register_function(&mut self, _name: &str, _func: Box<dyn Fn(Vec<String>) -> String>) {
        // TODO: Register native function in QuickJS context
    }

    fn set_global(&mut self, _name: &str, _value: &str) {
        // TODO: Set global variable in QuickJS context
    }

    fn get_global(&self, _name: &str) -> Option<String> {
        None // TODO
    }

    fn gc(&mut self) {
        // TODO: Trigger QuickJS garbage collection
    }

    fn shutdown(&mut self) {
        self.initialized = false;
    }
}

/// Engine factory - creates the appropriate engine for the platform
pub struct EngineFactory;

impl EngineFactory {
    /// Create the best available JS engine
    pub fn create() -> Box<dyn JSEngine> {
        // For now, always use QuickJS
        Box::new(QuickJSEngine::new())
    }

    /// Create a specific engine by name
    pub fn create_by_name(name: &str) -> Option<Box<dyn JSEngine>> {
        match name {
            "quickjs" => Some(Box::new(QuickJSEngine::new())),
            // "v8" => Some(Box::new(V8Engine::new())),  // Future
            _ => None,
        }
    }
}
