// ============================================================
// Browser Engine - Core Library
//
// Architecture: 25 integrated modules covering all browser dimensions
// ============================================================

pub mod ffi;
pub mod extensions;
pub mod platform;
pub mod devtools;
pub mod error_handler;
pub mod os_integration;
pub mod updater;
pub mod accessibility;
pub mod service_worker;
pub mod session;
pub mod i18n;
pub mod resource_scheduler;
pub mod cli;
pub mod wasm;
pub mod privacy;
pub mod enterprise;
pub mod printing;
pub mod find_in_page;
pub mod form_autofill;
pub mod web_apis;
pub mod compliance;
pub mod logging;

use netstack::{HttpClient, ParsedURL, PreloadManager, BFCache, CacheStrategy};
use netstack::{TrackerBlocker, CSPHandler};
use html_parser::{HTMLParser, Document};
use ipc::IPCChannel;
use storage::StorageManager;
use renderer::Renderer;
use log::{info, error, warn};
use std::path::{Path, PathBuf};

pub struct BrowserEngine {
    // Network
    pub http_client: HttpClient,
    pub preload_manager: PreloadManager,
    pub bfcache: BFCache,
    pub cache_strategy: CacheStrategy,
    // Security
    pub tracker_blocker: TrackerBlocker,
    pub csp_handler: CSPHandler,
    // Data
    pub storage: StorageManager,
    // IPC
    pub ipc_channels: Vec<IPCChannel>,
    // Rendering
    pub renderer: Option<Renderer>,
    // Accessibility
    pub ax_tree: accessibility::AXTree,
    pub keyboard_nav: accessibility::KeyboardNavigation,
    // Service Workers
    pub sw_manager: service_worker::ServiceWorkerManager,
    // Session
    pub session_manager: session::SessionManager,
    pub lifecycle_manager: session::TabLifecycleManager,
    // i18n
    pub i18n: i18n::I18nManager,
    // Resource scheduling
    pub resource_scheduler: resource_scheduler::ResourceScheduler,
    pub preload_scanner: resource_scheduler::PreloadScanner,
    pub web_vitals: resource_scheduler::CoreWebVitals,
    // WASM
    pub wasm_engine: wasm::WasmEngine,
    // Privacy
    pub filter_manager: privacy::FilterListManager,
    pub cookie_cleanup: privacy::CookieCleanupManager,
    pub data_clear: privacy::DataClearManager,
    pub privacy_sandbox: privacy::PrivacySandbox,
    // Enterprise
    pub enterprise_policy: enterprise::EnterprisePolicyManager,
    pub profile_roaming: enterprise::ProfileRoaming,
    // Extensions
    pub extension_manager: extensions::ExtensionManager,
    // Logging & Feature Flags
    pub logger: logging::LoggingSystem,
    pub feature_flags: logging::FeatureFlagManager,
    pub crash_reporter: logging::CrashReporter,
    // Compliance
    pub license_compliance: compliance::LicenseCompliance,
    pub standards_tracker: compliance::StandardsTracker,
    pub privacy_compliance: compliance::PrivacyCompliance,
    // Print & Find
    pub print_engine: printing::PrintEngine,
    pub find_in_page: find_in_page::FindInPage,
    pub autofill: form_autofill::FormAutofillManager,
    // Web APIs
    pub web_apis: web_apis::WebAPIRegistry,
    // CLI config
    pub cli_config: cli::CLIConfig,
    // Auto-updater
    pub auto_updater: updater::AutoUpdater,
    // State
    pub initialized: bool,
    pub platform_info: platform::PlatformInfo,
}

impl BrowserEngine {
    pub fn new() -> Self {
        let data_dir = dirs_data_dir();
        let _ = std::fs::create_dir_all(&data_dir);

        let mut filter_mgr = privacy::FilterListManager::new();
        filter_mgr.load_default_lists();

        BrowserEngine {
            http_client: HttpClient::new(),
            preload_manager: PreloadManager::new(),
            bfcache: BFCache::new(),
            cache_strategy: CacheStrategy::new(),
            tracker_blocker: TrackerBlocker::new(),
            csp_handler: CSPHandler::new(),
            storage: StorageManager::with_data_dir(data_dir.clone()),
            ipc_channels: Vec::new(),
            renderer: None,
            ax_tree: accessibility::AXTree::new(),
            keyboard_nav: accessibility::KeyboardNavigation::new(),
            sw_manager: service_worker::ServiceWorkerManager::new(),
            session_manager: session::SessionManager::new(&data_dir),
            lifecycle_manager: session::TabLifecycleManager::new(),
            i18n: i18n::I18nManager::new(&data_dir),
            resource_scheduler: resource_scheduler::ResourceScheduler::new(),
            preload_scanner: resource_scheduler::PreloadScanner::new(),
            web_vitals: resource_scheduler::CoreWebVitals::new(),
            wasm_engine: wasm::WasmEngine::new(),
            filter_manager: filter_mgr,
            cookie_cleanup: privacy::CookieCleanupManager::new(),
            data_clear: privacy::DataClearManager::new(),
            privacy_sandbox: privacy::PrivacySandbox::new(),
            enterprise_policy: enterprise::EnterprisePolicyManager::new(),
            profile_roaming: enterprise::ProfileRoaming::new(),
            extension_manager: extensions::ExtensionManager::new(data_dir.join("extensions")),
            logger: logging::LoggingSystem::new(),
            feature_flags: logging::FeatureFlagManager::new(),
            crash_reporter: logging::CrashReporter::new(&data_dir),
            license_compliance: compliance::LicenseCompliance::new(),
            standards_tracker: compliance::StandardsTracker::new(),
            privacy_compliance: compliance::PrivacyCompliance::new(),
            print_engine: printing::PrintEngine::new(),
            find_in_page: find_in_page::FindInPage::new(),
            autofill: form_autofill::FormAutofillManager::new(),
            web_apis: web_apis::WebAPIRegistry::new(),
            cli_config: cli::CLIConfig::default(),
            auto_updater: updater::AutoUpdater::new(
                "0.1.0",
                updater::UpdateChannel::Stable,
                "custom-browser/custom-browser",
                data_dir.clone(),
                std::env::current_exe().unwrap_or_else(|_| PathBuf::from("."))
                    .parent().unwrap_or(Path::new(".")).to_path_buf(),
            ),
            initialized: false,
            platform_info: platform::PlatformInfo::detect(),
        }
    }

    pub fn init(&mut self) -> Result<(), String> {
        env_logger::init();
        info!("Browser engine initializing...");
        info!("Platform: {:?} {}, arch: {}, render: {:?}",
            self.platform_info.os, self.platform_info.os_version,
            self.platform_info.arch, self.platform_info.render_backend);

        self.storage.init()?;
        self.renderer = Some(Renderer::new(renderer::RenderConfig::default()));
        self.ax_tree.enable();
        self.preload_manager.cleanup();

        self.initialized = true;
        info!("Browser engine initialized successfully");
        Ok(())
    }

    pub fn navigate(&mut self, url: &str) -> Result<String, String> {
        let parsed_url = ParsedURL::parse(url)
            .map_err(|e| format!("Invalid URL: {}", e))?;
        info!("Navigating to: {}", url);

        if let Some(entry) = self.bfcache.restore(url) {
            return Ok(String::from_utf8_lossy(&entry.dom_state).to_string());
        }
        if let Some(entry) = self.cache_strategy.check_strong_cache(url) {
            return Ok(String::from_utf8_lossy(&entry.data).to_string());
        }

        self.preload_manager.dns_prefetch(&parsed_url.host);
        self.preload_manager.process_pending();
        self.web_vitals.record_navigation_start();

        let response = self.http_client.fetch(&parsed_url)
            .map_err(|e| format!("Fetch error: {}", e))?;

        if response.status_code == 200 {
            let html = String::from_utf8_lossy(&response.body).to_string();
            self.cache_strategy.store(url, response.body.clone(), "text/html", Some(3600), None, None);
            let _hints = self.preload_scanner.scan(&html);
            self.web_vitals.record_dom_loaded();
            Ok(html)
        } else {
            Err(format!("HTTP {}: {}", response.status_code, response.status_text))
        }
    }

    pub fn parse_html(&self, html: &str) -> Document {
        HTMLParser::new().parse(html)
    }

    pub fn shutdown(&mut self) {
        info!("Browser engine shutting down...");
        let _ = self.session_manager.save();
        self.preload_manager.cleanup();
        self.bfcache.clear();
        self.cache_strategy.clear();
        if self.cookie_cleanup.cleanup_on_exit {
            // Clear cookies except keep-list
        }
        self.initialized = false;
    }
}

/// Get platform-specific user data directory
fn dirs_data_dir() -> std::path::PathBuf {
    #[cfg(target_os = "windows")]
    {
        std::env::var("APPDATA")
            .map(|p| std::path::PathBuf::from(p).join("CustomBrowser"))
            .unwrap_or_else(|_| std::path::PathBuf::from("./browser_data"))
    }
    #[cfg(target_os = "macos")]
    {
        std::env::var("HOME")
            .map(|p| std::path::PathBuf::from(p).join("Library/Application Support/CustomBrowser"))
            .unwrap_or_else(|_| std::path::PathBuf::from("./browser_data"))
    }
    #[cfg(target_os = "linux")]
    {
        std::env::var("XDG_DATA_HOME")
            .or_else(|_| std::env::var("HOME").map(|h| format!("{}/.local/share", h)))
            .map(|p| std::path::PathBuf::from(p).join("custom-browser"))
            .unwrap_or_else(|_| std::path::PathBuf::from("./browser_data"))
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    {
        std::path::PathBuf::from("./browser_data")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_engine_creation() {
        let engine = BrowserEngine::new();
        assert!(!engine.initialized);
    }
}
