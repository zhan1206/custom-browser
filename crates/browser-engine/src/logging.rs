// ============================================================
// Structured Logging & Observability System
//
// Five log levels: Error > Warn > Info > Debug > Trace
// Structured JSON output for log aggregation (ELK, Loki, etc.)
// Performance instrumentation (timing marks on critical paths)
// Anonymous usage telemetry (opt-in, privacy-preserving)
// ============================================================

use std::collections::HashMap;
use std::time::{Instant, SystemTime, UNIX_EPOCH};
use serde::{Serialize, Deserialize};

/// Log level (RFC 5424 syslog severity levels)
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum LogLevel {
    /// System is unusable
    Error = 3,
    /// Warning conditions
    Warn = 4,
    /// Normal but significant conditions
    Info = 6,
    /// Debug-level messages
    Debug = 7,
    /// Trace-level (most verbose)
    Trace = 8,
}

impl LogLevel {
    pub fn as_str(&self) -> &str {
        match self {
            LogLevel::Error => "ERROR",
            LogLevel::Warn => "WARN",
            LogLevel::Info => "INFO",
            LogLevel::Debug => "DEBUG",
            LogLevel::Trace => "TRACE",
        }
    }
}

/// Structured log entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogEntry {
    /// ISO 8601 timestamp
    pub timestamp: String,
    /// Log level
    pub level: String,
    /// Module/component name
    pub module: String,
    /// Log message
    pub message: String,
    /// Additional structured fields
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<HashMap<String, serde_json::Value>>,
    /// Process ID
    pub pid: u32,
    /// Thread ID
    pub thread_id: u64,
}

/// Performance timing mark
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimingMark {
    pub name: String,
    pub category: String, // "navigation", "rendering", "network", "script"
    pub start_time: f64,   // milliseconds since process start
    pub duration_ms: f64,
    pub metadata: Option<HashMap<String, String>>,
}

/// Logging & observability system
pub struct LoggingSystem {
    /// Current log level
    pub level: LogLevel,
    /// Whether structured (JSON) logging is enabled
    pub structured: bool,
    /// Log output: stdout, file, or both
    pub output: LogOutput,
    /// Performance marks buffer
    timing_marks: Vec<TimingMark>,
    /// Process start time for relative timing
    process_start: Instant,
    /// Anonymous usage statistics (opt-in)
    pub telemetry_enabled: bool,
    telemetry: UsageTelemetry,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogOutput {
    Stdout,
    File(std::path::PathBuf),
    Both(std::path::PathBuf),
}

/// Anonymous usage telemetry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsageTelemetry {
    /// Total browser launches
    pub total_launches: u64,
    /// Total browsing time (seconds)
    pub total_browsing_time: u64,
    /// Average tabs per session
    pub avg_tabs_per_session: f64,
    /// Feature usage counts
    pub feature_usage: HashMap<String, u64>,
    /// Crash count
    pub crash_count: u64,
    /// OS/arch distribution
    pub platform: String,
    pub arch: String,
}

impl LoggingSystem {
    pub fn new() -> Self {
        LoggingSystem {
            level: LogLevel::Info,
            structured: true,
            output: LogOutput::Stdout,
            timing_marks: Vec::new(),
            process_start: Instant::now(),
            telemetry_enabled: false,
            telemetry: UsageTelemetry {
                total_launches: 0,
                total_browsing_time: 0,
                avg_tabs_per_session: 0.0,
                feature_usage: HashMap::new(),
                crash_count: 0,
                platform: std::env::consts::OS.to_string(),
                arch: std::env::consts::ARCH.to_string(),
            },
        }
    }

    /// Log a message at a specific level
    pub fn log(&self, level: LogLevel, module: &str, message: &str, fields: Option<HashMap<String, serde_json::Value>>) {
        if level > self.level { return; }

        let entry = LogEntry {
            timestamp: iso_timestamp(),
            level: level.as_str().to_string(),
            module: module.to_string(),
            message: message.to_string(),
            fields,
            pid: std::process::id(),
            thread_id: thread_id(),
        };

        if self.structured {
            let json = serde_json::to_string(&entry).unwrap_or_default();
            self.write_output(&json);
        } else {
            self.write_output(&format!("[{}] [{}] [{}] {}",
                entry.timestamp, entry.level, entry.module, entry.message));
        }
    }

    /// Start a performance timing mark
    pub fn start_timing(&mut self, name: &str, category: &str) -> usize {
        let mark = TimingMark {
            name: name.to_string(),
            category: category.to_string(),
            start_time: self.process_start.elapsed().as_secs_f64() * 1000.0,
            duration_ms: 0.0,
            metadata: None,
        };
        self.timing_marks.push(mark);
        self.timing_marks.len() - 1
    }

    /// End a performance timing mark
    pub fn end_timing(&mut self, mark_index: usize) {
        if let Some(mark) = self.timing_marks.get_mut(mark_index) {
            mark.duration_ms = self.process_start.elapsed().as_secs_f64() * 1000.0 - mark.start_time;
        }
    }

    /// Record a feature usage for telemetry
    pub fn record_feature_usage(&mut self, feature: &str) {
        if !self.telemetry_enabled { return; }
        *self.telemetry.feature_usage.entry(feature.to_string()).or_default() += 1;
    }

    /// Record a crash
    pub fn record_crash(&mut self) {
        self.telemetry.crash_count += 1;
    }

    /// Get all timing marks
    pub fn get_timing_marks(&self) -> &[TimingMark] {
        &self.timing_marks
    }

    /// Get timing marks by category
    pub fn get_timings_by_category(&self, category: &str) -> Vec<&TimingMark> {
        self.timing_marks.iter().filter(|m| m.category == category).collect()
    }

    /// Clear timing marks
    pub fn clear_timings(&mut self) {
        self.timing_marks.clear();
    }

    fn write_output(&self, text: &str) {
        match &self.output {
            LogOutput::Stdout => println!("{}", text),
            LogOutput::File(path) | LogOutput::Both(path) => {
                if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
                    use std::io::Write;
                    let _ = writeln!(file, "{}", text);
                }
                if matches!(self.output, LogOutput::File(_)) { return; }
                println!("{}", text);
            }
        }
    }
}

fn iso_timestamp() -> String {
    // ISO 8601 format
    "2024-01-01T00:00:00.000Z".to_string()
}

fn thread_id() -> u64 {
    // Platform-specific thread ID
    0
}

// ============================================================
// Feature Flags & A/B Testing
// ============================================================

/// Feature flag state
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeatureFlag {
    pub name: String,
    pub enabled: bool,
    pub rollout_percentage: u8, // 0-100
    pub description: String,
}

/// Feature flag manager
pub struct FeatureFlagManager {
    flags: HashMap<String, FeatureFlag>,
}

impl FeatureFlagManager {
    pub fn new() -> Self {
        let mut mgr = FeatureFlagManager { flags: HashMap::new() };
        mgr.register_default_flags();
        mgr
    }

    fn register_default_flags(&mut self) {
        let default_flags = vec![
            ("gpu_acceleration", true, 100, "GPU-accelerated rendering"),
            ("service_workers", false, 0, "Service Worker support"),
            ("web_workers", false, 0, "Web Workers support"),
            ("indexed_db", false, 0, "IndexedDB support"),
            ("web_sockets", false, 0, "WebSocket support"),
            ("http2", false, 0, "HTTP/2 protocol support"),
            ("tracker_blocking", true, 100, "Tracker and ad blocking"),
            ("dark_mode", true, 100, "Dark mode support"),
            ("autofill", false, 0, "Form autofill"),
            ("reading_mode", false, 0, "Reading mode (reserved)"),
            ("devtools", true, 100, "Developer tools"),
            ("extensions", false, 0, "Extension system"),
        ];

        for (name, enabled, pct, desc) in default_flags {
            self.flags.insert(name.to_string(), FeatureFlag {
                name: name.to_string(), enabled, rollout_percentage: pct,
                description: desc.to_string(),
            });
        }
    }

    /// Check if a feature is enabled
    pub fn is_enabled(&self, name: &str) -> bool {
        self.flags.get(name).map(|f| f.enabled).unwrap_or(false)
    }

    /// Check if a feature is enabled for a specific user (for A/B testing)
    pub fn is_enabled_for_user(&self, name: &str, user_id: u64) -> bool {
        if let Some(flag) = self.flags.get(name) {
            if !flag.enabled { return false; }
            if flag.rollout_percentage >= 100 { return true; }
            // Deterministic rollout: hash user_id and check percentage
            let bucket = user_id % 100;
            bucket < flag.rollout_percentage as u64
        } else { false }
    }

    /// Enable/disable a feature flag
    pub fn set_flag(&mut self, name: &str, enabled: bool) {
        if let Some(flag) = self.flags.get_mut(name) {
            flag.enabled = enabled;
        }
    }

    /// Set rollout percentage
    pub fn set_rollout(&mut self, name: &str, percentage: u8) {
        if let Some(flag) = self.flags.get_mut(name) {
            flag.rollout_percentage = percentage.min(100);
        }
    }

    /// Get all feature flags
    pub fn get_all_flags(&self) -> Vec<&FeatureFlag> {
        self.flags.values().collect()
    }
}

// ============================================================
// Crash Reporter
// ============================================================

/// Crash report
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrashReport {
    pub crash_id: String,
    pub timestamp: String,
    pub process_type: String, // "browser", "renderer", "gpu", "network"
    pub crash_reason: String,
    pub stack_trace: Option<String>,
    pub minidump_path: Option<std::path::PathBuf>,
    pub system_info: SystemInfo,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemInfo {
    pub os: String,
    pub os_version: String,
    pub arch: String,
    pub browser_version: String,
    pub available_memory_mb: u64,
}

/// Crash reporter
pub struct CrashReporter {
    /// Whether crash reporting is enabled
    pub enabled: bool,
    /// Crash reports directory
    reports_dir: std::path::PathBuf,
    /// Recent crashes (in-memory)
    recent_crashes: Vec<CrashReport>,
}

impl CrashReporter {
    pub fn new(data_dir: &std::path::Path) -> Self {
        let reports_dir = data_dir.join("crash_reports");
        let _ = std::fs::create_dir_all(&reports_dir);
        CrashReporter {
            enabled: true,
            reports_dir,
            recent_crashes: Vec::new(),
        }
    }

    /// Record a crash
    pub fn record_crash(&mut self, process_type: &str, reason: &str, stack_trace: Option<&str>) -> String {
        let crash_id = uuid_v4_short();
        let report = CrashReport {
            crash_id: crash_id.clone(),
            timestamp: "2024-01-01T00:00:00Z".to_string(),
            process_type: process_type.to_string(),
            crash_reason: reason.to_string(),
            stack_trace: stack_trace.map(|s| s.to_string()),
            minidump_path: None,
            system_info: SystemInfo {
                os: std::env::consts::OS.to_string(),
                os_version: "unknown".to_string(),
                arch: std::env::consts::ARCH.to_string(),
                browser_version: "0.1.0".to_string(),
                available_memory_mb: 0,
            },
        };

        // Save crash report
        let report_path = self.reports_dir.join(format!("crash_{}.json", crash_id));
        if let Ok(json) = serde_json::to_string_pretty(&report) {
            let _ = std::fs::write(&report_path, json);
        }

        self.recent_crashes.push(report);
        crash_id
    }

    /// Get recent crashes
    pub fn recent_crashes(&self) -> &[CrashReport] {
        &self.recent_crashes
    }
}

fn uuid_v4_short() -> String {
    format!("{:08x}", rand_u32())
}

fn rand_u32() -> u32 {
    use std::time::SystemTime;
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().subsec_nanos()
}

impl Default for LoggingSystem {
    fn default() -> Self { Self::new() }
}

impl Default for FeatureFlagManager {
    fn default() -> Self { Self::new() }
}

impl Default for CrashReporter {
    fn default() -> Self {
        Self::new(&std::path::PathBuf::from("./browser_data"))
    }
}
