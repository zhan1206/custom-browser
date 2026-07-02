// Cookie Management

use std::collections::HashMap;
use std::time::{SystemTime, Duration};

/// A single cookie
#[derive(Debug, Clone)]
pub struct Cookie {
    pub name: String,
    pub value: String,
    pub domain: String,
    pub path: String,
    pub expires: Option<SystemTime>,
    pub secure: bool,
    pub http_only: bool,
    pub same_site: SameSite,
}

#[derive(Debug, Clone, PartialEq)]
pub enum SameSite {
    Strict,
    Lax,
    None,
}

/// Cookie jar - stores cookies per domain
pub struct CookieJar {
    cookies: HashMap<String, Vec<Cookie>>,
}

impl CookieJar {
    pub fn new() -> Self {
        CookieJar {
            cookies: HashMap::new(),
        }
    }

    /// Set a cookie
    pub fn set_cookie(&mut self, cookie: Cookie) {
        let domain = cookie.domain.clone();
        let cookies = self.cookies.entry(domain).or_insert_with(Vec::new);
        
        // Remove existing cookie with same name
        cookies.retain(|c| c.name != cookie.name);
        cookies.push(cookie);
    }

    /// Parse Set-Cookie header and add cookies
    pub fn parse_set_cookie(&mut self, header: &str, origin_domain: &str) {
        // Simple Set-Cookie parser
        let parts: Vec<&str> = header.split(';').collect();
        if parts.is_empty() {
            return;
        }

        let first_part: Vec<&str> = parts[0].splitn(2, '=').collect();
        if first_part.len() != 2 {
            return;
        }

        let name = first_part[0].trim().to_string();
        let value = first_part[1].trim().to_string();

        let mut cookie = Cookie {
            name,
            value,
            domain: origin_domain.to_string(),
            path: "/".to_string(),
            expires: None,
            secure: false,
            http_only: false,
            same_site: SameSite::Lax,
        };

        // Parse attributes
        for attr in &parts[1..] {
            let attr = attr.trim().to_lowercase();
            if attr == "secure" {
                cookie.secure = true;
            } else if attr == "httponly" {
                cookie.http_only = true;
            } else if attr.starts_with("path=") {
                cookie.path = attr[5..].trim().to_string();
            } else if attr.starts_with("domain=") {
                cookie.domain = attr[7..].trim().to_string();
            } else if attr.starts_with("max-age=") {
                if let Ok(seconds) = attr[8..].trim().parse::<u64>() {
                    cookie.expires = Some(SystemTime::now() + Duration::from_secs(seconds));
                }
            } else if attr.starts_with("expires=") {
                // TODO: Parse HTTP date format
            } else if attr.starts_with("samesite=") {
                cookie.same_site = match attr[9..].trim() {
                    "strict" => SameSite::Strict,
                    "lax" => SameSite::Lax,
                    "none" => SameSite::None,
                    _ => SameSite::Lax,
                };
            }
        }

        self.set_cookie(cookie);
    }

    /// Get cookies for a domain.
    /// Matches exact domain or subdomain of a cookie's domain.
    /// Uses proper domain suffix matching to prevent over-broad matching.
    pub fn get_cookies(&self, domain: &str) -> Vec<&Cookie> {
        let now = SystemTime::now();
        let domain_lower = domain.to_lowercase();
        let mut result = Vec::new();

        for (cookie_domain, cookies) in &self.cookies {
            let cd_lower = cookie_domain.to_lowercase();

            // Match: exact domain match OR domain is a subdomain of cookie_domain
            let is_match = domain_lower == cd_lower
                || (domain_lower.ends_with(&format!(".{}", cd_lower))
                    && cd_lower.contains('.')); // Must be a real domain, not TLD

            if is_match {
                for cookie in cookies {
                    // Check expiry
                    if let Some(expires) = cookie.expires {
                        if expires < now {
                            continue;
                        }
                    }
                    result.push(cookie);
                }
            }
        }

        result
    }

    /// Get the Cookie header value for a domain
    pub fn get_cookie_header(&self, domain: &str) -> Option<String> {
        let cookies = self.get_cookies(domain);
        if cookies.is_empty() {
            return None;
        }

        let cookie_str: Vec<String> = cookies.iter()
            .map(|c| format!("{}={}", c.name, c.value))
            .collect();
        Some(cookie_str.join("; "))
    }

    /// Clear all cookies
    pub fn clear_all(&mut self) {
        self.cookies.clear();
    }

    /// Clear cookies for a specific domain
    pub fn clear_domain(&mut self, domain: &str) {
        self.cookies.remove(domain);
    }

    /// Get cookie count
    pub fn count(&self) -> usize {
        self.cookies.values().map(|v| v.len()).sum()
    }
}

impl Default for CookieJar {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_set_and_get_cookie() {
        let mut jar = CookieJar::new();
        
        jar.parse_set_cookie("session=abc123; Path=/; HttpOnly", "example.com");
        
        let cookies = jar.get_cookies("example.com");
        assert_eq!(cookies.len(), 1);
        assert_eq!(cookies[0].name, "session");
        assert_eq!(cookies[0].value, "abc123");
        assert!(cookies[0].http_only);
    }

    #[test]
    fn test_cookie_header() {
        let mut jar = CookieJar::new();
        
        jar.parse_set_cookie("a=1", "example.com");
        jar.parse_set_cookie("b=2", "example.com");
        
        let header = jar.get_cookie_header("example.com");
        assert_eq!(header, Some("a=1; b=2".to_string()));
    }
}
