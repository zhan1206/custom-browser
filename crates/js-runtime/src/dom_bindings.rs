// DOM Bindings - Connect JS engine to browser DOM

use crate::JSRuntime;
use crate::JSValue;

pub struct DOMBindings;

impl DOMBindings {
    pub fn new() -> Self { DOMBindings }

    pub fn register_all(runtime: &mut JSRuntime) {
        // Console
        runtime.register_global("console".into(), JSValue::Object(
            std::collections::HashMap::from([
                ("log".into(), JSValue::String("[native]".into())),
                ("warn".into(), JSValue::String("[native]".into())),
                ("error".into(), JSValue::String("[native]".into())),
            ])
        ));

        // Document (basic)
        runtime.register_global("document".into(), JSValue::Object(
            std::collections::HashMap::from([
                ("title".into(), JSValue::String("".into())),
                ("body".into(), JSValue::Object(std::collections::HashMap::new())),
            ])
        ));

        // Window properties
        runtime.register_global("innerWidth".into(), JSValue::Number(1920.0));
        runtime.register_global("innerHeight".into(), JSValue::Number(1080.0));
    }
}

impl Default for DOMBindings {
    fn default() -> Self { Self::new() }
}
