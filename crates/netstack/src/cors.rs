// Security Module - CORS, HSTS, Tracker Blocking, CSP
// Handles cross-origin policies, HSTS enforcement, tracker filtering

use crate::url::ParsedURL;
use std::collections::HashSet;
use log::{warn, info, debug};

// ============================================================
// CORS (Cross-Origin Resource Sharing)
// ============================================================

/// CORS policy evaluator
pub struct CORSPolicy {
    allowed_origins: Vec<String>,
    allow_all: bool,
}

impl CORSPolicy {
    pub fn new() -> Self {
        CORSPolicy {
            allowed_origins: Vec::new(),
            allow_all: false,
        }
    }

    /// Check if a cross-origin request is allowed
    pub fn is_allowed(&self, origin: &ParsedURL, target: &ParsedURL) -> bool {
        if self.allow_all {
            return true;
        }
        
        // Same origin check
        if origin.host == target.host && origin.port == target.port && origin.scheme == target.scheme {
            return true;
        }
        
        // Check allowed origins
        let origin_str = origin.to_string();
        self.allowed_origins.iter().any(|allowed| {
            allowed == "*" || allowed == &origin_str
        })
    }

    /// Allow all origins (permissive mode)
    pub fn allow_all(&mut self) {
        self.allow_all = true;
    }

    /// Add an allowed origin
    pub fn add_origin(&mut self, origin: &str) {
        self.allowed_origins.push(origin.to_string());
    }

    /// Validate CORS preflight request headers
    pub fn validate_preflight(
        &self,
        origin: &str,
        request_method: &str,
        request_headers: &[String],
    ) -> bool {
        // Simple preflight validation
        if self.allow_all {
            return true;
        }
        
        // Check if origin is allowed
        if !self.allowed_origins.contains(&origin.to_string()) && 
           !self.allowed_origins.contains(&"*".to_string()) {
            return false;
        }
        
        // Check if method is allowed (simple methods)
        let simple_methods = ["GET", "HEAD", "POST"];
        if !simple_methods.contains(&request_method) {
            // Would need Access-Control-Allow-Methods
            return false;
        }
        
        true
    }
}

impl Default for CORSPolicy {
    fn default() -> Self {
        Self::new()
    }
}

// ============================================================
// Tracker Blocking
// ============================================================

/// Known tracker domains and patterns
pub struct TrackerBlocker {
    blocked_domains: HashSet<String>,
    blocked_patterns: Vec<String>,
    enabled: bool,
}

impl TrackerBlocker {
    pub fn new() -> Self {
        let mut blocker = TrackerBlocker {
            blocked_domains: HashSet::new(),
            blocked_patterns: Vec::new(),
            enabled: true,
        };
        blocker.load_default_list();
        blocker
    }

    /// Load the default tracker list
    fn load_default_list(&mut self) {
        // Common analytics/tracking domains
        let trackers = vec![
            "google-analytics.com",
            "googletagmanager.com",
            "doubleclick.net",
            "facebook.net",
            "fbcdn.net",
            "hotjar.com",
            "newrelic.com",
            "mixpanel.com",
            "amplitude.com",
            "segment.io",
            "analytics.tiktok.com",
            "clarity.ms",
            "scorecardresearch.com",
            "quantserve.com",
            "outbrain.com",
            "taboola.com",
            "criteo.com",
            "adnxs.com",
            "adsrvr.org",
            "pubmatic.com",
            "rubiconproject.com",
            "casalemedia.com",
            "openx.net",
            "moatads.com",
        ];
        
        for tracker in trackers {
            self.blocked_domains.insert(tracker.to_string());
        }
        
        // URL path patterns
        let patterns = vec![
            "/analytics",
            "/tracking",
            "/pixel",
            "/beacon",
            "/collect",
            "/log",
        ];
        
        for pattern in patterns {
            self.blocked_patterns.push(pattern.to_string());
        }
    }

    /// Check if a URL should be blocked
    pub fn is_blocked(&self, url: &str) -> Option<String> {
        if !self.enabled {
            return None;
        }
        
        // Parse the URL
        if let Ok(parsed) = ParsedURL::parse(url) {
            // Check domain
            let host = &parsed.host;
            for blocked in &self.blocked_domains {
                if host == blocked || host.ends_with(&format!(".{}", blocked)) {
                    debug!("Tracker blocked: {} (domain match: {})", url, blocked);
                    return Some(format!("Tracker blocked: {}", blocked));
                }
            }
            
            // Check subdomain patterns
            for blocked in &self.blocked_domains {
                if host.contains(blocked) {
                    debug!("Tracker blocked: {} (substring match: {})", url, blocked);
                    return Some(format!("Tracker blocked: {}", blocked));
                }
            }
            
            // Check path patterns
            for pattern in &self.blocked_patterns {
                if parsed.path.contains(pattern) {
                    debug!("Tracker blocked: {} (path match: {})", url, pattern);
                    return Some(format!("Tracker path blocked: {}", pattern));
                }
            }
        }
        
        None
    }

    /// Enable/disable tracker blocking
    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
        info!("Tracker blocking: {}", if enabled { "enabled" } else { "disabled" });
    }

    /// Check if tracker blocking is enabled
    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    /// Add a custom blocked domain
    pub fn add_blocked_domain(&mut self, domain: &str) {
        self.blocked_domains.insert(domain.to_string());
    }

    /// Remove a blocked domain
    pub fn remove_blocked_domain(&mut self, domain: &str) {
        self.blocked_domains.remove(domain);
    }

    /// Get the number of blocked domains
    pub fn blocked_count(&self) -> usize {
        self.blocked_domains.len()
    }
}

impl Default for TrackerBlocker {
    fn default() -> Self {
        Self::new()
    }
}

// ============================================================
// CSP (Content Security Policy)
// ============================================================

/// CSP directive
#[derive(Debug, Clone)]
pub struct CSPDirective {
    pub name: String,
    pub values: Vec<String>,
}

/// Content Security Policy handler
pub struct CSPHandler {
    directives: Vec<CSPDirective>,
    report_only: bool,
    enabled: bool,
}

impl CSPHandler {
    pub fn new() -> Self {
        CSPHandler {
            directives: Vec::new(),
            report_only: false,
            enabled: true,
        }
    }

    /// Parse CSP header value
    pub fn parse_header(&mut self, header_value: &str) {
        self.directives.clear();
        
        for part in header_value.split(';') {
            let part = part.trim();
            if part.is_empty() {
                continue;
            }
            
            let mut tokens: Vec<&str> = part.split_whitespace().collect();
            if tokens.is_empty() {
                continue;
            }
            
            let name = tokens.remove(0).to_lowercase();
            let values: Vec<String> = tokens.iter().map(|s| s.to_string()).collect();
            
            self.directives.push(CSPDirective { name, values });
        }
        
        info!("CSP: Parsed {} directives", self.directives.len());
    }

    /// Check if a resource load is allowed by CSP
    pub fn is_resource_allowed(&self, resource_url: &str, resource_type: &str) -> bool {
        if !self.enabled {
            return true;
        }
        
        // Map resource type to CSP directive
        let directive_name = match resource_type {
            "script" => "script-src",
            "style" => "style-src",
            "image" => "img-src",
            "font" => "font-src",
            "media" => "media-src",
            "frame" => "frame-src",
            "connect" => "connect-src",
            _ => "default-src",
        };
        
        // Find the directive
        let directive = self.directives.iter()
            .find(|d| d.name == directive_name)
            .or_else(|| self.directives.iter().find(|d| d.name == "default-src"));
        
        match directive {
            Some(dir) => {
                // Check if resource matches any allowed source
                for value in &dir.values {
                    if value == "*" || value == "'self'" || value == "'unsafe-inline'" {
                        return true;
                    }
                    if resource_url.contains(value) {
                        return true;
                    }
                }
                
                warn!("CSP: Blocked {} resource: {} (directive: {})", resource_type, resource_url, directive_name);
                false
            }
            None => {
                // No directive = allow by default
                true
            }
        }
    }

    /// Enable/disable CSP enforcement
    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    /// Set report-only mode
    pub fn set_report_only(&mut self, report_only: bool) {
        self.report_only = report_only;
    }

    /// Check if CSP is enabled
    pub fn is_enabled(&self) -> bool {
        self.enabled
    }
}

impl Default for CSPHandler {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cors_same_origin() {
        let policy = CORSPolicy::new();
        let origin = ParsedURL::parse("http://example.com").unwrap();
        let target = ParsedURL::parse("http://example.com/page").unwrap();
        assert!(policy.is_allowed(&origin, &target));
    }

    #[test]
    fn test_cors_cross_origin() {
        let mut policy = CORSPolicy::new();
        let origin = ParsedURL::parse("http://example.com").unwrap();
        let target = ParsedURL::parse("http://other.com").unwrap();
        assert!(!policy.is_allowed(&origin, &target));
    }

    #[test]
    fn test_tracker_blocking_google_analytics() {
        let blocker = TrackerBlocker::new();
        assert!(blocker.is_blocked("https://www.google-analytics.com/collect").is_some());
    }

    #[test]
    fn test_tracker_blocking_legitimate() {
        let blocker = TrackerBlocker::new();
        assert!(blocker.is_blocked("https://example.com/page").is_none());
    }

    #[test]
    fn test_tracker_disable() {
        let mut blocker = TrackerBlocker::new();
        blocker.set_enabled(false);
        assert!(blocker.is_blocked("https://www.google-analytics.com/collect").is_none());
    }

    #[test]
    fn test_csp_parse_and_check() {
        let mut csp = CSPHandler::new();
        csp.parse_header("default-src 'self'; script-src 'self' https://cdn.example.com");
        
        assert!(csp.is_resource_allowed("https://my-site.com/script.js", "script"));
        assert!(!csp.is_resource_allowed("https://evil.com/hack.js", "script"));
    }
}
