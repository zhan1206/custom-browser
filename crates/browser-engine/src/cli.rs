// ============================================================
// Command-Line Interface & Headless Mode
//
// Supported flags:
//   --headless            Run without GUI (for automation/CI)
//   --url <url>           Open URL on startup
//   --private             Start in private browsing mode
//   --proxy <url>         Use proxy server
//   --disable-sandbox     Disable renderer sandbox (dev only)
//   --remote-debugging-port <port>  Enable remote DevTools
//   --user-data-dir <dir> Custom user data directory
//   --log-level <level>   Set log verbosity (error/warn/info/debug/trace)
//   --no-first-run        Skip first-run wizard
//   --disable-extensions  Disable all extensions
//   --lang <lang>         Set UI language
// ============================================================

use std::path::PathBuf;

/// Command-line arguments configuration
#[derive(Debug, Clone)]
pub struct CLIConfig {
    /// Run in headless mode (no GUI)
    pub headless: bool,
    /// Initial URL to open
    pub start_url: Option<String>,
    /// Start in private/incognito mode
    pub private_mode: bool,
    /// Proxy server URL
    pub proxy: Option<String>,
    /// Disable renderer sandbox
    pub disable_sandbox: bool,
    /// Remote debugging port
    pub remote_debugging_port: Option<u16>,
    /// Custom user data directory
    pub user_data_dir: Option<PathBuf>,
    /// Log level
    pub log_level: LogLevel,
    /// Skip first-run wizard
    pub no_first_run: bool,
    /// Disable extensions
    pub disable_extensions: bool,
    /// UI language override
    pub language: Option<String>,
    /// Discard stale session (don't restore)
    pub fresh_session: bool,
    /// App mode (single-site browser)
    pub app_mode_url: Option<String>,
    /// Disable GPU acceleration
    pub disable_gpu: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogLevel {
    Error,
    Warn,
    Info,
    Debug,
    Trace,
}

impl LogLevel {
    pub fn as_str(&self) -> &str {
        match self {
            LogLevel::Error => "error",
            LogLevel::Warn => "warn",
            LogLevel::Info => "info",
            LogLevel::Debug => "debug",
            LogLevel::Trace => "trace",
        }
    }
}

impl Default for CLIConfig {
    fn default() -> Self {
        CLIConfig {
            headless: false,
            start_url: None,
            private_mode: false,
            proxy: None,
            disable_sandbox: false,
            remote_debugging_port: None,
            user_data_dir: None,
            log_level: LogLevel::Info,
            no_first_run: false,
            disable_extensions: false,
            language: None,
            fresh_session: false,
            app_mode_url: None,
            disable_gpu: false,
        }
    }
}

/// Parse command-line arguments into CLIConfig
pub struct CLIParser;

impl CLIParser {
    /// Parse a vector of arguments (std::env::args style)
    pub fn parse(args: &[String]) -> CLIConfig {
        let mut config = CLIConfig::default();
        let mut i = 1; // Skip program name

        while i < args.len() {
            match args[i].as_str() {
                "--headless" => config.headless = true,
                "--private" | "--incognito" => config.private_mode = true,
                "--disable-sandbox" => config.disable_sandbox = true,
                "--no-first-run" => config.no_first_run = true,
                "--disable-extensions" => config.disable_extensions = true,
                "--disable-gpu" => config.disable_gpu = true,
                "--fresh-session" => config.fresh_session = true,

                "--url" | "-u" => {
                    i += 1;
                    if i < args.len() { config.start_url = Some(args[i].clone()); }
                }
                "--proxy" => {
                    i += 1;
                    if i < args.len() { config.proxy = Some(args[i].clone()); }
                }
                "--remote-debugging-port" => {
                    i += 1;
                    if i < args.len() {
                        config.remote_debugging_port = args[i].parse().ok();
                    }
                }
                "--user-data-dir" => {
                    i += 1;
                    if i < args.len() { config.user_data_dir = Some(PathBuf::from(&args[i])); }
                }
                "--log-level" => {
                    i += 1;
                    if i < args.len() {
                        config.log_level = match args[i].as_str() {
                            "error" => LogLevel::Error,
                            "warn" => LogLevel::Warn,
                            "info" => LogLevel::Info,
                            "debug" => LogLevel::Debug,
                            "trace" => LogLevel::Trace,
                            _ => LogLevel::Info,
                        };
                    }
                }
                "--lang" => {
                    i += 1;
                    if i < args.len() { config.language = Some(args[i].clone()); }
                }
                "--app" => {
                    i += 1;
                    if i < args.len() { config.app_mode_url = Some(args[i].clone()); }
                }

                // Help
                "--help" | "-h" => {
                    Self::print_help();
                    std::process::exit(0);
                }
                // Version
                "--version" | "-v" => {
                    println!("Custom Browser v{}", env!("CARGO_PKG_VERSION"));
                    std::process::exit(0);
                }

                // Unknown argument
                other => {
                    eprintln!("Warning: Unknown argument: {}", other);
                }
            }
            i += 1;
        }

        config
    }

    /// Print help message
    pub fn print_help() {
        println!(r#"Custom Browser v{}

Usage: browser [options] [url]

Options:
  --url, -u <url>               Open URL on startup
  --private, --incognito        Start in private browsing mode
  --headless                    Run without GUI (headless mode)
  --proxy <url>                 Use proxy server (e.g., http://127.0.0.1:8080)
  --disable-sandbox             Disable renderer sandbox (for debugging)
  --remote-debugging-port <p>   Enable remote DevTools on port
  --user-data-dir <dir>         Custom user data directory
  --log-level <level>           Set log level (error/warn/info/debug/trace)
  --no-first-run                Skip first-run wizard
  --disable-extensions          Disable all extensions
  --disable-gpu                 Disable GPU acceleration
  --lang <code>                 Set UI language (en, zh-CN, zh-TW, ja, ko, etc.)
  --app <url>                   Run in app mode (single-site browser)
  --fresh-session               Don't restore previous session
  --help, -h                    Show this help message
  --version, -v                 Show version information

Examples:
  browser --url https://example.com
  browser --private
  browser --headless --remote-debugging-port=9222
  browser --user-data-dir=/tmp/test-profile --disable-sandbox
  browser --lang=zh-CN
"#, env!("CARGO_PKG_VERSION"));
    }
}

/// Headless mode runner - executes browser operations without GUI
pub struct HeadlessRunner;

impl HeadlessRunner {
    /// Run the browser in headless mode
    pub fn run(config: &CLIConfig) -> Result<(), String> {
        println!("Custom Browser Headless Mode v{}", env!("CARGO_PKG_VERSION"));
        println!("----------------------------------------");

        // Initialize engine
        // browser_engine_init();

        // Navigate to URL if provided
        if let Some(ref url) = config.start_url {
            println!("Navigating to: {}", url);
            // let html = browser_engine_navigate(url);
            // println!("Page loaded: {} bytes", html.len());
        }

        // Enable remote debugging if port specified
        if let Some(port) = config.remote_debugging_port {
            println!("Remote debugging enabled on port {}", port);
            // Start WebSocket server for DevTools protocol
        }

        // Wait for completion or stdin EOF
        println!("Headless mode running. Press Ctrl+C to exit.");
        // In production, this would run the event loop

        Ok(())
    }
}
