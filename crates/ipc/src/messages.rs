// IPC Message Protocol - Complete message catalog with validation

use serde::{Serialize, Deserialize};
use std::collections::HashMap;

/// All IPC messages between browser processes.
/// Uses tagged enum serialization: {"type": "...", "data": {...}}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum IPCMessage {
    // ============================================================
    // Navigation & Loading
    // ============================================================
    NavigateTo { tab_id: u32, url: String },
    NavigationComplete { tab_id: u32, url: String, status_code: u16 },
    NavigationFailed { tab_id: u32, url: String, error: String },
    TitleUpdated { tab_id: u32, title: String },
    FaviconUpdated { tab_id: u32, url: String },
    LoadProgress { tab_id: u32, progress: f32 }, // 0.0 - 1.0

    // ============================================================
    // Rendering
    // ============================================================
    RenderHTML { tab_id: u32, html: String, base_url: String },
    RenderReady { tab_id: u32 },
    PaintRect { tab_id: u32, x: i32, y: i32, width: u32, height: u32, bitmap_data: Vec<u8> },
    InvalidateRegion { tab_id: u32, x: u32, y: u32, width: u32, height: u32 },

    // ============================================================
    // Tab Management
    // ============================================================
    CreateTab { url: String, background: Option<bool> },
    CloseTab { tab_id: u32 },
    TabCreated { tab_id: u32, renderer_pid: u32 },
    TabClosed { tab_id: u32 },
    SwitchToTab { tab_id: u32 },
    DuplicateTab { tab_id: u32 },
    ReopenClosedTab,

    // ============================================================
    // Zoom & View
    // ============================================================
    SetZoom { tab_id: u32, zoom_percent: u32 },
    ToggleFullscreen { tab_id: u32 },

    // ============================================================
    // Network Requests
    // ============================================================
    FetchRequest { request_id: u64, url: String, method: String, headers: HashMap<String, String>, body: Option<Vec<u8>> },
    FetchResponse { request_id: u64, status_code: u16, headers: HashMap<String, String>, body: Vec<u8> },
    FetchError { request_id: u64, error: String },

    // ============================================================
    // Downloads
    // ============================================================
    DownloadStart { download_id: u64, url: String, file_path: String, total_size: Option<u64> },
    DownloadProgress { download_id: u64, bytes_received: u64, total_bytes: Option<u64>, speed_bps: u64 },
    DownloadPause { download_id: u64 },
    DownloadResume { download_id: u64 },
    DownloadCancel { download_id: u64 },
    DownloadComplete { download_id: u64, file_path: String },
    DownloadFailed { download_id: u64, error: String },
    DownloadQuery { download_id: u64 },
    DownloadState { download_id: u64, state: String, url: String, file_path: String, bytes_received: u64, total_bytes: Option<u64>, speed_bps: u64 },

    // ============================================================
    // JavaScript
    // ============================================================
    ExecuteScript { tab_id: u32, script: String },
    ScriptResult { tab_id: u32, result: String },
    ScriptError { tab_id: u32, error: String },

    // ============================================================
    // User Input
    // ============================================================
    MouseEvent { tab_id: u32, event_type: String, x: i32, y: i32, button: u8, modifiers: u32 },
    KeyboardEvent { tab_id: u32, event_type: String, key: String, code: String, modifiers: u32 },
    ScrollEvent { tab_id: u32, delta_x: f64, delta_y: f64 },

    // ============================================================
    // Find in Page
    // ============================================================
    FindInPage { tab_id: u32, query: String, case_sensitive: bool, whole_word: bool },
    FindNext { tab_id: u32 },
    FindPrevious { tab_id: u32 },
    FindClose { tab_id: u32 },
    FindResult { tab_id: u32, total_matches: usize, current_match: usize },

    // ============================================================
    // Printing
    // ============================================================
    PrintPage { tab_id: u32 },
    PrintToPDF { tab_id: u32, output_path: String },

    // ============================================================
    // Security
    // ============================================================
    HSTSUpdate { host: String, max_age: u64, include_subdomains: bool },
    CSPViolation { tab_id: u32, blocked_uri: String, violated_directive: String, source_file: String },
    TrackerBlocked { tab_id: u32, tracker_url: String, category: String },
    CertificateError { tab_id: u32, host: String, error_message: String, user_accepted: Option<bool> },
    PermissionRequest { tab_id: u32, permission: String, origin: String },

    // ============================================================
    // Process Lifecycle
    // ============================================================
    Ping,
    Pong,
    RendererCrashed { tab_id: u32 },
    MemoryPressure { level: String }, // "warning", "critical"
    Shutdown,
    ShutdownAck,

    // ============================================================
    // Session Management
    // ============================================================
    SaveSession,
    RestoreSession,
    SessionRestored { tab_count: usize, active_tab: usize },
    ClearBrowsingData { data_types: Vec<String>, time_range: Option<String> },

    // ============================================================
    // DevTools
    // ============================================================
    DevToolsConnect { tab_id: u32 },
    DevToolsDisconnect { tab_id: u32 },
    DevToolsMessage { tab_id: u32, message: String },
}

impl IPCMessage {
    /// Validate message content before sending
    pub fn validate(&self) -> bool {
        match self {
            IPCMessage::NavigateTo { url, .. } => !url.is_empty() && url.len() < 8192,
            IPCMessage::RenderHTML { html, .. } => !html.is_empty(),
            IPCMessage::ExecuteScript { script, .. } => !script.is_empty() && script.len() < 1_000_000,
            IPCMessage::FetchRequest { url, .. } => !url.is_empty() && url.len() < 8192,
            IPCMessage::DownloadStart { url, file_path, .. } => {
                !url.is_empty() && !file_path.is_empty()
            }
            IPCMessage::FindInPage { query, .. } => !query.is_empty(),
            IPCMessage::KeyboardEvent { key, .. } => !key.is_empty(),
            _ => true, // Most messages don't need validation
        }
    }

    /// Get the tab_id if this message is associated with a tab
    pub fn tab_id(&self) -> Option<u32> {
        match self {
            IPCMessage::NavigateTo { tab_id, .. }
            | IPCMessage::NavigationComplete { tab_id, .. }
            | IPCMessage::NavigationFailed { tab_id, .. }
            | IPCMessage::TitleUpdated { tab_id, .. }
            | IPCMessage::FaviconUpdated { tab_id, .. }
            | IPCMessage::LoadProgress { tab_id, .. }
            | IPCMessage::RenderHTML { tab_id, .. }
            | IPCMessage::RenderReady { tab_id }
            | IPCMessage::PaintRect { tab_id, .. }
            | IPCMessage::InvalidateRegion { tab_id, .. }
            | IPCMessage::CloseTab { tab_id }
            | IPCMessage::TabCreated { tab_id, .. }
            | IPCMessage::TabClosed { tab_id }
            | IPCMessage::SwitchToTab { tab_id }
            | IPCMessage::DuplicateTab { tab_id }
            | IPCMessage::SetZoom { tab_id, .. }
            | IPCMessage::ToggleFullscreen { tab_id }
            | IPCMessage::ExecuteScript { tab_id, .. }
            | IPCMessage::ScriptResult { tab_id, .. }
            | IPCMessage::ScriptError { tab_id, .. }
            | IPCMessage::MouseEvent { tab_id, .. }
            | IPCMessage::KeyboardEvent { tab_id, .. }
            | IPCMessage::ScrollEvent { tab_id, .. }
            | IPCMessage::FindInPage { tab_id, .. }
            | IPCMessage::FindNext { tab_id }
            | IPCMessage::FindPrevious { tab_id }
            | IPCMessage::FindClose { tab_id }
            | IPCMessage::FindResult { tab_id, .. }
            | IPCMessage::PrintPage { tab_id }
            | IPCMessage::PrintToPDF { tab_id, .. }
            | IPCMessage::CSPViolation { tab_id, .. }
            | IPCMessage::TrackerBlocked { tab_id, .. }
            | IPCMessage::CertificateError { tab_id, .. }
            | IPCMessage::PermissionRequest { tab_id, .. }
            | IPCMessage::RendererCrashed { tab_id }
            | IPCMessage::DevToolsConnect { tab_id }
            | IPCMessage::DevToolsDisconnect { tab_id }
            | IPCMessage::DevToolsMessage { tab_id, .. } => Some(*tab_id),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_navigate() {
        let msg = IPCMessage::NavigateTo { tab_id: 1, url: "https://example.com".into() };
        assert!(msg.validate());
    }

    #[test]
    fn test_validate_empty_url() {
        let msg = IPCMessage::NavigateTo { tab_id: 1, url: String::new() };
        assert!(!msg.validate());
    }

    #[test]
    fn test_tab_id_extraction() {
        let msg = IPCMessage::TitleUpdated { tab_id: 42, title: "Test".into() };
        assert_eq!(msg.tab_id(), Some(42));
    }

    #[test]
    fn test_tab_id_none_for_global() {
        let msg = IPCMessage::Ping;
        assert_eq!(msg.tab_id(), None);
    }

    #[test]
    fn test_serialization_roundtrip() {
        let msg = IPCMessage::NavigateTo { tab_id: 1, url: "https://example.com".into() };
        let json = serde_json::to_string(&msg).unwrap();
        let decoded: IPCMessage = serde_json::from_str(&json).unwrap();
        assert_eq!(decoded.tab_id(), Some(1));
    }
}
