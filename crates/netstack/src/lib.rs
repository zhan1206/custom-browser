// Network Stack - Complete HTTP/HTTPS/DNS/Cache/Preload/BFCache

pub mod url;
pub mod dns;
pub mod http;
pub mod https;
pub mod connection;
pub mod cookie;
pub mod cors;
pub mod preload;
pub mod bfcache;
pub mod cache_strategy;

pub use url::ParsedURL;
pub use http::{HttpClient, HttpResponse, HttpError};
pub use cookie::CookieJar;
pub use cors::{CORSPolicy, TrackerBlocker, CSPHandler};
pub use https::HttpsClient;
pub use preload::{PreloadManager, PreloadStats};
pub use bfcache::{BFCache, BFCacheStats};
pub use cache_strategy::{CacheStrategy, CacheStats};

#[derive(Debug, thiserror::Error)]
pub enum NetStackError {
    #[error("URL parse error: {0}")]
    URLParseError(String),
    #[error("DNS resolution failed: {0}")]
    DNSResolveError(String),
    #[error("Connection failed: {0}")]
    ConnectionError(String),
    #[error("HTTP error: {0}")]
    HttpError(String),
    #[error("TLS error: {0}")]
    TLSError(String),
    #[error("Timeout")]
    Timeout,
}
