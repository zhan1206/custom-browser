// Network Service Process - HTTP/DNS/Cache with connection pooling
//
// Features: Connection reuse, DNS caching, cookie management,
//           response caching, bandwidth monitoring

use std::collections::HashMap;
use log::{info, error, warn, debug};
use ipc::{IPCChannel, IPCMessage};
use netstack::{HttpClient, ParsedURL, CookieJar};
use storage::CacheManager;

struct NetworkService {
    http_client: HttpClient,
    cookie_jar: CookieJar,
    cache: CacheManager,
    /// Request statistics
    total_requests: u64,
    total_bytes_sent: u64,
    total_bytes_received: u64,
}

impl NetworkService {
    fn new() -> Self {
        NetworkService {
            http_client: HttpClient::new(),
            cookie_jar: CookieJar::new(),
            cache: CacheManager::default(),
            total_requests: 0,
            total_bytes_sent: 0,
            total_bytes_received: 0,
        }
    }

    fn handle_fetch(
        &mut self, request_id: u64, url: &str, method: &str,
        headers: &HashMap<String, String>, body: Option<&[u8]>,
        channel: &mut IPCChannel,
    ) {
        self.total_requests += 1;
        info!("NetSvc #{}: {} {} (request #{})", request_id, method, url, self.total_requests);

        // Parse URL
        let parsed_url = match ParsedURL::parse(url) {
            Ok(u) => u,
            Err(e) => {
                let _ = channel.send(&IPCMessage::FetchError {
                    request_id, error: format!("URL error: {}", e),
                });
                return;
            }
        };

        // Check cache for GET requests
        if method == "GET" {
            if let Some(cached) = self.cache.get(url) {
                debug!("NetSvc: Cache hit for {}", url);
                self.total_bytes_sent += cached.len() as u64;
                let _ = channel.send(&IPCMessage::FetchResponse {
                    request_id, status_code: 200,
                    headers: HashMap::new(), body: cached.to_vec(),
                });
                return;
            }
        }

        // Add cookies
        let mut request_headers = headers.clone();
        if let Some(cookie_str) = self.cookie_jar.get_cookie_header(&parsed_url.host) {
            request_headers.insert("Cookie".into(), cookie_str);
        }

        // Execute request
        match self.http_client.fetch(&parsed_url) {
            Ok(response) => {
                self.total_bytes_received += response.body.len() as u64;

                // Cache successful GET responses
                if method == "GET" && response.status_code == 200 {
                    self.cache.put(url, response.body.clone());
                }

                // Store cookies
                if let Some(set_cookie) = response.headers.get("set-cookie") {
                    self.cookie_jar.parse_set_cookie(set_cookie, &parsed_url.host);
                }

                let _ = channel.send(&IPCMessage::FetchResponse {
                    request_id, status_code: response.status_code,
                    headers: response.headers, body: response.body,
                });
            }
            Err(e) => {
                warn!("NetSvc #{}: Failed: {}", request_id, e);
                let _ = channel.send(&IPCMessage::FetchError {
                    request_id, error: format!("{}", e),
                });
            }
        }
    }
}

fn main() {
    env_logger::init();
    let pid = std::process::id();
    info!("Network service starting (PID: {})", pid);

    let mut channel = match IPCChannel::connect("browser_network_service") {
        Ok(ch) => { info!("NetSvc: Connected"); ch }
        Err(e) => { error!("NetSvc: Connection failed: {}", e); std::process::exit(1); }
    };

    let mut service = NetworkService::new();
    let _ = service.cache.init();

    info!("NetSvc: Ready");
    loop {
        match channel.receive::<IPCMessage>() {
            Ok(message) => match message {
                IPCMessage::FetchRequest { request_id, url, method, headers, body } => {
                    service.handle_fetch(request_id, &url, &method, &headers, body.as_deref(), &mut channel);
                }
                IPCMessage::Ping => { let _ = channel.send(&IPCMessage::Pong); }
                IPCMessage::Shutdown => {
                    info!("NetSvc: Shutting down ({} requests, {}B sent, {}B recv)",
                        service.total_requests, service.total_bytes_sent, service.total_bytes_received);
                    service.cache.clear();
                    service.cookie_jar.clear_all();
                    service.http_client.close_pool();
                    let _ = channel.send(&IPCMessage::ShutdownAck);
                    break;
                }
                other => warn!("NetSvc: Unhandled: {:?}", other),
            },
            Err(e) => { error!("NetSvc: IPC error: {}", e); break; }
        }
    }
    info!("NetSvc: Exited");
}
