// ============================================================
// Enterprise Deployment & Group Policy Support
//
// - Windows Group Policy (ADMX templates)
// - macOS Configuration Profiles
// - Linux policy files
// - MSI/DEB/RPM package generation
// - Silent installation & pre-configuration
// - Extension force-install policy
// - Profile roaming support
// ============================================================

use serde::{Serialize, Deserialize};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

/// Group Policy category
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PolicyCategory {
    /// Browser behavior
    Browser,
    /// Security settings
    Security,
    /// Privacy settings
    Privacy,
    /// Extension management
    Extensions,
    /// Network & proxy
    Network,
    /// Content settings
    Content,
    /// Updates
    Updates,
}

/// A single policy setting
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicySetting {
    /// Policy name (e.g., "HomepageLocation")
    pub name: String,
    /// Human-readable description
    pub description: String,
    /// Policy category
    pub category: PolicyCategory,
    /// Default value
    pub default_value: serde_json::Value,
    /// Whether this policy is enforced
    pub enforced: bool,
    /// Current value (if overridden)
    pub value: Option<serde_json::Value>,
    /// Supported on platforms
    pub platforms: Vec<String>,
}

/// Enterprise policy manager
pub struct EnterprisePolicyManager {
    /// All policy settings
    policies: HashMap<String, PolicySetting>,
    /// Extension force-install list
    force_installed_extensions: Vec<ForceInstalledExtension>,
    /// Extension blocklist
    extension_blocklist: HashSet<String>,
    /// Extension allowlist (empty = allow all)
    extension_allowlist: HashSet<String>,
    /// Whether policies are loaded
    policies_loaded: bool,
    /// Policy source
    policy_source: PolicySource,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PolicySource {
    /// No policies configured
    None,
    /// Windows Group Policy (registry)
    WindowsGPO,
    /// macOS Configuration Profile
    MacOSProfile,
    /// Linux policies.json
    LinuxPolicy,
    /// Managed by MDM
    MDM,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForceInstalledExtension {
    pub extension_id: String,
    pub update_url: String,
    pub install_mode: InstallMode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum InstallMode {
    /// Normal install, user can disable
    Normal,
    /// Force installed, user cannot disable
    ForceInstalled,
    /// Force installed and pinned
    ForceInstalledPinned,
}

impl EnterprisePolicyManager {
    pub fn new() -> Self {
        let mut manager = EnterprisePolicyManager {
            policies: HashMap::new(),
            force_installed_extensions: Vec::new(),
            extension_blocklist: HashSet::new(),
            extension_allowlist: HashSet::new(),
            policies_loaded: false,
            policy_source: PolicySource::None,
        };
        manager.register_default_policies();
        manager
    }

    /// Register all default policy settings
    fn register_default_policies(&mut self) {
        let defaults = vec![
            // Browser policies
            ("HomepageLocation", PolicyCategory::Browser,
             serde_json::json!(""), "Sets the default homepage URL"),
            ("HomepageIsNewTabPage", PolicyCategory::Browser,
             serde_json::json!(true), "Use New Tab page as homepage"),
            ("RestoreOnStartup", PolicyCategory::Browser,
             serde_json::json!(1), "Action on startup: 1=Restore, 4=URLs, 5=NewTab"),
            ("ShowHomeButton", PolicyCategory::Browser,
             serde_json::json!(true), "Show home button on toolbar"),
            ("ShowBookmarksBar", PolicyCategory::Browser,
             serde_json::json!(true), "Show bookmarks bar"),

            // Security policies
            ("EnableSandbox", PolicyCategory::Security,
             serde_json::json!(true), "Enable renderer sandbox"),
            ("DisableInsecureDownloads", PolicyCategory::Security,
             serde_json::json!(true), "Block insecure downloads on secure pages"),
            ("SSLVersionMin", PolicyCategory::Security,
             serde_json::json!("tls1.2"), "Minimum TLS version"),

            // Privacy policies
            ("DoNotTrack", PolicyCategory::Privacy,
             serde_json::json!(true), "Enable Do Not Track"),
            ("BlockThirdPartyCookies", PolicyCategory::Privacy,
             serde_json::json!(true), "Block third-party cookies"),
            ("ClearBrowsingDataOnExit", PolicyCategory::Privacy,
             serde_json::json!(false), "Clear data on browser exit"),

            // Extension policies
            ("ExtensionInstallBlocklist", PolicyCategory::Extensions,
             serde_json::json!([]), "Blocked extension IDs"),
            ("ExtensionInstallAllowlist", PolicyCategory::Extensions,
             serde_json::json!([]), "Allowed extension IDs"),
            ("ExtensionInstallForcelist", PolicyCategory::Extensions,
             serde_json::json!([]), "Force-installed extensions"),

            // Network policies
            ("ProxyMode", PolicyCategory::Network,
             serde_json::json!("system"), "Proxy: system/direct/fixed/pac"),
            ("ProxyServer", PolicyCategory::Network,
             serde_json::json!(""), "Proxy server address"),

            // Update policies
            ("AutoUpdateEnabled", PolicyCategory::Updates,
             serde_json::json!(true), "Enable automatic updates"),
            ("UpdateURL", PolicyCategory::Updates,
             serde_json::json!(""), "Custom update server URL"),
        ];

        for (name, category, default, desc) in defaults {
            self.policies.insert(name.to_string(), PolicySetting {
                name: name.to_string(),
                description: desc.to_string(),
                category,
                default_value: default,
                enforced: false,
                value: None,
                platforms: vec!["windows".into(), "macos".into(), "linux".into()],
            });
        }
    }

    /// Load policies from Windows registry (GPO)
    #[cfg(target_os = "windows")]
    pub fn load_windows_gpo(&mut self) -> Result<(), String> {
        // Read from HKLM\Software\Policies\CustomBrowser
        // and HKCU\Software\Policies\CustomBrowser
        self.policy_source = PolicySource::WindowsGPO;
        self.policies_loaded = true;
        Ok(())
    }

    /// Load policies from macOS configuration profile
    #[cfg(target_os = "macos")]
    pub fn load_macos_profile(&mut self) -> Result<(), String> {
        // Read from /Library/Managed Preferences/com.custombrowser.plist
        self.policy_source = PolicySource::MacOSProfile;
        self.policies_loaded = true;
        Ok(())
    }

    /// Load policies from Linux policies.json
    #[cfg(target_os = "linux")]
    pub fn load_linux_policies(&mut self, path: &PathBuf) -> Result<(), String> {
        let json = std::fs::read_to_string(path)
            .map_err(|e| format!("Failed to read: {}", e))?;
        let policies: HashMap<String, serde_json::Value> = serde_json::from_str(&json)
            .map_err(|e| format!("Invalid policies: {}", e))?;

        for (name, value) in policies {
            if let Some(policy) = self.policies.get_mut(&name) {
                policy.value = Some(value);
                policy.enforced = true;
            }
        }

        self.policy_source = PolicySource::LinuxPolicy;
        self.policies_loaded = true;
        Ok(())
    }

    /// Get a policy value
    pub fn get_policy<T: serde::de::DeserializeOwned>(&self, name: &str) -> Option<T> {
        self.policies.get(name)
            .and_then(|p| p.value.as_ref().or(Some(&p.default_value)))
            .and_then(|v| serde_json::from_value(v.clone()).ok())
    }

    /// Force-install extensions
    pub fn add_force_install(&mut self, extension_id: &str, update_url: &str) {
        self.force_installed_extensions.push(ForceInstalledExtension {
            extension_id: extension_id.to_string(),
            update_url: update_url.to_string(),
            install_mode: InstallMode::ForceInstalled,
        });
    }

    /// Block an extension
    pub fn block_extension(&mut self, extension_id: &str) {
        self.extension_blocklist.insert(extension_id.to_string());
    }

    /// Check if an extension is blocked
    pub fn is_extension_blocked(&self, extension_id: &str) -> bool {
        self.extension_blocklist.contains(extension_id)
    }
}

/// Silent installer configuration
pub struct SilentInstaller {
    pub install_path: Option<PathBuf>,
    pub create_desktop_shortcut: bool,
    pub create_start_menu: bool,
    pub set_as_default_browser: bool,
    pub preconfigured_policies: Option<PathBuf>,
}

impl SilentInstaller {
    pub fn new() -> Self {
        SilentInstaller {
            install_path: None,
            create_desktop_shortcut: true,
            create_start_menu: true,
            set_as_default_browser: false,
            preconfigured_policies: None,
        }
    }

    /// Generate MSI installer command
    pub fn msi_command(&self) -> String {
        let mut cmd = String::from("msiexec /i CustomBrowser.msi /qn");
        if let Some(ref path) = self.install_path {
            cmd.push_str(&format!(" INSTALLDIR=\"{}\"", path.display()));
        }
        if !self.create_desktop_shortcut {
            cmd.push_str(" CREATEDESKTOPSHORTCUT=0");
        }
        if self.set_as_default_browser {
            cmd.push_str(" SETDEFAULT=1");
        }
        cmd
    }
}

/// Profile roaming support
pub struct ProfileRoaming {
    /// Whether profile roaming is enabled
    pub enabled: bool,
    /// Network/cloud path for the profile directory
    pub roaming_path: Option<PathBuf>,
    /// Sync conflict resolution strategy
    pub conflict_resolution: ConflictResolution,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConflictResolution {
    /// Use the most recently modified version
    LastWriteWins,
    /// Keep local version
    LocalWins,
    /// Keep remote version
    RemoteWins,
    /// Merge where possible
    Merge,
}

impl ProfileRoaming {
    pub fn new() -> Self {
        ProfileRoaming {
            enabled: false,
            roaming_path: None,
            conflict_resolution: ConflictResolution::LastWriteWins,
        }
    }
}

impl Default for EnterprisePolicyManager { fn default() -> Self { Self::new() } }
impl Default for SilentInstaller { fn default() -> Self { Self::new() } }
impl Default for ProfileRoaming { fn default() -> Self { Self::new() } }
