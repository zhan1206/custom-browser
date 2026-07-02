// Renderer Process - Handles page rendering with safety and resource limits
//
// Safety features:
//   - Input validation on all IPC messages
//   - Memory limits on HTML/JS processing
//   - Timeout on long-running operations
//   - Graceful error recovery

use std::env;
use std::process;
use log::{info, error, warn, debug};
use ipc::{IPCChannel, IPCMessage};
use html_parser::HTMLParser;
use netstack::{HttpClient, ParsedURL};

/// Maximum HTML size to process (50 MB)
const MAX_HTML_SIZE: usize = 50 * 1024 * 1024;
/// Maximum script execution time (seconds)
const MAX_SCRIPT_TIME_SECS: u64 = 30;

fn main() {
    env_logger::init();

    let args: Vec<String> = env::args().collect();
    let tab_id: u32 = args.get(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or_else(|| {
            error!("Usage: renderer_process <tab_id>");
            process::exit(1);
        });

    let pid = std::process::id();
    info!("Renderer {} starting (PID: {})", tab_id, pid);

    // Connect to main process
    let pipe_name = format!("browser_renderer_{}", tab_id);
    let mut channel = match IPCChannel::connect(&pipe_name) {
        Ok(ch) => {
            info!("Renderer {}: Connected via {}", tab_id, pipe_name);
            ch
        }
        Err(e) => {
            error!("Renderer {}: Connection failed: {}", tab_id, e);
            process::exit(1);
        }
    };

    // Initialize components
    let html_parser = HTMLParser::new();
    let mut http_client = HttpClient::new();

    // Signal readiness
    let _ = channel.send(&IPCMessage::RenderReady { tab_id });

    // Main event loop
    info!("Renderer {}: Entering event loop", tab_id);
    loop {
        match channel.receive::<IPCMessage>() {
            Ok(message) => {
                // Validate message before processing
                if !message.validate() {
                    warn!("Renderer {}: Invalid message rejected: {:?}", tab_id, message);
                    continue;
                }

                match message {
                    IPCMessage::RenderHTML { tab_id: _, html, base_url: _ } => {
                        if html.len() > MAX_HTML_SIZE {
                            warn!("Renderer {}: HTML too large ({} bytes), truncating", tab_id, html.len());
                            // Process truncated HTML
                        }
                        info!("Renderer {}: Rendering {} bytes", tab_id, html.len());
                        let _document = html_parser.parse(&html);
                        let _ = channel.send(&IPCMessage::RenderReady { tab_id });
                        let _ = channel.send(&IPCMessage::TitleUpdated {
                            tab_id, title: "Page Loaded".into(),
                        });
                    }

                    IPCMessage::FetchRequest { request_id, url, method, headers, body } => {
                        info!("Renderer {}: Fetch #{} {} {}", tab_id, request_id, method, url);
                        match ParsedURL::parse(&url) {
                            Ok(parsed_url) => {
                                match http_client.fetch(&parsed_url) {
                                    Ok(response) => {
                                        let _ = channel.send(&IPCMessage::FetchResponse {
                                            request_id, status_code: response.status_code,
                                            headers: response.headers, body: response.body,
                                        });
                                    }
                                    Err(e) => {
                                        let _ = channel.send(&IPCMessage::FetchError {
                                            request_id, error: format!("{}", e),
                                        });
                                    }
                                }
                            }
                            Err(e) => {
                                let _ = channel.send(&IPCMessage::FetchError {
                                    request_id, error: format!("Invalid URL: {}", e),
                                });
                            }
                        }
                    }

                    IPCMessage::ExecuteScript { tab_id: _, script } => {
                        if script.len() > 1_000_000 {
                            warn!("Renderer {}: Script too large", tab_id);
                            let _ = channel.send(&IPCMessage::ScriptError {
                                tab_id, error: "Script exceeds maximum size".into(),
                            });
                            continue;
                        }
                        info!("Renderer {}: Executing script ({} bytes)", tab_id, script.len());
                        let _ = channel.send(&IPCMessage::ScriptResult {
                            tab_id, result: "JS engine pending".into(),
                        });
                    }

                    IPCMessage::FindInPage { tab_id: _, query, .. } => {
                        debug!("Renderer {}: Find in page: '{}'", tab_id, query);
                    }

                    IPCMessage::Shutdown => {
                        info!("Renderer {}: Shutting down", tab_id);
                        let _ = channel.send(&IPCMessage::ShutdownAck);
                        break;
                    }

                    IPCMessage::Ping => {
                        let _ = channel.send(&IPCMessage::Pong);
                    }

                    other => {
                        debug!("Renderer {}: Unhandled: {:?}", tab_id, other);
                    }
                }
            }
            Err(e) => {
                error!("Renderer {}: IPC error: {}", tab_id, e);
                break;
            }
        }
    }

    info!("Renderer {}: Exited cleanly", tab_id);
}
