#ifndef FFI_BRIDGE_H
#define FFI_BRIDGE_H

#include <cstdint>
#include <cstddef>

/**
 * FFI Bridge - C ABI interface to the Rust browser engine
 * 
 * All functions use extern "C" linkage for cross-language compatibility.
 * Callers must free returned strings using browser_engine_free_string().
 */

extern "C" {

// ============================================================
// Engine Lifecycle
// ============================================================

/// Initialize the browser engine
/// Returns 0 on success, -1 on error
int browser_engine_init(void);

/// Shutdown the browser engine
void browser_engine_shutdown(void);

/// Get engine version string
/// Returns a heap-allocated string (caller must free)
char *browser_engine_version(void);

// ============================================================
// Navigation & Content
// ============================================================

/// Navigate to a URL and return the HTML content
/// Returns a heap-allocated string (caller must free)
/// Returns strings starting with "ERROR:" on failure
char *browser_engine_navigate(const char *url);

/// Get cached HTML for a URL
/// Returns nullptr if not in cache
char *browser_engine_get_cached(const char *url);

// ============================================================
// HTML Parsing
// ============================================================

/// Parse HTML and return DOM tree as JSON
/// Returns a heap-allocated string (caller must free)
char *browser_engine_parse_html(const char *html);

// ============================================================
// Memory Management
// ============================================================

/// Free a string allocated by the engine
void browser_engine_free_string(char *s);

// ============================================================
// Renderer Process Management (IPC)
// ============================================================

/// Start a renderer process for a tab
void browser_engine_start_renderer(uint32_t tab_id);

/// Stop a renderer process for a tab
void browser_engine_stop_renderer(uint32_t tab_id);

/// Send data to a renderer process
void browser_engine_send_to_renderer(uint32_t tab_id, const uint8_t *data, size_t len);

/// Get the number of active renderer processes
uint32_t browser_engine_renderer_count(void);

// ============================================================
// Bookmarks
// ============================================================

/// Get all bookmarks as JSON string
/// Returns a heap-allocated string (caller must free)
char *browser_engine_get_bookmarks(void);

/// Add a bookmark
/// Returns 0 on success, -1 on error
int browser_engine_add_bookmark(const char *title, const char *url);

// ============================================================
// History
// ============================================================

/// Get browsing history as JSON string
/// Returns a heap-allocated string (caller must free)
char *browser_engine_get_history(uint32_t limit);

// ============================================================
// Data Management
// ============================================================

/// Clear all browsing data (history, cookies, cache)
void browser_engine_clear_browsing_data(void);

// ============================================================
// Auto-Updater
// ============================================================

/// Check for updates from GitHub Releases
/// Returns JSON: {"update_available": bool, "version": "...", ...}
/// Caller must free with browser_engine_free_string
char *browser_engine_check_updates(void);

/// Download the latest update
/// Returns JSON: {"success": true, "state": "..."} or {"error": "..."}
/// Caller must free with browser_engine_free_string
char *browser_engine_download_update(void);

/// Install the downloaded update (requires restart)
/// Returns JSON result. Caller must free with browser_engine_free_string
char *browser_engine_install_update(void);

/// Rollback to the previous version
/// Returns 0 on success, -1 on error
int browser_engine_rollback_update(void);

/// Skip this version (don't notify again)
void browser_engine_skip_update(void);

/// Get current update state as string
/// Caller must free with browser_engine_free_string
char *browser_engine_update_state(void);

/// Get update preferences as JSON
/// Caller must free with browser_engine_free_string
char *browser_engine_get_update_prefs(void);

/// Set update preferences from JSON
/// Returns 0 on success, -1 on error
int browser_engine_set_update_prefs(const char *json);

} // extern "C"

#endif // FFI_BRIDGE_H
