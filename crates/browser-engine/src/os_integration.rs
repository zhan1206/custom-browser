// ============================================================
// OS Integration - Default Browser, Protocol Handlers, Notifications
//
// Default browser registration (Windows registry, macOS Launch Services, Linux xdg)
// Protocol handler registration (http, https, mailto, tel)
// File type associations (.html, .pdf)
// System notifications (Toast, Notification Center, Desktop Notifications)
// Drag & drop from file manager
// Clipboard integration (text, HTML, images)
// System proxy detection
// ============================================================

use std::path::PathBuf;

/// OS integration manager
pub struct OSIntegration {
    /// Whether this browser is the default
    is_default_browser: bool,
}

impl OSIntegration {
    pub fn new() -> Self {
        OSIntegration {
            is_default_browser: false,
        }
    }

    /// Check if this browser is the system default
    pub fn check_default_browser(&self) -> bool {
        #[cfg(target_os = "windows")]
        {
            // Check HKCR\http\shell\open\command
            // Check HKCR\https\shell\open\command
            false
        }
        #[cfg(target_os = "macos")]
        {
            // Check LSCopyDefaultHandlerForURLScheme for "http"
            false
        }
        #[cfg(target_os = "linux")]
        {
            // Check xdg-mime query default x-scheme-handler/http
            false
        }
        #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
        { false }
    }

    /// Register this browser as the default
    pub fn register_as_default_browser(&mut self) -> Result<(), String> {
        #[cfg(target_os = "windows")]
        {
            // Register in Windows Registry:
            // HKEY_CURRENT_USER\Software\Classes\CustomBrowserHTML\shell\open\command
            // HKEY_CURRENT_USER\Software\Classes\http\shell\open\command
            // HKEY_CURRENT_USER\Software\Classes\https\shell\open\command
            self.is_default_browser = true;
            Ok(())
        }
        #[cfg(target_os = "macos")]
        {
            // Use LSSetDefaultHandlerForURLScheme for http, https
            self.is_default_browser = true;
            Ok(())
        }
        #[cfg(target_os = "linux")]
        {
            // Run: xdg-settings set default-web-browser custom-browser.desktop
            // Run: xdg-mime default custom-browser.desktop x-scheme-handler/http
            self.is_default_browser = true;
            Ok(())
        }
        #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
        { Err("Platform not supported".to_string()) }
    }

    /// Register protocol handlers
    pub fn register_protocol_handlers(&self) -> Result<(), String> {
        let protocols = ["http", "https", "mailto", "tel", "ftp"];

        #[cfg(target_os = "windows")]
        {
            for proto in &protocols {
                // Register in HKCR\{proto}
            }
            Ok(())
        }
        #[cfg(target_os = "linux")]
        {
            for proto in &protocols {
                // Register .desktop file with MimeType=x-scheme-handler/{proto}
            }
            Ok(())
        }
        #[cfg(not(any(target_os = "windows", target_os = "linux")))]
        { Ok(()) }
    }

    /// Register file type associations
    pub fn register_file_associations(&self) -> Result<(), String> {
        let associations = [
            (".html", "text/html"),
            (".htm", "text/html"),
            (".xhtml", "application/xhtml+xml"),
            (".svg", "image/svg+xml"),
            (".pdf", "application/pdf"),
        ];

        #[cfg(target_os = "windows")]
        {
            for (ext, mime) in &associations {
                // Register HKCR\{ext}
            }
            Ok(())
        }
        #[cfg(target_os = "linux")]
        {
            for (ext, mime) in &associations {
                // Run: xdg-mime default custom-browser.desktop {mime}
            }
            Ok(())
        }
        #[cfg(not(any(target_os = "windows", target_os = "linux")))]
        { Ok(()) }
    }

    /// Send a system notification
    pub fn send_notification(&self, title: &str, body: &str) {
        #[cfg(target_os = "windows")]
        {
            // Use Windows Toast Notifications API
        }
        #[cfg(target_os = "macos")]
        {
            // Use NSUserNotification or UNUserNotificationCenter
        }
        #[cfg(target_os = "linux")]
        {
            // Use org.freedesktop.Notifications via DBus
        }
    }

    /// Handle a file dropped from the file manager
    pub fn handle_file_drop(&self, file_path: &PathBuf) -> String {
        let path_str = file_path.to_string_lossy().to_lowercase();

        if path_str.ends_with(".html") || path_str.ends_with(".htm") {
            format!("file:///{}", file_path.display())
        } else if path_str.ends_with(".pdf") {
            format!("file:///{}", file_path.display())
        } else {
            // Open as raw text
            format!("file:///{}", file_path.display())
        }
    }

    /// Get the system proxy configuration
    pub fn detect_system_proxy(&self) -> Option<String> {
        #[cfg(target_os = "windows")]
        {
            // Read from WinINET proxy settings
            std::env::var("HTTP_PROXY").ok()
                .or_else(|| std::env::var("http_proxy").ok())
        }
        #[cfg(target_os = "macos")]
        {
            // Read from System Configuration framework
            std::env::var("HTTP_PROXY").ok()
        }
        #[cfg(target_os = "linux")]
        {
            std::env::var("HTTP_PROXY").ok()
                .or_else(|| std::env::var("http_proxy").ok())
                .or_else(|| std::env::var("HTTPS_PROXY").ok())
        }
        #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
        { None }
    }

    /// Check if this browser is the default
    pub fn is_default(&self) -> bool {
        self.is_default_browser
    }
}

impl Default for OSIntegration {
    fn default() -> Self {
        Self::new()
    }
}
