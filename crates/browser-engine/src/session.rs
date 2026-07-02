// ============================================================
// Session Management - Tab Freeze/Discard + Session Save/Restore
//
// Tab lifecycle states:
//   Active → Inactive → Frozen → Discarded
//
// Session persistence:
//   Save: tabs, URLs, scroll positions, form data
//   Restore: on crash recovery or manual session restore
// ============================================================

use serde::{Serialize, Deserialize};
use std::collections::HashMap;
use std::time::{SystemTime, Duration, Instant};

/// Tab lifecycle state
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TabLifecycleState {
    /// Tab is visible and active
    Active,
    /// Tab is open but not visible (background)
    Inactive,
    /// Tab JS timers paused, network throttled
    Frozen,
    /// Tab DOM memory released, only URL/title retained
    Discarded,
}

/// A session tab entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionTab {
    pub tab_id: u32,
    pub url: String,
    pub title: String,
    pub scroll_x: f64,
    pub scroll_y: f64,
    pub zoom_level: f64,
    pub lifecycle_state: TabLifecycleState,
    /// Form input state (field name → value)
    pub form_data: HashMap<String, String>,
    /// Time this tab was last accessed
    pub last_accessed: SystemTime,
    /// Whether this tab was the active tab
    pub was_active: bool,
}

/// Complete browser session
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrowserSession {
    pub tabs: Vec<SessionTab>,
    pub active_tab_index: usize,
    pub window_x: i32,
    pub window_y: i32,
    pub window_width: u32,
    pub window_height: u32,
    pub saved_at: SystemTime,
    pub session_id: String,
}

/// Restore strategy after browser restart
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RestoreStrategy {
    /// Always restore previous session
    AlwaysRestore,
    /// Show new tab page
    NewTab,
    /// Show configured home page
    HomePage,
    /// Ask user (show restore prompt)
    AskUser,
}

/// Tab freeze/discard manager for memory pressure handling
pub struct TabLifecycleManager {
    /// Tab ID → lifecycle state
    states: HashMap<u32, TabLifecycleState>,
    /// Tab ID → last access time
    last_access: HashMap<u32, Instant>,
    /// Memory pressure thresholds
    freeze_threshold_mb: usize,
    discard_threshold_mb: usize,
    /// Current estimated memory usage per tab (MB)
    tab_memory_estimates: HashMap<u32, usize>,
    /// Total frozen tabs
    frozen_count: u64,
    /// Total discarded tabs
    discarded_count: u64,
}

impl TabLifecycleManager {
    pub fn new() -> Self {
        TabLifecycleManager {
            states: HashMap::new(),
            last_access: HashMap::new(),
            freeze_threshold_mb: 500,   // Freeze background tabs at 500MB
            discard_threshold_mb: 800,  // Discard tabs at 800MB
            tab_memory_estimates: HashMap::new(),
            frozen_count: 0,
            discarded_count: 0,
        }
    }

    /// Register a new tab
    pub fn register_tab(&mut self, tab_id: u32) {
        self.states.insert(tab_id, TabLifecycleState::Active);
        self.last_access.insert(tab_id, Instant::now());
        self.tab_memory_estimates.insert(tab_id, 50); // Assume 50MB per tab
    }

    /// Mark a tab as active (user switched to it)
    pub fn activate_tab(&mut self, tab_id: u32) {
        if let Some(state) = self.states.get_mut(&tab_id) {
            match *state {
                TabLifecycleState::Frozen => {
                    // Unfreeze: resume JS timers, re-enable network
                    *state = TabLifecycleState::Active;
                }
                TabLifecycleState::Discarded => {
                    // Rediscard: page needs full reload
                    *state = TabLifecycleState::Active;
                }
                _ => *state = TabLifecycleState::Active,
            }
        }
        self.last_access.insert(tab_id, Instant::now());
    }

    /// Mark a tab as inactive (user switched away)
    pub fn deactivate_tab(&mut self, tab_id: u32) {
        if let Some(state) = self.states.get_mut(&tab_id) {
            if *state == TabLifecycleState::Active {
                *state = TabLifecycleState::Inactive;
            }
        }
    }

    /// Check memory pressure and freeze/discard tabs as needed
    pub fn manage_memory(&mut self, current_total_mb: usize) {
        if current_total_mb > self.discard_threshold_mb {
            // Discard the least recently used tab
            self.discard_lru();
        } else if current_total_mb > self.freeze_threshold_mb {
            // Freeze the least recently used inactive tab
            self.freeze_lru_inactive();
        }
    }

    /// Freeze the least recently used inactive tab
    fn freeze_lru_inactive(&mut self) {
        let mut oldest_time = Instant::now();
        let mut oldest_id = None;

        for (&tab_id, &time) in &self.last_access {
            if let Some(&state) = self.states.get(&tab_id) {
                if state == TabLifecycleState::Inactive && time < oldest_time {
                    oldest_time = time;
                    oldest_id = Some(tab_id);
                }
            }
        }

        if let Some(tab_id) = oldest_id {
            self.states.insert(tab_id, TabLifecycleState::Frozen);
            self.frozen_count += 1;
            // Pause JS timers, throttle network for this tab
        }
    }

    /// Discard the least recently used tab
    fn discard_lru(&mut self) {
        let mut oldest_time = Instant::now();
        let mut oldest_id = None;

        for (&tab_id, &time) in &self.last_access {
            if let Some(&state) = self.states.get(&tab_id) {
                if state != TabLifecycleState::Active && time < oldest_time {
                    oldest_time = time;
                    oldest_id = Some(tab_id);
                }
            }
        }

        if let Some(tab_id) = oldest_id {
            self.states.insert(tab_id, TabLifecycleState::Discarded);
            self.discarded_count += 1;
            self.tab_memory_estimates.insert(tab_id, 1); // ~1MB for URL/title only
        }
    }

    /// Get tab lifecycle state
    pub fn get_state(&self, tab_id: u32) -> TabLifecycleState {
        self.states.get(&tab_id).copied().unwrap_or(TabLifecycleState::Active)
    }

    /// Get statistics
    pub fn stats(&self) -> LifecycleStats {
        let active = self.states.values().filter(|s| **s == TabLifecycleState::Active).count();
        let frozen = self.states.values().filter(|s| **s == TabLifecycleState::Frozen).count();
        let discarded = self.states.values().filter(|s| **s == TabLifecycleState::Discarded).count();
        LifecycleStats {
            total_tabs: self.states.len(),
            active_tabs: active,
            frozen_tabs: frozen,
            discarded_tabs: discarded,
            total_frozen: self.frozen_count,
            total_discarded: self.discarded_count,
        }
    }
}

/// Session manager for save/restore
pub struct SessionManager {
    /// Current session
    current_session: BrowserSession,
    /// Restore strategy
    restore_strategy: RestoreStrategy,
    /// Session save path
    session_path: std::path::PathBuf,
    /// Auto-save interval
    auto_save_interval: Duration,
    last_save: Instant,
}

impl SessionManager {
    pub fn new(data_dir: &std::path::Path) -> Self {
        SessionManager {
            current_session: BrowserSession {
                tabs: Vec::new(),
                active_tab_index: 0,
                window_x: 100,
                window_y: 100,
                window_width: 1280,
                window_height: 800,
                saved_at: SystemTime::now(),
                session_id: uuid_v4(),
            },
            restore_strategy: RestoreStrategy::AskUser,
            session_path: data_dir.join("session.json"),
            auto_save_interval: Duration::from_secs(30),
            last_save: Instant::now(),
        }
    }

    /// Add a tab to the current session
    pub fn add_tab(&mut self, tab_id: u32, url: &str, title: &str) {
        self.current_session.tabs.push(SessionTab {
            tab_id,
            url: url.to_string(),
            title: title.to_string(),
            scroll_x: 0.0,
            scroll_y: 0.0,
            zoom_level: 1.0,
            lifecycle_state: TabLifecycleState::Active,
            form_data: HashMap::new(),
            last_accessed: SystemTime::now(),
            was_active: false,
        });
    }

    /// Update tab state (scroll, zoom, form data)
    pub fn update_tab(&mut self, tab_id: u32, scroll_x: f64, scroll_y: f64,
                      zoom: f64, form_data: HashMap<String, String>) {
        if let Some(tab) = self.current_session.tabs.iter_mut()
            .find(|t| t.tab_id == tab_id) {
            tab.scroll_x = scroll_x;
            tab.scroll_y = scroll_y;
            tab.zoom_level = zoom;
            tab.form_data = form_data;
            tab.last_accessed = SystemTime::now();
        }
    }

    /// Remove a tab from session
    pub fn remove_tab(&mut self, tab_id: u32) {
        self.current_session.tabs.retain(|t| t.tab_id != tab_id);
    }

    /// Save session to disk
    pub fn save(&mut self) -> Result<(), String> {
        self.current_session.saved_at = SystemTime::now();
        let json = serde_json::to_string_pretty(&self.current_session)
            .map_err(|e| format!("Serialization error: {}", e))?;
        std::fs::write(&self.session_path, json)
            .map_err(|e| format!("Failed to write session: {}", e))?;
        self.last_save = Instant::now();
        Ok(())
    }

    /// Load session from disk
    pub fn load(&mut self) -> Result<BrowserSession, String> {
        if !self.session_path.exists() {
            return Err("No saved session".to_string());
        }
        let json = std::fs::read_to_string(&self.session_path)
            .map_err(|e| format!("Failed to read session: {}", e))?;
        let session: BrowserSession = serde_json::from_str(&json)
            .map_err(|e| format!("Deserialization error: {}", e))?;
        Ok(session)
    }

    /// Auto-save if interval elapsed
    pub fn auto_save(&mut self) {
        if self.last_save.elapsed() >= self.auto_save_interval {
            let _ = self.save();
        }
    }

    /// Set restore strategy
    pub fn set_restore_strategy(&mut self, strategy: RestoreStrategy) {
        self.restore_strategy = strategy;
    }

    /// Get restore strategy
    pub fn restore_strategy(&self) -> RestoreStrategy {
        self.restore_strategy
    }
}

#[derive(Debug, Clone)]
pub struct LifecycleStats {
    pub total_tabs: usize,
    pub active_tabs: usize,
    pub frozen_tabs: usize,
    pub discarded_tabs: usize,
    pub total_frozen: u64,
    pub total_discarded: u64,
}

fn uuid_v4() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    format!("{:032x}", nanos)
}

impl Default for TabLifecycleManager {
    fn default() -> Self { Self::new() }
}
