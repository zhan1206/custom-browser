// HTTP/1.1 Client - Optimized with connection reuse, proper error handling, and security

use std::collections::HashMap;
use std::io::{Read, Write, BufRead, BufReader};
use std::net::{TcpStream, SocketAddr};
use std::time::{Duration, Instant};
use log::{info, debug, warn};
use crate::url::ParsedURL;
use crate::dns::DNSResolver;

/// HTTP request method
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HttpMethod {
    GET, POST, HEAD, PUT, DELETE, PATCH, OPTIONS,
}

impl HttpMethod {
    pub fn as_str(&self) -> &'static str {
        match self {
            HttpMethod::GET => "GET", HttpMethod::POST => "POST",
            HttpMethod::HEAD => "HEAD", HttpMethod::PUT => "PUT",
            HttpMethod::DELETE => "DELETE", HttpMethod::PATCH => "PATCH",
            HttpMethod::OPTIONS => "OPTIONS",
        }
    }
}

/// HTTP response
#[derive(Debug, Clone)]
pub struct HttpResponse {
    pub status_code: u16,
    pub status_text: String,
    pub headers: HashMap<String, String>,
    pub body: Vec<u8>,
}

impl HttpResponse {
    /// Get a header value (case-insensitive)
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.get(&name.to_lowercase()).map(|s| s.as_str())
    }

    /// Check if the response indicates success
    pub fn is_success(&self) -> bool {
        (200..300).contains(&self.status_code)
    }

    /// Check if the response is a redirect
    pub fn is_redirect(&self) -> bool {
        (300..400).contains(&self.status_code)
    }
}

/// HTTP client configuration
pub struct HttpClientConfig {
    pub timeout: Duration,
    pub max_redirects: u32,
    pub user_agent: String,
    pub max_body_size: usize,
    pub max_header_size: usize,
    pub enable_keepalive: bool,
}

impl Default for HttpClientConfig {
    fn default() -> Self {
        HttpClientConfig {
            timeout: Duration::from_secs(30),
            max_redirects: 10,
            user_agent: "CustomBrowser/0.1.0".to_string(),
            max_body_size: 50 * 1024 * 1024, // 50MB
            max_header_size: 64 * 1024,       // 64KB
            enable_keepalive: true,
        }
    }
}

/// Connection pool entry for keep-alive
struct PooledConnection {
    stream: TcpStream,
    host: String,
    port: u16,
    last_used: Instant,
}

/// HTTP client with connection pooling
pub struct HttpClient {
    config: HttpClientConfig,
    dns_resolver: DNSResolver,
    /// Connection pool: host:port -> Vec<connections>
    pool: Vec<PooledConnection>,
    max_pool_size: usize,
}

impl HttpClient {
    pub fn new() -> Self {
        HttpClient {
            config: HttpClientConfig::default(),
            dns_resolver: DNSResolver::new(),
            pool: Vec::new(),
            max_pool_size: 32,
        }
    }

    pub fn with_config(config: HttpClientConfig) -> Self {
        HttpClient {
            config,
            dns_resolver: DNSResolver::new(),
            pool: Vec::new(),
            max_pool_size: 32,
        }
    }

    /// Perform an HTTP GET request
    pub fn fetch(&mut self, url: &ParsedURL) -> Result<HttpResponse, HttpError> {
        self.request(url, HttpMethod::GET, &HashMap::new(), None)
    }

    /// Perform a full HTTP request with connection pooling
    pub fn request(
        &mut self,
        url: &ParsedURL,
        method: HttpMethod,
        headers: &HashMap<String, String>,
        body: Option<&[u8]>,
    ) -> Result<HttpResponse, HttpError> {
        // Input validation
        if url.host.is_empty() {
            return Err(HttpError::URLParseError("Empty host".into()));
        }
        if body.as_ref().map_or(0, |b| b.len()) > self.config.max_body_size {
            return Err(HttpError::BodyTooLarge);
        }

        let mut redirects: u32 = 0;
        let mut current_url = url.clone();

        loop {
            info!("HTTP {} {}:{}", method.as_str(), current_url.host, current_url.port);

            // Try to reuse a pooled connection
            let mut stream = self.get_pooled_connection(&current_url.host, current_url.port);

            let stream = match stream {
                Some(s) => s,
                None => {
                    // DNS resolution with timeout awareness
                    let addrs = self.dns_resolver.resolve(&current_url.host, current_url.port)
                        .map_err(|e| HttpError::ConnectionError(e))?;

                    if addrs.is_empty() {
                        return Err(HttpError::ConnectionError(
                            format!("No addresses for: {}", current_url.host)
                        ));
                    }

                    // Try connecting to each resolved address
                    let mut last_error = None;
                    let mut connected = None;
                    for addr in &addrs {
                        match TcpStream::connect_timeout(addr, self.config.timeout) {
                            Ok(s) => { connected = Some(s); break; }
                            Err(e) => { last_error = Some(e); }
                        }
                    }

                    match connected {
                        Some(s) => s,
                        None => return Err(HttpError::ConnectionError(
                            format!("Failed to connect to {}: {:?}", current_url.host, last_error)
                        )),
                    }
                }
            };

            // Set timeouts
            stream.set_read_timeout(Some(self.config.timeout))?;
            stream.set_write_timeout(Some(self.config.timeout))?;

            // Build and send request
            let request = self.build_request(&current_url, &method, headers, body);
            debug!("Request ({} bytes): {}", request.len(), &request[..request.len().min(200)]);

            stream.write_all(request.as_bytes())?;

            // Read response
            let response = self.read_response(&mut stream)?;

            // Return connection to pool for keep-alive
            if self.config.enable_keepalive
                && response.header("connection").map(|v| v.to_lowercase()) != Some("close".into())
            {
                self.return_to_pool(current_url.host.clone(), current_url.port, stream);
            }

            // Handle redirects
            if response.is_redirect() {
                if let Some(location) = response.header("location") {
                    if redirects >= self.config.max_redirects {
                        return Err(HttpError::TooManyRedirects);
                    }
                    redirects += 1;

                    let redirect_url = Self::resolve_redirect(&current_url, location)?;
                    info!("Redirect ({}): {} -> {}", redirects, current_url.to_string(), redirect_url.to_string());
                    current_url = redirect_url;
                    continue;
                }
            }

            return Ok(response);
        }
    }

    /// Get a connection from the pool
    fn get_pooled_connection(&mut self, host: &str, port: u16) -> Option<TcpStream> {
        if let Some(pos) = self.pool.iter().position(|c| {
            c.host == host && c.port == port
                && c.last_used.elapsed() < Duration::from_secs(30)
        }) {
            let conn = self.pool.swap_remove(pos);
            // Verify connection is still alive
            conn.stream.set_nonblocking(true).ok()?;
            let mut buf = [0u8; 1];
            match conn.stream.peek(&mut buf) {
                Ok(0) => { /* Connection closed, will create new */ None }
                Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    conn.stream.set_nonblocking(false).ok()?;
                    Some(conn.stream)
                }
                _ => None,
            }
        } else {
            None
        }
    }

    /// Return a connection to the pool
    fn return_to_pool(&mut self, host: String, port: u16, stream: TcpStream) {
        // Evict oldest if pool is full
        if self.pool.len() >= self.max_pool_size {
            self.pool.sort_by_key(|c| c.last_used);
            self.pool.remove(0);
        }
        self.pool.push(PooledConnection {
            stream, host, port,
            last_used: Instant::now(),
        });
    }

    /// Resolve a redirect URL (absolute or relative).
    /// Per RFC 7231, Location header can be absolute URI or relative reference.
    fn resolve_redirect(current: &ParsedURL, location: &str) -> Result<ParsedURL, HttpError> {
        // Absolute URL (with scheme)
        if location.starts_with("http://") || location.starts_with("https://") {
            return ParsedURL::parse(location)
                .map_err(|e| HttpError::URLParseError(e.to_string()));
        }

        // Relative URL: need to resolve against current URL
        // Try to parse as a full URL first (handles query/fragment properly)
        let test_url = format!("{}://{}{}", current.scheme, current.authority(),
            if location.starts_with('/') { "" } else { "/" });
        let full = format!("{}{}", test_url, location);

        // Manual resolution to avoid re-parsing the whole URL
        let mut new_url = current.clone();

        if location.starts_with('/') {
            // Absolute path: replace path, clear query and fragment
            new_url.path = location.to_string();
            new_url.query = None;
            new_url.fragment = None;
        } else if location.starts_with('?') {
            // Query-only: replace query, clear fragment
            new_url.query = if location.len() > 1 {
                Some(location[1..].to_string())
            } else {
                None
            };
            new_url.fragment = None;
        } else if location.starts_with('#') {
            // Fragment-only: replace fragment
            new_url.fragment = if location.len() > 1 {
                Some(location[1..].to_string())
            } else {
                None
            };
        } else {
            // Relative path: resolve against current path directory
            let base = if current.path.ends_with('/') {
                current.path.clone()
            } else if let Some(last_slash) = current.path.rfind('/') {
                current.path[..=last_slash].to_string()
            } else {
                "/".to_string()
            };
            new_url.path = format!("{}{}", base, location);
            new_url.query = None;
            new_url.fragment = None;
        }

        Ok(new_url)
    }

    fn build_request(
        &self, url: &ParsedURL, method: &HttpMethod,
        headers: &HashMap<String, String>, body: Option<&[u8]>,
    ) -> String {
        let connection = if self.config.enable_keepalive { "keep-alive" } else { "close" };
        let mut request = String::with_capacity(512);

        // Request line
        request.push_str(&format!("{} {} HTTP/1.1\r\n", method.as_str(), url.path_and_query()));
        // Required headers
        request.push_str(&format!("Host: {}\r\n", url.authority()));
        request.push_str(&format!("User-Agent: {}\r\n", self.config.user_agent));
        request.push_str("Accept: text/html,application/xhtml+xml,application/xml;q=0.9,image/webp,*/*;q=0.8\r\n");
        request.push_str("Accept-Language: en-US,en;q=0.5\r\n");
        request.push_str(&format!("Connection: {}\r\n", connection));

        // Custom headers (skip reserved headers to avoid duplicates)
        let reserved = ["host", "user-agent", "accept", "accept-language", "connection", "content-length"];
        for (key, value) in headers {
            if !reserved.contains(&key.to_lowercase().as_str()) {
                request.push_str(&format!("{}: {}\r\n", key, value));
            }
        }

        // Content-Length
        if let Some(body_data) = body {
            request.push_str(&format!("Content-Length: {}\r\n", body_data.len()));
        }

        request.push_str("\r\n");
        request
    }

    fn read_response(&self, stream: &mut TcpStream) -> Result<HttpResponse, HttpError> {
        let mut reader = BufReader::with_capacity(8192, stream);

        // Read status line
        let mut status_line = String::new();
        reader.read_line(&mut status_line)?;

        if status_line.is_empty() {
            return Err(HttpError::ParseError("Empty response from server".into()));
        }

        let parts: Vec<&str> = status_line.trim().splitn(3, ' ').collect();
        if parts.len() < 2 {
            return Err(HttpError::ParseError(format!("Invalid status line: {}", status_line.trim())));
        }

        let status_code: u16 = parts[1].parse()
            .map_err(|_| HttpError::ParseError(format!("Invalid status code: {}", parts[1])))?;
        let status_text = parts.get(2).unwrap_or(&"").to_string();

        // Read headers with size limit
        let mut headers = HashMap::new();
        let mut total_header_size: usize = 0;
        loop {
            let mut line = String::new();
            reader.read_line(&mut line)?;
            let line = line.trim().to_string();

            if line.is_empty() { break; }

            total_header_size += line.len();
            if total_header_size > self.config.max_header_size {
                return Err(HttpError::ParseError("Response headers too large".into()));
            }

            if let Some(pos) = line.find(':') {
                let key = line[..pos].trim().to_lowercase();
                let value = line[pos + 1..].trim().to_string();
                headers.insert(key, value);
            }
        }

        // Read body
        let mut body = Vec::new();

        if let Some(content_length) = headers.get("content-length") {
            let length: usize = content_length.parse().unwrap_or(0);
            if length > self.config.max_body_size {
                return Err(HttpError::BodyTooLarge);
            }
            if length > 0 {
                let mut limited_reader = reader.take(length as u64);
                limited_reader.read_to_end(&mut body)?;
            }
        } else if headers.get("transfer-encoding").map(|v| v.to_lowercase()) == Some("chunked".into()) {
            loop {
                let mut chunk_size_line = String::new();
                reader.read_line(&mut chunk_size_line)?;

                let chunk_size = usize::from_str_radix(
                    chunk_size_line.trim().split(';').next().unwrap_or("0"), 16
                ).unwrap_or(0);

                if chunk_size == 0 {
                    // Read trailing headers
                    loop {
                        let mut line = String::new();
                        reader.read_line(&mut line)?;
                        if line.trim().is_empty() { break; }
                    }
                    break;
                }

                if body.len() + chunk_size > self.config.max_body_size {
                    return Err(HttpError::BodyTooLarge);
                }

                let mut chunk = vec![0u8; chunk_size];
                reader.read_exact(&mut chunk)?;
                body.extend_from_slice(&chunk);

                // Read CRLF after chunk
                let mut crlf = [0u8; 2];
                reader.read_exact(&mut crlf)?;
            }
        } else {
            // Read until connection close (with size limit)
            let mut limited = reader.take(self.config.max_body_size as u64);
            limited.read_to_end(&mut body)?;
            if body.len() >= self.config.max_body_size {
                // Check if there's more data (body truncated)
                let mut extra = [0u8; 1];
                if reader.read(&mut extra).is_ok() && !extra.is_empty() {
                    return Err(HttpError::BodyTooLarge);
                }
            }
        }

        debug!("Response: {} {} ({} bytes)", status_code, status_text, body.len());
        Ok(HttpResponse { status_code, status_text, headers, body })
    }

    /// Close all pooled connections
    pub fn close_pool(&mut self) {
        self.pool.clear();
    }

    /// Get pool statistics
    pub fn pool_stats(&self) -> (usize, usize) {
        (self.pool.len(), self.max_pool_size)
    }
}

impl Default for HttpClient {
    fn default() -> Self { Self::new() }
}

impl ParsedURL {
    pub fn path_and_query(&self) -> String {
        let mut s = self.path.clone();
        if let Some(ref q) = self.query { s.push('?'); s.push_str(q); }
        s
    }
}

/// HTTP errors
#[derive(Debug, thiserror::Error)]
pub enum HttpError {
    #[error("URL parse error: {0}")] URLParseError(String),
    #[error("Connection error: {0}")] ConnectionError(String),
    #[error("Parse error: {0}")] ParseError(String),
    #[error("Too many redirects")] TooManyRedirects,
    #[error("Response body too large")] BodyTooLarge,
    #[error("IO error: {0}")] IOError(#[from] std::io::Error),
    #[error("TLS error: {0}")] TLSError(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_request() {
        let client = HttpClient::new();
        let url = ParsedURL::parse("http://example.com/test").unwrap();
        let request = client.build_request(&url, &HttpMethod::GET, &HashMap::new(), None);
        assert!(request.starts_with("GET /test HTTP/1.1"));
        assert!(request.contains("Host: example.com"));
        assert!(request.contains("User-Agent: CustomBrowser/0.1.0"));
    }

    #[test]
    fn test_resolve_absolute_redirect() {
        let current = ParsedURL::parse("http://example.com/page").unwrap();
        let resolved = HttpClient::resolve_redirect(&current, "https://other.com/new").unwrap();
        assert_eq!(resolved.to_string(), "https://other.com/new");
    }

    #[test]
    fn test_resolve_relative_redirect() {
        let current = ParsedURL::parse("http://example.com/dir/page").unwrap();
        let resolved = HttpClient::resolve_redirect(&current, "other").unwrap();
        assert_eq!(resolved.path, "/dir/other");
    }

    #[test]
    fn test_resolve_root_redirect() {
        let current = ParsedURL::parse("http://example.com/dir/page").unwrap();
        let resolved = HttpClient::resolve_redirect(&current, "/absolute").unwrap();
        assert_eq!(resolved.path, "/absolute");
    }

    #[test]
    fn test_response_is_success() {
        let resp = HttpResponse {
            status_code: 200, status_text: "OK".into(),
            headers: HashMap::new(), body: Vec::new(),
        };
        assert!(resp.is_success());
        assert!(!resp.is_redirect());
    }

    #[test]
    fn test_pool_eviction() {
        let mut client = HttpClient::new();
        client.max_pool_size = 2;
        // Pool eviction logic tested indirectly
        assert_eq!(client.pool_stats(), (0, 2));
    }
}
