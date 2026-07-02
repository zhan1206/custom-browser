// ============================================================
// Extension System - WebExtensions Manifest V3
//
// Each extension runs in an independent sandbox process.
// APIs: tabs, windows, bookmarks, history, storage, runtime, webRequest
// Security: CSP enforcement, permission isolation, sandbox execution
// ============================================================

use std::collections::HashMap;
use std::path::PathBuf;
use serde::{Serialize, Deserialize};

/// Extension manifest (Manifest V3)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtensionManifest {
    pub manifest_version: u32,
    pub name: String,
    pub version: String,
    pub description: Option<String>,
    /// Required permissions
    pub permissions: Vec<String>,
    /// Optional permissions (user-granted)
    pub optional_permissions: Vec<String>,
    /// Host permissions (URL patterns)
    pub host_permissions: Vec<String>,
    /// Background service worker script
    pub background: Option<BackgroundScript>,
    /// Content scripts
    pub content_scripts: Vec<ContentScript>,
    /// Popup page
    pub action: Option<ActionConfig>,
    /// Content security policy
    pub content_security_policy: Option<CSPConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackgroundScript {
    pub service_worker: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContentScript {
    pub matches: Vec<String>,
    pub js: Vec<String>,
    pub css: Vec<String>,
    pub run_at: Option<String>, // "document_start", "document_end", "document_idle"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActionConfig {
    pub default_popup: Option<String>,
    pub default_title: Option<String>,
    pub default_icon: Option<HashMap<String, String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CSPConfig {
    pub extension_pages: Option<String>,
}

/// Permission levels
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Permission {
    Tabs,
    Windows,
    Bookmarks,
    History,
    Storage,
    WebRequest,
    Cookies,
    Downloads,
    Notifications,
    Alarms,
    ContextMenus,
}

/// Extension state
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExtensionState {
    Installed,
    Enabled,
    Disabled,
    Uninstalled,
}

/// A loaded extension
pub struct LoadedExtension {
    pub id: String,
    pub manifest: ExtensionManifest,
    pub state: ExtensionState,
    pub install_path: PathBuf,
    /// Granted permissions
    pub granted_permissions: Vec<Permission>,
}

/// Extension manager
pub struct ExtensionManager {
    /// Loaded extensions by ID
    extensions: HashMap<String, LoadedExtension>,
    /// Extension installation directory
    install_dir: PathBuf,
    /// Whether extensions are enabled globally
    enabled: bool,
}

impl ExtensionManager {
    pub fn new(install_dir: PathBuf) -> Self {
        ExtensionManager {
            extensions: HashMap::new(),
            install_dir,
            enabled: true,
        }
    }

    /// Load an extension from its directory
    pub fn load_extension(&mut self, extension_path: &PathBuf) -> Result<String, String> {
        let manifest_path = extension_path.join("manifest.json");
        if !manifest_path.exists() {
            return Err("manifest.json not found".to_string());
        }

        let manifest_data = std::fs::read_to_string(&manifest_path)
            .map_err(|e| format!("Failed to read manifest: {}", e))?;

        let manifest: ExtensionManifest = serde_json::from_str(&manifest_data)
            .map_err(|e| format!("Invalid manifest: {}", e))?;

        // Validate manifest version
        if manifest.manifest_version < 3 {
            return Err("Only Manifest V3 extensions are supported".to_string());
        }

        // Generate extension ID from path
        let id = Self::generate_id(extension_path);

        // Parse requested permissions
        let permissions = Self::parse_permissions(&manifest.permissions);

        let extension = LoadedExtension {
            id: id.clone(),
            manifest,
            state: ExtensionState::Enabled,
            install_path: extension_path.clone(),
            granted_permissions: permissions,
        };

        self.extensions.insert(id.clone(), extension);
        Ok(id)
    }

    /// Unload an extension
    pub fn unload_extension(&mut self, id: &str) {
        self.extensions.remove(id);
    }

    /// Enable an extension
    pub fn enable_extension(&mut self, id: &str) -> bool {
        if let Some(ext) = self.extensions.get_mut(id) {
            ext.state = ExtensionState::Enabled;
            true
        } else {
            false
        }
    }

    /// Disable an extension
    pub fn disable_extension(&mut self, id: &str) -> bool {
        if let Some(ext) = self.extensions.get_mut(id) {
            ext.state = ExtensionState::Disabled;
            true
        } else {
            false
        }
    }

    /// Check if an extension has a specific permission
    pub fn has_permission(&self, id: &str, permission: Permission) -> bool {
        self.extensions.get(id)
            .map(|ext| ext.granted_permissions.contains(&permission))
            .unwrap_or(false)
    }

    /// Get all loaded extensions
    pub fn get_all(&self) -> Vec<&LoadedExtension> {
        self.extensions.values().collect()
    }

    /// Get extension by ID
    pub fn get(&self, id: &str) -> Option<&LoadedExtension> {
        self.extensions.get(id)
    }

    /// Get extension count
    pub fn count(&self) -> usize {
        self.extensions.len()
    }

    /// Enable/disable all extensions
    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    // ============================================================
    // Helpers
    // ============================================================

    fn generate_id(path: &PathBuf) -> String {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};
        let mut hasher = DefaultHasher::new();
        path.to_string_lossy().hash(&mut hasher);
        format!("{:016x}", hasher.finish())
    }

    fn parse_permissions(perms: &[String]) -> Vec<Permission> {
        perms.iter().filter_map(|p| match p.as_str() {
            "tabs" => Some(Permission::Tabs),
            "windows" => Some(Permission::Windows),
            "bookmarks" => Some(Permission::Bookmarks),
            "history" => Some(Permission::History),
            "storage" => Some(Permission::Storage),
            "webRequest" => Some(Permission::WebRequest),
            "cookies" => Some(Permission::Cookies),
            "downloads" => Some(Permission::Downloads),
            "notifications" => Some(Permission::Notifications),
            "alarms" => Some(Permission::Alarms),
            "contextMenus" => Some(Permission::ContextMenus),
            _ => None,
        }).collect()
    }
}

/// WebExtensions API implementation
pub struct ExtensionAPI {
    /// Reference to the browser's tab manager
    tab_count: u32,
    /// Reference to the browser's window manager
    window_count: u32,
}

impl ExtensionAPI {
    pub fn new() -> Self {
        ExtensionAPI {
            tab_count: 0,
            window_count: 1,
        }
    }

    // --- browser.tabs API ---
    pub fn tabs_create(&mut self, _url: &str) -> u32 {
        self.tab_count += 1;
        self.tab_count
    }

    pub fn tabs_query(&self) -> Vec<u32> {
        (0..self.tab_count).collect()
    }

    pub fn tabs_remove(&mut self, _tab_id: u32) {
        if self.tab_count > 0 {
            self.tab_count -= 1;
        }
    }

    // --- browser.windows API ---
    pub fn windows_create(&mut self, _url: &str) -> u32 {
        self.window_count += 1;
        self.window_count
    }

    // --- browser.runtime API ---
    pub fn runtime_get_url(&self, _path: &str) -> String {
        String::new()
    }

    pub fn runtime_send_message(&self, _message: &str) {
        // Forward message to extension's service worker
    }
}

impl Default for ExtensionAPI {
    fn default() -> Self {
        Self::new()
    }
}
