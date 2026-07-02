// ============================================================
// FFI Bridge - C ABI exports for Qt6 C++ GUI
// ============================================================

use std::ffi::{CStr, CString};
use std::os::raw::c_char;
use std::sync::Mutex;
use std::collections::HashMap;
use once_cell::sync::Lazy;
use crate::BrowserEngine;

static ENGINE: Lazy<Mutex<BrowserEngine>> = Lazy::new(|| {
    Mutex::new(BrowserEngine::new())
});

/// Active renderer processes: tab_id -> channel
static RENDERERS: Lazy<Mutex<HashMap<u32, ipc::IPCChannel>>> = Lazy::new(|| {
    Mutex::new(HashMap::new())
});

/// Initialize the browser engine
/// Returns 0 on success, -1 on error
#[no_mangle]
pub extern "C" fn browser_engine_init() -> i32 {
    match ENGINE.lock().unwrap().init() {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("Engine init error: {}", e);
            -1
        }
    }
}

/// Shutdown the browser engine
#[no_mangle]
pub extern "C" fn browser_engine_shutdown() {
    // Close all renderer channels
    RENDERERS.lock().unwrap().clear();
    // Shutdown engine
    ENGINE.lock().unwrap().shutdown();
}

/// Navigate to a URL and return the HTML content
/// Returns a pointer to a C string (caller must free with browser_engine_free_string)
#[no_mangle]
pub extern "C" fn browser_engine_navigate(url: *const c_char) -> *mut c_char {
    let url_str = unsafe {
        if url.is_null() {
            return std::ptr::null_mut();
        }
        match CStr::from_ptr(url).to_str() {
            Ok(s) => s.to_string(),
            Err(_) => return std::ptr::null_mut(),
        }
    };
    
    match ENGINE.lock().unwrap().navigate(&url_str) {
        Ok(html) => {
            match CString::new(html) {
                Ok(cs) => cs.into_raw(),
                Err(_) => std::ptr::null_mut(),
            }
        }
        Err(e) => {
            let error_msg = format!("ERROR:{}", e);
            match CString::new(error_msg) {
                Ok(cs) => cs.into_raw(),
                Err(_) => std::ptr::null_mut(),
            }
        }
    }
}

/// Parse HTML and return a DOM tree representation as JSON
/// Returns a pointer to a C string (caller must free with browser_engine_free_string)
#[no_mangle]
pub extern "C" fn browser_engine_parse_html(html: *const c_char) -> *mut c_char {
    let html_str = unsafe {
        if html.is_null() {
            return std::ptr::null_mut();
        }
        match CStr::from_ptr(html).to_str() {
            Ok(s) => s.to_string(),
            Err(_) => return std::ptr::null_mut(),
        }
    };
    
    let doc = ENGINE.lock().unwrap().parse_html(&html_str);
    
    // Serialize DOM to JSON for C++ consumption
    let json = doc.to_json();
    match CString::new(json) {
        Ok(cs) => cs.into_raw(),
        Err(_) => std::ptr::null_mut(),
    }
}

/// Free a string allocated by the engine
#[no_mangle]
pub extern "C" fn browser_engine_free_string(s: *mut c_char) {
    if !s.is_null() {
        unsafe {
            let _ = CString::from_raw(s);
        }
    }
}

/// Get engine version
#[no_mangle]
pub extern "C" fn browser_engine_version() -> *mut c_char {
    let version = CString::new(env!("CARGO_PKG_VERSION")).unwrap();
    version.into_raw()
}

/// Start a renderer process for a tab
#[no_mangle]
pub extern "C" fn browser_engine_start_renderer(tab_id: u32) {
    log::info!("Starting renderer process for tab {}", tab_id);
    
    // Create IPC channel for this renderer
    let pipe_name = format!("browser_renderer_{}", tab_id);
    match ipc::IPCChannel::create(&pipe_name) {
        Ok(channel) => {
            RENDERERS.lock().unwrap().insert(tab_id, channel);
            log::info!("Renderer channel created for tab {}", tab_id);
        }
        Err(e) => {
            log::error!("Failed to create renderer channel: {}", e);
        }
    }
}

/// Send data to a renderer process
#[no_mangle]
pub extern "C" fn browser_engine_send_to_renderer(tab_id: u32, data: *const u8, len: usize) {
    if data.is_null() || len == 0 {
        return;
    }
    
    let bytes = unsafe {
        std::slice::from_raw_parts(data, len)
    };
    
    // Parse the message
    if let Ok(msg) = serde_json::from_slice::<ipc::IPCMessage>(bytes) {
        let mut renderers = RENDERERS.lock().unwrap();
        if let Some(channel) = renderers.get_mut(&tab_id) {
            if let Err(e) = channel.send(&msg) {
                log::error!("Failed to send IPC to renderer {}: {}", tab_id, e);
            }
        } else {
            log::warn!("No renderer channel for tab {}", tab_id);
        }
    }
}

/// Stop a renderer process for a tab
#[no_mangle]
pub extern "C" fn browser_engine_stop_renderer(tab_id: u32) {
    log::info!("Stopping renderer process for tab {}", tab_id);
    RENDERERS.lock().unwrap().remove(&tab_id);
}

/// Get total number of active renderers
#[no_mangle]
pub extern "C" fn browser_engine_renderer_count() -> u32 {
    RENDERERS.lock().unwrap().len() as u32
}

/// Get the stored HTML for a URL from cache (if available)
/// Returns nullptr if not cached
#[no_mangle]
pub extern "C" fn browser_engine_get_cached(url: *const c_char) -> *mut c_char {
    let url_str = unsafe {
        if url.is_null() {
            return std::ptr::null_mut();
        }
        match CStr::from_ptr(url).to_str() {
            Ok(s) => s.to_string(),
            Err(_) => return std::ptr::null_mut(),
        }
    };
    
    // Check the LRU cache
    let engine = ENGINE.lock().unwrap();
    // Cache check is done via the storage module
    // For now, return nullptr (cache miss)
    std::ptr::null_mut()
}

/// Get bookmarks as JSON string
/// Returns a heap-allocated string (caller must free)
#[no_mangle]
pub extern "C" fn browser_engine_get_bookmarks() -> *mut c_char {
    // TODO: Implement bookmarks serialization
    let json = "[]";
    match CString::new(json) {
        Ok(cs) => cs.into_raw(),
        Err(_) => std::ptr::null_mut(),
    }
}

/// Add a bookmark
/// Returns 0 on success, -1 on error
#[no_mangle]
pub extern "C" fn browser_engine_add_bookmark(title: *const c_char, url: *const c_char) -> i32 {
    let title_str = unsafe {
        if title.is_null() { return -1; }
        match CStr::from_ptr(title).to_str() {
            Ok(s) => s.to_string(),
            Err(_) => return -1,
        }
    };
    let url_str = unsafe {
        if url.is_null() { return -1; }
        match CStr::from_ptr(url).to_str() {
            Ok(s) => s.to_string(),
            Err(_) => return -1,
        }
    };
    
    log::info!("Adding bookmark: {} - {}", title_str, url_str);
    // TODO: Add to bookmark manager
    0
}

/// Get browsing history as JSON string
/// Returns a heap-allocated string (caller must free)
#[no_mangle]
pub extern "C" fn browser_engine_get_history(limit: u32) -> *mut c_char {
    let json = format!("{{\"limit\":{},\"entries\":[]}}", limit);
    match CString::new(json) {
        Ok(cs) => cs.into_raw(),
        Err(_) => std::ptr::null_mut(),
    }
}

/// Clear all browsing data (history, cookies, cache)
#[no_mangle]
pub extern "C" fn browser_engine_clear_browsing_data() {
    log::info!("Clearing all browsing data...");
    let mut engine = ENGINE.lock().unwrap();
    // TODO: Clear history, cookies, cache
}

// ============================================================
// Auto-Updater FFI
// ============================================================

/// Check for updates from GitHub
/// Returns JSON string: {"update_available": bool, "version": "...", "release_notes": "...", ...}
/// Returns nullptr if check failed
/// Caller must free with browser_engine_free_string
#[no_mangle]
pub extern "C" fn browser_engine_check_updates() -> *mut c_char {
    let mut engine = ENGINE.lock().unwrap();
    match engine.auto_updater.check_for_updates() {
        Ok(Some(info)) => {
            let json = serde_json::json!({
                "update_available": true,
                "version": info.version,
                "release_date": info.release_date,
                "release_notes": info.release_notes,
                "file_size": info.file_size,
                "is_critical": info.is_critical,
            });
            match CString::new(json.to_string()) {
                Ok(cs) => cs.into_raw(),
                Err(_) => std::ptr::null_mut(),
            }
        }
        Ok(None) => {
            let json = serde_json::json!({"update_available": false});
            match CString::new(json.to_string()) {
                Ok(cs) => cs.into_raw(),
                Err(_) => std::ptr::null_mut(),
            }
        }
        Err(e) => {
            let json = serde_json::json!({"error": e});
            match CString::new(json.to_string()) {
                Ok(cs) => cs.into_raw(),
                Err(_) => std::ptr::null_mut(),
            }
        }
    }
}

/// Download the latest update
/// Returns progress as JSON: {"progress": 0.0-1.0, "state": "..."}
/// Returns nullptr on error
/// Caller must free with browser_engine_free_string
#[no_mangle]
pub extern "C" fn browser_engine_download_update() -> *mut c_char {
    let mut engine = ENGINE.lock().unwrap();
    match engine.auto_updater.download_update(|downloaded, total| {
        log::info!("Update download progress: {}/{} bytes", downloaded, total);
    }) {
        Ok(()) => {
            let state = format!("{:?}", engine.auto_updater.state());
            let json = serde_json::json!({"success": true, "state": state});
            match CString::new(json.to_string()) {
                Ok(cs) => cs.into_raw(),
                Err(_) => std::ptr::null_mut(),
            }
        }
        Err(e) => {
            let json = serde_json::json!({"error": e});
            match CString::new(json.to_string()) {
                Ok(cs) => cs.into_raw(),
                Err(_) => std::ptr::null_mut(),
            }
        }
    }
}

/// Install the downloaded update
/// Returns JSON: {"success": true/false, "state": "..."}
/// Caller must free with browser_engine_free_string
#[no_mangle]
pub extern "C" fn browser_engine_install_update() -> *mut c_char {
    let mut engine = ENGINE.lock().unwrap();
    match engine.auto_updater.install_update() {
        Ok(()) => {
            let json = serde_json::json!({"success": true, "state": "Installed"});
            match CString::new(json.to_string()) {
                Ok(cs) => cs.into_raw(),
                Err(_) => std::ptr::null_mut(),
            }
        }
        Err(e) => {
            let json = serde_json::json!({"error": e});
            match CString::new(json.to_string()) {
                Ok(cs) => cs.into_raw(),
                Err(_) => std::ptr::null_mut(),
            }
        }
    }
}

/// Rollback to previous version
#[no_mangle]
pub extern "C" fn browser_engine_rollback_update() -> i32 {
    let mut engine = ENGINE.lock().unwrap();
    match engine.auto_updater.rollback() {
        Ok(()) => 0,
        Err(e) => {
            log::error!("Rollback failed: {}", e);
            -1
        }
    }
}

/// Skip current version (don't ask again)
#[no_mangle]
pub extern "C" fn browser_engine_skip_update() {
    let mut engine = ENGINE.lock().unwrap();
    engine.auto_updater.skip_version();
}

/// Get update state as string
/// Caller must free with browser_engine_free_string
#[no_mangle]
pub extern "C" fn browser_engine_update_state() -> *mut c_char {
    let engine = ENGINE.lock().unwrap();
    let state = format!("{:?}", engine.auto_updater.state());
    match CString::new(state) {
        Ok(cs) => cs.into_raw(),
        Err(_) => std::ptr::null_mut(),
    }
}

/// Get update preferences as JSON
/// Caller must free with browser_engine_free_string
#[no_mangle]
pub extern "C" fn browser_engine_get_update_prefs() -> *mut c_char {
    let engine = ENGINE.lock().unwrap();
    let prefs = engine.auto_updater.preferences();
    let json = serde_json::json!({
        "auto_download": prefs.auto_download,
        "auto_install": prefs.auto_install,
        "check_on_startup": prefs.check_on_startup,
        "check_interval_hours": prefs.check_interval_hours,
    });
    match CString::new(json.to_string()) {
        Ok(cs) => cs.into_raw(),
        Err(_) => std::ptr::null_mut(),
    }
}

/// Set update preferences from JSON
/// Returns 0 on success, -1 on error
#[no_mangle]
pub extern "C" fn browser_engine_set_update_prefs(json: *const c_char) -> i32 {
    let json_str = unsafe {
        if json.is_null() { return -1; }
        match CStr::from_ptr(json).to_str() {
            Ok(s) => s.to_string(),
            Err(_) => return -1,
        }
    };
    let mut engine = ENGINE.lock().unwrap();
    if let Ok(prefs) = serde_json::from_str(&json_str) {
        engine.auto_updater.set_preferences(prefs);
        0
    } else {
        -1
    }
}
