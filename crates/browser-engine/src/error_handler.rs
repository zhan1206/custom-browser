// ============================================================
// Error Handling & Fault Tolerance
//
// Network timeouts, retry with exponential backoff
// Certificate error handling with user override
// HTML/CSS parser error recovery (graceful degradation)
// JS exception isolation (per-page error boundaries)
// OOM detection and mitigation
// Process crash recovery with tab restoration
// Page load timeout handling
// ============================================================

use std::time::{Duration, Instant};

/// Error severity levels
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorSeverity {
    /// Recoverable, user may not notice
    Info,
    /// Recoverable, user should be informed
    Warning,
    /// Recoverable with user action
    Error,
    /// Non-recoverable, may affect stability
    Critical,
    /// Fatal, requires process restart
    Fatal,
}

/// Error types that can occur
#[derive(Debug, Clone)]
pub enum BrowserError {
    NetworkTimeout { url: String, elapsed: Duration },
    ConnectionRefused { host: String, port: u16 },
    DNSResolutionFailed { host: String },
    CertificateError { host: String, reason: String, user_overridden: bool },
    ParseError { context: String, message: String },
    JSException { tab_id: u32, message: String, stack_trace: String },
    OutOfMemory { current_usage_mb: f64, limit_mb: f64 },
    RendererCrashed { tab_id: u32, reason: Option<String> },
    PageLoadTimeout { url: String, elapsed_secs: f64 },
    DiskFull { path: String, available_bytes: u64 },
    PermissionDenied { resource: String },
}

/// Retry configuration with exponential backoff
#[derive(Debug, Clone)]
pub struct RetryConfig {
    pub max_retries: u32,
    pub initial_delay_ms: u64,
    pub max_delay_ms: u64,
    pub backoff_multiplier: f64,
}

impl Default for RetryConfig {
    fn default() -> Self {
        RetryConfig {
            max_retries: 3,
            initial_delay_ms: 1000,
            max_delay_ms: 30000,
            backoff_multiplier: 2.0,
        }
    }
}

/// Error handler with retry and recovery logic
pub struct ErrorHandler {
    retry_config: RetryConfig,
    /// Certificate errors that user has chosen to override
    certificate_overrides: std::collections::HashSet<String>,
    /// Memory usage threshold for OOM warning (fraction of total)
    memory_warning_threshold: f64,
    /// Memory usage threshold for forced tab suspension
    memory_critical_threshold: f64,
    /// Page load timeout (seconds)
    page_load_timeout: f64,
}

impl ErrorHandler {
    pub fn new() -> Self {
        ErrorHandler {
            retry_config: RetryConfig::default(),
            certificate_overrides: std::collections::HashSet::new(),
            memory_warning_threshold: 0.7,
            memory_critical_threshold: 0.9,
            page_load_timeout: 30.0,
        }
    }

    /// Execute an operation with retry on failure
    pub fn retry_with_backoff<F, T, E>(
        &self,
        operation: F,
        should_retry: impl Fn(&E) -> bool,
    ) -> Result<T, E>
    where
        F: Fn() -> Result<T, E>,
    {
        let mut delay = self.retry_config.initial_delay_ms;
        let mut last_error = None;

        for attempt in 0..=self.retry_config.max_retries {
            match operation() {
                Ok(result) => return Ok(result),
                Err(e) => {
                    if attempt == self.retry_config.max_retries || !should_retry(&e) {
                        return Err(e);
                    }
                    last_error = Some(e);
                    std::thread::sleep(Duration::from_millis(delay));
                    delay = ((delay as f64) * self.retry_config.backoff_multiplier)
                        .min(self.retry_config.max_delay_ms as f64) as u64;
                }
            }
        }

        Err(last_error.unwrap())
    }

    /// Handle a certificate error
    pub fn handle_certificate_error(&mut self, host: &str, reason: &str) -> CertificateAction {
        // Check if user has previously overridden for this host
        if self.certificate_overrides.contains(host) {
            return CertificateAction::Proceed;
        }

        // Return the error for the UI to display
        CertificateAction::Prompt {
            host: host.to_string(),
            reason: reason.to_string(),
        }
    }

    /// User chose to proceed despite certificate error
    pub fn override_certificate_error(&mut self, host: &str) {
        self.certificate_overrides.insert(host.to_string());
    }

    /// Check memory usage and take action if needed
    pub fn check_memory_pressure(&self, used_mb: f64, total_mb: f64) -> MemoryAction {
        let ratio = used_mb / total_mb;
        if ratio >= self.memory_critical_threshold {
            MemoryAction::SuspendBackgroundTabs
        } else if ratio >= self.memory_warning_threshold {
            MemoryAction::WarnUser
        } else {
            MemoryAction::None
        }
    }

    /// Determine severity of a browser error
    pub fn error_severity(error: &BrowserError) -> ErrorSeverity {
        match error {
            BrowserError::NetworkTimeout { .. } => ErrorSeverity::Warning,
            BrowserError::ConnectionRefused { .. } => ErrorSeverity::Error,
            BrowserError::DNSResolutionFailed { .. } => ErrorSeverity::Warning,
            BrowserError::CertificateError { .. } => ErrorSeverity::Warning,
            BrowserError::ParseError { .. } => ErrorSeverity::Info,
            BrowserError::JSException { .. } => ErrorSeverity::Info,
            BrowserError::OutOfMemory { .. } => ErrorSeverity::Critical,
            BrowserError::RendererCrashed { .. } => ErrorSeverity::Critical,
            BrowserError::PageLoadTimeout { .. } => ErrorSeverity::Warning,
            BrowserError::DiskFull { .. } => ErrorSeverity::Critical,
            BrowserError::PermissionDenied { .. } => ErrorSeverity::Error,
        }
    }
}

/// Certificate error handling action
#[derive(Debug, Clone)]
pub enum CertificateAction {
    /// Block the connection (default)
    Block,
    /// Show a prompt to the user
    Prompt { host: String, reason: String },
    /// Proceed despite the error (user overrode)
    Proceed,
}

/// Memory pressure action
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoryAction {
    None,
    WarnUser,
    SuspendBackgroundTabs,
}

impl Default for ErrorHandler {
    fn default() -> Self {
        Self::new()
    }
}
