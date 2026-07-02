// ============================================================
// DOM Bindings - Connect JS engine to browser DOM
//
// Exposes Web APIs to JavaScript:
// - window: global scope, timers, navigation
// - document: DOM manipulation, query selectors
// - console: logging
// - fetch / XMLHttpRequest: networking
// - localStorage / sessionStorage: client-side storage
// - setTimeout / setInterval: timers
// - Event handling: addEventListener, dispatchEvent
// ============================================================

use crate::{JSRuntime, JSValue, JSObject, JSFunction};

/// DOM API bindings for JavaScript
pub struct DOMBindings {
    registered: bool,
}

impl DOMBindings {
    pub fn new() -> Self {
        DOMBindings { registered: false }
    }

    /// Register all DOM APIs in the JS runtime
    pub fn register_all(&mut self, runtime: &mut JSRuntime) {
        // Window object
        self.register_window(runtime);

        // Document object
        self.register_document(runtime);

        // Console object
        self.register_console(runtime);

        // Timers
        self.register_timers(runtime);

        // Storage
        self.register_storage(runtime);

        // Network
        self.register_network(runtime);

        self.registered = true;
    }

    fn register_window(&mut self, runtime: &mut JSRuntime) {
        // window is the global object itself
        // Properties: innerWidth, innerHeight, location, history, navigator
        runtime.register_global("innerWidth", JSValue::Number(1920.0));
        runtime.register_global("innerHeight", JSValue::Number(1080.0));
        runtime.register_global("devicePixelRatio", JSValue::Number(1.0));
    }

    fn register_document(&mut self, runtime: &mut JSRuntime) {
        let mut document = JSObject {
            hidden_class: 0,
            properties: Vec::new(),
            named_properties: std::collections::HashMap::new(),
        };
        // document properties would be populated here
        runtime.register_global("document", JSValue::Object(document));
    }

    fn register_console(&mut self, runtime: &mut JSRuntime) {
        let console = JSObject {
            hidden_class: 0,
            properties: Vec::new(),
            named_properties: {
                let mut m = std::collections::HashMap::new();
                m.insert("log".to_string(), JSValue::String("[native function: console.log]".to_string()));
                m.insert("warn".to_string(), JSValue::String("[native function: console.warn]".to_string()));
                m.insert("error".to_string(), JSValue::String("[native function: console.error]".to_string()));
                m.insert("info".to_string(), JSValue::String("[native function: console.info]".to_string()));
                m.insert("debug".to_string(), JSValue::String("[native function: console.debug]".to_string()));
                m.insert("table".to_string(), JSValue::String("[native function: console.table]".to_string()));
                m.insert("time".to_string(), JSValue::String("[native function: console.time]".to_string()));
                m.insert("timeEnd".to_string(), JSValue::String("[native function: console.timeEnd]".to_string()));
                m
            },
        };
        runtime.register_global("console", JSValue::Object(console));
    }

    fn register_timers(&mut self, runtime: &mut JSRuntime) {
        // setTimeout and setInterval are native functions
        runtime.register_global("setTimeout", JSValue::String("[native function: setTimeout]".to_string()));
        runtime.register_global("setInterval", JSValue::String("[native function: setInterval]".to_string()));
        runtime.register_global("clearTimeout", JSValue::String("[native function: clearTimeout]".to_string()));
        runtime.register_global("clearInterval", JSValue::String("[native function: clearInterval]".to_string()));
        runtime.register_global("requestAnimationFrame", JSValue::String("[native function: requestAnimationFrame]".to_string()));
    }

    fn register_storage(&mut self, runtime: &mut JSRuntime) {
        let localStorage = JSObject {
            hidden_class: 0,
            properties: Vec::new(),
            named_properties: {
                let mut m = std::collections::HashMap::new();
                m.insert("getItem".to_string(), JSValue::String("[native function]".to_string()));
                m.insert("setItem".to_string(), JSValue::String("[native function]".to_string()));
                m.insert("removeItem".to_string(), JSValue::String("[native function]".to_string()));
                m.insert("clear".to_string(), JSValue::String("[native function]".to_string()));
                m.insert("length".to_string(), JSValue::Number(0.0));
                m
            },
        };
        runtime.register_global("localStorage", JSValue::Object(localStorage.clone()));
        runtime.register_global("sessionStorage", JSValue::Object(localStorage));
    }

    fn register_network(&mut self, runtime: &mut JSRuntime) {
        // fetch API
        runtime.register_global("fetch", JSValue::String("[native function: fetch]".to_string()));

        // XMLHttpRequest constructor
        let xhr = JSObject {
            hidden_class: 0,
            properties: Vec::new(),
            named_properties: {
                let mut m = std::collections::HashMap::new();
                m.insert("open".to_string(), JSValue::String("[native function]".to_string()));
                m.insert("send".to_string(), JSValue::String("[native function]".to_string()));
                m.insert("setRequestHeader".to_string(), JSValue::String("[native function]".to_string()));
                m.insert("abort".to_string(), JSValue::String("[native function]".to_string()));
                m
            },
        };
        runtime.register_global("XMLHttpRequest", JSValue::Object(xhr));
    }
}

impl Default for DOMBindings {
    fn default() -> Self {
        Self::new()
    }
}
