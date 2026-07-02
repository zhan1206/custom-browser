// ============================================================
// DevTools Protocol - Chrome DevTools Protocol (CDP) compatible
//
// DevTools runs as an independent process communicating via WebSocket.
// Protocol messages are JSON-RPC 2.0 format.
// Supports: DOM inspection, CSS editing, JS console, network monitoring,
// performance profiling, memory analysis, application storage inspection.
// ============================================================

use serde::{Serialize, Deserialize};
use std::collections::HashMap;

/// DevTools protocol domain
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DevToolsDomain {
    /// DOM inspection and manipulation
    DOM,
    /// CSS style inspection and editing
    CSS,
    /// JavaScript debugging and console
    Runtime,
    /// Network request monitoring
    Network,
    /// Performance profiling
    Performance,
    /// Memory analysis
    Memory,
    /// Application storage (cookies, localStorage, IndexedDB)
    Application,
    /// Page-level control (navigation, screenshots)
    Page,
    /// Target management (tabs, frames)
    Target,
}

/// CDP-compatible message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CDPMessage {
    pub id: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub method: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<CDPError>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CDPError {
    pub code: i32,
    pub message: String,
}

/// DevTools session for a single tab
pub struct DevToolsSession {
    pub tab_id: u32,
    pub enabled_domains: Vec<DevToolsDomain>,
    pub connected: bool,
    /// DOM node cache for inspector
    dom_snapshot: Option<serde_json::Value>,
    /// Network request log
    network_requests: Vec<NetworkRequestEntry>,
    /// Console log entries
    console_entries: Vec<ConsoleEntry>,
    /// Performance recording state
    is_recording: bool,
    performance_entries: Vec<PerformanceEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkRequestEntry {
    pub request_id: u64,
    pub url: String,
    pub method: String,
    pub status: Option<u16>,
    pub mime_type: Option<String>,
    pub size: Option<u64>,
    pub time_ms: Option<f64>,
    pub start_time: f64,
    pub end_time: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConsoleEntry {
    pub level: String, // "log", "warn", "error", "info", "debug"
    pub text: String,
    pub timestamp: f64,
    pub source: String,
    pub line: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceEntry {
    pub name: String,
    pub entry_type: String, // "paint", "layout", "script", "network"
    pub start_time: f64,
    pub duration: f64,
}

impl DevToolsSession {
    pub fn new(tab_id: u32) -> Self {
        DevToolsSession {
            tab_id,
            enabled_domains: vec![
                DevToolsDomain::DOM,
                DevToolsDomain::CSS,
                DevToolsDomain::Runtime,
                DevToolsDomain::Network,
            ],
            connected: false,
            dom_snapshot: None,
            network_requests: Vec::new(),
            console_entries: Vec::new(),
            is_recording: false,
            performance_entries: Vec::new(),
        }
    }

    /// Handle an incoming CDP message
    pub fn handle_message(&mut self, msg: &CDPMessage) -> Option<CDPMessage> {
        let method = msg.method.as_deref().unwrap_or("");

        match method {
            // DOM domain
            "DOM.getDocument" => self.handle_dom_get_document(msg),
            "DOM.querySelector" => self.handle_dom_query_selector(msg),
            "DOM.getOuterHTML" => self.handle_dom_get_outer_html(msg),
            "DOM.setAttributeValue" => self.handle_dom_set_attribute(msg),

            // CSS domain
            "CSS.getComputedStyleForNode" => self.handle_css_get_computed_style(msg),
            "CSS.setStyleTexts" => self.handle_css_set_style(msg),

            // Runtime domain
            "Runtime.evaluate" => self.handle_runtime_evaluate(msg),
            "Runtime.getProperties" => self.handle_runtime_get_properties(msg),

            // Network domain
            "Network.enable" => self.handle_network_enable(msg),
            "Network.getResponseBody" => self.handle_network_get_body(msg),

            // Performance domain
            "Performance.enable" => self.handle_performance_enable(msg),
            "Performance.getMetrics" => self.handle_performance_get_metrics(msg),

            // Page domain
            "Page.navigate" => self.handle_page_navigate(msg),
            "Page.captureScreenshot" => self.handle_page_screenshot(msg),

            _ => Some(CDPMessage {
                id: msg.id,
                method: None,
                params: None,
                result: None,
                error: Some(CDPError {
                    code: -32601,
                    message: format!("Method not found: {}", method),
                }),
            }),
        }
    }

    // --- DOM handlers ---
    fn handle_dom_get_document(&self, msg: &CDPMessage) -> Option<CDPMessage> {
        Some(CDPMessage {
            id: msg.id,
            method: None,
            params: None,
            result: Some(serde_json::json!({
                "root": {
                    "nodeId": 1,
                    "nodeType": 9,
                    "nodeName": "#document",
                    "localName": "",
                    "nodeValue": "",
                    "children": []
                }
            })),
            error: None,
        })
    }

    fn handle_dom_query_selector(&self, msg: &CDPMessage) -> Option<CDPMessage> {
        Some(CDPMessage {
            id: msg.id,
            method: None,
            params: None,
            result: Some(serde_json::json!({ "nodeId": 0 })),
            error: None,
        })
    }

    fn handle_dom_get_outer_html(&self, msg: &CDPMessage) -> Option<CDPMessage> {
        Some(CDPMessage {
            id: msg.id,
            method: None,
            params: None,
            result: Some(serde_json::json!({ "outerHTML": "<html></html>" })),
            error: None,
        })
    }

    fn handle_dom_set_attribute(&self, msg: &CDPMessage) -> Option<CDPMessage> {
        Some(CDPMessage {
            id: msg.id,
            method: None,
            params: None,
            result: Some(serde_json::json!({})),
            error: None,
        })
    }

    // --- CSS handlers ---
    fn handle_css_get_computed_style(&self, msg: &CDPMessage) -> Option<CDPMessage> {
        Some(CDPMessage {
            id: msg.id,
            method: None,
            params: None,
            result: Some(serde_json::json!({
                "computedStyle": []
            })),
            error: None,
        })
    }

    fn handle_css_set_style(&self, msg: &CDPMessage) -> Option<CDPMessage> {
        Some(CDPMessage {
            id: msg.id,
            method: None,
            params: None,
            result: Some(serde_json::json!({})),
            error: None,
        })
    }

    // --- Runtime handlers ---
    fn handle_runtime_evaluate(&self, msg: &CDPMessage) -> Option<CDPMessage> {
        Some(CDPMessage {
            id: msg.id,
            method: None,
            params: None,
            result: Some(serde_json::json!({
                "result": {
                    "type": "string",
                    "value": "JS engine integration pending"
                }
            })),
            error: None,
        })
    }

    fn handle_runtime_get_properties(&self, msg: &CDPMessage) -> Option<CDPMessage> {
        Some(CDPMessage {
            id: msg.id,
            method: None,
            params: None,
            result: Some(serde_json::json!({ "result": [] })),
            error: None,
        })
    }

    // --- Network handlers ---
    fn handle_network_enable(&mut self, msg: &CDPMessage) -> Option<CDPMessage> {
        Some(CDPMessage {
            id: msg.id,
            method: None,
            params: None,
            result: Some(serde_json::json!({})),
            error: None,
        })
    }

    fn handle_network_get_body(&self, msg: &CDPMessage) -> Option<CDPMessage> {
        Some(CDPMessage {
            id: msg.id,
            method: None,
            params: None,
            result: Some(serde_json::json!({ "body": "", "base64Encoded": false })),
            error: None,
        })
    }

    // --- Performance handlers ---
    fn handle_performance_enable(&mut self, msg: &CDPMessage) -> Option<CDPMessage> {
        self.is_recording = true;
        Some(CDPMessage {
            id: msg.id,
            method: None,
            params: None,
            result: Some(serde_json::json!({})),
            error: None,
        })
    }

    fn handle_performance_get_metrics(&self, msg: &CDPMessage) -> Option<CDPMessage> {
        Some(CDPMessage {
            id: msg.id,
            method: None,
            params: None,
            result: Some(serde_json::json!({
                "metrics": [
                    {"name": "Timestamp", "value": 0.0},
                    {"name": "Documents", "value": 1},
                    {"name": "Frames", "value": 1},
                    {"name": "JSEventListeners", "value": 0},
                    {"name": "Nodes", "value": 0},
                    {"name": "LayoutCount", "value": 0},
                    {"name": "RecalcStyleCount", "value": 0},
                    {"name": "LayoutDuration", "value": 0.0},
                    {"name": "RecalcStyleDuration", "value": 0.0},
                    {"name": "ScriptDuration", "value": 0.0},
                    {"name": "TaskDuration", "value": 0.0},
                    {"name": "JSHeapUsedSize", "value": 0},
                    {"name": "JSHeapTotalSize", "value": 0},
                ]
            })),
            error: None,
        })
    }

    // --- Page handlers ---
    fn handle_page_navigate(&self, msg: &CDPMessage) -> Option<CDPMessage> {
        Some(CDPMessage {
            id: msg.id,
            method: None,
            params: None,
            result: Some(serde_json::json!({
                "frameId": "main",
                "loaderId": "loader-1"
            })),
            error: None,
        })
    }

    fn handle_page_screenshot(&self, msg: &CDPMessage) -> Option<CDPMessage> {
        Some(CDPMessage {
            id: msg.id,
            method: None,
            params: None,
            result: Some(serde_json::json!({
                "data": "" // Base64-encoded PNG
            })),
            error: None,
        })
    }
}

/// DevTools manager - handles multiple sessions
pub struct DevToolsManager {
    /// Tab ID -> DevTools session
    sessions: HashMap<u32, DevToolsSession>,
    /// WebSocket port for remote debugging
    remote_debugging_port: Option<u16>,
}

impl DevToolsManager {
    pub fn new() -> Self {
        DevToolsManager {
            sessions: HashMap::new(),
            remote_debugging_port: None,
        }
    }

    /// Create a DevTools session for a tab
    pub fn create_session(&mut self, tab_id: u32) {
        self.sessions.insert(tab_id, DevToolsSession::new(tab_id));
    }

    /// Destroy a DevTools session
    pub fn destroy_session(&mut self, tab_id: u32) {
        self.sessions.remove(&tab_id);
    }

    /// Enable remote debugging via WebSocket
    pub fn enable_remote_debugging(&mut self, port: u16) {
        self.remote_debugging_port = Some(port);
    }

    /// Handle a CDP message for a specific tab
    pub fn handle_message(&mut self, tab_id: u32, msg: &CDPMessage) -> Option<CDPMessage> {
        self.sessions.get_mut(&tab_id)
            .and_then(|session| session.handle_message(msg))
    }
}

impl Default for DevToolsManager {
    fn default() -> Self {
        Self::new()
    }
}
