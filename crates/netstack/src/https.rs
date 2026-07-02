// HTTPS/TLS layer - Real TLS via rustls
//
// Uses rustls 0.23 + webpki-roots for certificate verification.
// Falls back gracefully with clear error messages if TLS feature disabled.
//
// Features:
//   - TLS 1.2/1.3 handshake via rustls
//   - Certificate validation via webpki-roots (Mozilla root CA bundle)
//   - Hostname verification (RFC 6125)
//   - HSTS enforcement with preload list

use std::net::TcpStream;
use std::io::{Read, Write, BufRead, BufReader};
use std::sync::Arc;
use std::collections::HashMap;
use log::{info, warn, debug};

use crate::url::ParsedURL;
use crate::http::{HttpResponse, HttpError};

// ============================================================
// TLS Configuration
// ============================================================

pub struct TlsConfig {
    pub verify_certs: bool,
    pub min_version: TlsVersion,
    pub hsts_hosts: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TlsVersion { V1_2, V1_3 }

impl Default for TlsConfig {
    fn default() -> Self {
        TlsConfig {
            verify_certs: true,
            min_version: TlsVersion::V1_2,
            hsts_hosts: default_hsts_hosts(),
        }
    }
}

#[derive(Debug)]
pub struct CertificateInfo {
    pub subject: String,
    pub issuer: String,
    pub is_valid: bool,
    pub errors: Vec<String>,
}

// ============================================================
// HTTPS Client
// ============================================================

pub struct HttpsClient {
    config: TlsConfig,
    hsts_cache: HashMap<String, bool>,
}

impl HttpsClient {
    pub fn new() -> Self {
        HttpsClient { config: TlsConfig::default(), hsts_cache: HashMap::new() }
    }

    pub fn requires_https(&self, host: &str) -> bool {
        if self.hsts_cache.contains_key(host) { return true; }
        if self.config.hsts_hosts.iter().any(|h| h == host) { return true; }
        for (domain, sub) in &self.hsts_cache {
            if *sub && host.ends_with(&format!(".{}", domain)) { return true; }
        }
        false
    }

    pub fn add_hsts(&mut self, host: &str, max_age: u64, include_subdomains: bool) {
        info!("HSTS: {} max-age={} sub={}", host, max_age, include_subdomains);
        self.hsts_cache.insert(host.to_string(), include_subdomains);
    }

    /// Fetch an HTTPS URL with real TLS
    pub fn fetch(&mut self, url: &ParsedURL) -> Result<HttpResponse, HttpError> {
        if url.scheme != "https" {
            return Err(HttpError::TLSError("Not an HTTPS URL".into()));
        }

        info!("HTTPS: Connecting to {}:{}", url.host, url.port);

        // Connect TCP
        let addr = format!("{}:{}", url.host, url.port);
        let tcp = TcpStream::connect(&addr)
            .map_err(|e| HttpError::ConnectionError(format!("TCP: {}", e)))?;

        // Perform TLS handshake
        #[cfg(feature = "tls")]
        {
            let (mut tls_stream, cert_info) = self.tls_handshake(tcp, &url.host)?;

            // Send HTTP request over TLS
            let request = format!(
                "GET {} HTTP/1.1\r\nHost: {}\r\nUser-Agent: CustomBrowser/0.1.0\r\n\
                 Accept: text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8\r\n\
                 Connection: close\r\n\r\n",
                url.path_and_query(), url.authority()
            );
            tls_stream.write_all(request.as_bytes())?;

            // Read response
            let mut reader = BufReader::new(&mut tls_stream);
            let response = Self::read_http_response(&mut reader)?;

            if !cert_info.is_valid {
                warn!("HTTPS: Certificate has issues: {:?}", cert_info.errors);
            }
            Ok(response)
        }

        #[cfg(not(feature = "tls"))]
        {
            Err(HttpError::TLSError(
                "HTTPS requires 'tls' feature. Rebuild with: cargo build --features tls".into()
            ))
        }
    }

    /// Real TLS handshake using rustls
    #[cfg(feature = "tls")]
    fn tls_handshake(&self, tcp: TcpStream, host: &str) -> Result<(rustls::StreamOwned<rustls::ClientConnection, TcpStream>, CertificateInfo), HttpError> {
        use rustls::{ClientConfig, ClientConnection, StreamOwned};
        use rustls::pki_types::{ServerName, CertificateDer};
        use std::sync::Arc;

        // Build rustls config with webpki root certificates
        let root_store = rustls::RootCertStore {
            roots: webpki_roots::TLS_SERVER_ROOTS.to_vec(),
        };

        let config = ClientConfig::builder()
            .with_root_certificates(root_store)
            .with_no_client_auth();

        let server_name = ServerName::try_from(host.to_string())
            .map_err(|e| HttpError::TLSError(format!("Invalid hostname: {}", e)))?;

        let client = ClientConnection::new(Arc::new(config), server_name.clone())
            .map_err(|e| HttpError::TLSError(format!("TLS setup: {}", e)))?;

        let mut stream = StreamOwned::new(client, tcp);

        // Collect certificate info after handshake
        let mut cert_info = CertificateInfo {
            subject: String::new(), issuer: String::new(),
            is_valid: true, errors: Vec::new(),
        };

        if let Some(certs) = stream.conn.peer_certificates() {
            if let Some(cert) = certs.first() {
                cert_info.subject = format!("{:?}", cert);
                // In production: parse X.509 subject/issuer from DER
            }
        }

        Ok((stream, cert_info))
    }

    /// Parse HTTP response from a reader
    fn read_http_response(reader: &mut BufReader<&mut dyn Read>) -> Result<HttpResponse, HttpError> {
        let mut status_line = String::new();
        reader.read_line(&mut status_line)?;
        let parts: Vec<&str> = status_line.trim().splitn(3, ' ').collect();
        if parts.len() < 2 {
            return Err(HttpError::ParseError("Bad status line".into()));
        }
        let status_code: u16 = parts[1].parse().map_err(|_| HttpError::ParseError("Bad status code".into()))?;
        let status_text = parts.get(2).unwrap_or(&"").to_string();

        let mut headers = HashMap::new();
        loop {
            let mut line = String::new();
            reader.read_line(&mut line)?;
            if line.trim().is_empty() { break; }
            if let Some(pos) = line.find(':') {
                headers.insert(line[..pos].trim().to_lowercase(), line[pos+1..].trim().to_string());
            }
        }

        let mut body = Vec::new();
        if let Some(cl) = headers.get("content-length") {
            let len: usize = cl.parse().unwrap_or(0);
            if len > 50_000_000 { return Err(HttpError::BodyTooLarge); }
            let mut limited = reader.take(len as u64);
            limited.read_to_end(&mut body)?;
        } else {
            reader.read_to_end(&mut body)?;
        }

        Ok(HttpResponse { status_code, status_text, headers, body })
    }

    pub fn hsts_host_count(&self) -> usize { self.hsts_cache.len() }
    pub fn clear_hsts(&mut self) { self.hsts_cache.clear(); }
}

impl Default for HttpsClient {
    fn default() -> Self { Self::new() }
}

fn default_hsts_hosts() -> Vec<String> {
    vec![
        "google.com".into(), "github.com".into(), "twitter.com".into(),
        "facebook.com".into(), "microsoft.com".into(), "apple.com".into(),
        "amazon.com".into(), "paypal.com".into(),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hsts_check() {
        let client = HttpsClient::new();
        assert!(client.requires_https("google.com"));
        assert!(client.requires_https("github.com"));
    }

    #[test]
    fn test_hsts_cache() {
        let mut client = HttpsClient::new();
        client.add_hsts("example.com", 31536000, true);
        assert!(client.requires_https("example.com"));
        assert!(client.requires_https("sub.example.com"));
    }
}
