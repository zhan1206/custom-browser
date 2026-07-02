// URL Parser - Parses and normalizes URLs per RFC 3986

use std::fmt;
use crate::NetStackError;

/// A parsed and validated URL with normalized components
#[derive(Debug, Clone, PartialEq)]
pub struct ParsedURL {
    pub scheme: String,    // Always lowercase
    pub host: String,      // Lowercase hostname
    pub port: u16,
    pub path: String,
    pub query: Option<String>,
    pub fragment: Option<String>,
}

impl ParsedURL {
    /// Parse a URL string into its components.
    /// Normalizes scheme and host to lowercase.
    pub fn parse(input: &str) -> Result<Self, NetStackError> {
        let input = input.trim();
        if input.is_empty() {
            return Err(NetStackError::URLParseError("Empty URL".into()));
        }
        // Reject excessively long URLs (prevent DoS)
        if input.len() > 8192 {
            return Err(NetStackError::URLParseError("URL too long".into()));
        }

        // Extract and normalize scheme (always lowercase)
        let (scheme, rest) = if let Some(pos) = input.find("://") {
            let raw_scheme = &input[..pos];
            let scheme_lower = raw_scheme.to_lowercase();
            if scheme_lower != "http" && scheme_lower != "https" {
                return Err(NetStackError::URLParseError(
                    format!("Unsupported scheme: {}", scheme_lower)));
            }
            (scheme_lower, &input[pos + 3..])
        } else {
            ("http".to_string(), input)
        };

        if rest.is_empty() {
            return Err(NetStackError::URLParseError("Empty host".into()));
        }

        // Extract host:port and path
        let (host_port, path_query_frag) = if let Some(pos) = rest.find('/') {
            (&rest[..pos], &rest[pos..])
        } else {
            (rest, "/")
        };

        // Parse host and port, normalize host to lowercase
        let (host, port) = Self::parse_host_port(host_port, &scheme)?;

        // Parse path, query, fragment (fragment must come after query per RFC 3986)
        let (path, query, fragment) = Self::parse_path_query_fragment(path_query_frag);

        Ok(ParsedURL {
            scheme,
            host,
            port,
            path,
            query,
            fragment,
        })
    }

    /// Parse host:port, handling IPv6 addresses and normalizing host to lowercase
    fn parse_host_port(host_port: &str, scheme: &str) -> Result<(String, u16), NetStackError> {
        let default_port = if scheme == "https" { 443 } else { 80 };

        // IPv6 address: [::1]:8080 or [::1]
        if host_port.starts_with('[') {
            let bracket_end = host_port.rfind(']')
                .ok_or_else(|| NetStackError::URLParseError("Invalid IPv6: missing ]".into()))?;
            let host = host_port[1..bracket_end].to_lowercase();
            let port = if bracket_end + 1 < host_port.len() {
                // Port follows bracket: [::1]:8080
                if host_port.as_bytes().get(bracket_end + 1) != Some(&b':') {
                    return Err(NetStackError::URLParseError("Invalid IPv6 port separator".into()));
                }
                host_port[bracket_end + 2..].parse::<u16>()
                    .map_err(|_| NetStackError::URLParseError("Invalid port".into()))?
            } else {
                default_port
            };
            return Ok((host, port));
        }

        // Regular hostname or IPv4
        if let Some(pos) = host_port.rfind(':') {
            // Check this isn't an IPv6 without brackets
            if host_port.matches(':').count() > 1 {
                return Err(NetStackError::URLParseError(
                    "IPv6 requires [brackets]".into()));
            }
            let host = host_port[..pos].to_lowercase();
            let port = host_port[pos + 1..].parse::<u16>()
                .map_err(|_| NetStackError::URLParseError("Invalid port".into()))?;
            Ok((host, port))
        } else {
            Ok((host_port.to_lowercase(), default_port))
        }
    }

    /// Parse path, query, fragment from the path component.
    /// Per RFC 3986: path?query#fragment (fragment always last)
    fn parse_path_query_fragment(input: &str) -> (String, Option<String>, Option<String>) {
        // Fragment must come AFTER query per RFC 3986
        let frag_pos = input.find('#');
        let query_pos = input.find('?');

        let path_end = query_pos.unwrap_or(
            frag_pos.unwrap_or(input.len())
        );

        let path = &input[..path_end];
        let path = if path.is_empty() { "/" } else { path };

        // Query: between ? and # (or end)
        let query = query_pos.map(|qp| {
            let q_start = qp + 1;
            let q_end = frag_pos.filter(|&fp| fp > qp).unwrap_or(input.len());
            if q_end > q_start {
                Some(input[q_start..q_end].to_string())
            } else {
                None
            }
        }).flatten();

        // Fragment: after #
        let fragment = frag_pos.map(|fp| {
            if fp + 1 < input.len() {
                input[fp + 1..].to_string()
            } else {
                String::new()
            }
        });

        (path.to_string(), query, fragment)
    }

    /// Get the full URL as a string
    pub fn to_string(&self) -> String {
        let mut s = format!("{}://{}", self.scheme, self.host);
        if (self.scheme == "http" && self.port != 80)
            || (self.scheme == "https" && self.port != 443) {
            s.push_str(&format!(":{}", self.port));
        }
        s.push_str(&self.path);
        if let Some(ref q) = self.query {
            s.push('?');
            s.push_str(q);
        }
        if let Some(ref f) = self.fragment {
            s.push('#');
            s.push_str(f);
        }
        s
    }

    /// Get the host:port authority
    pub fn authority(&self) -> String {
        if (self.scheme == "http" && self.port == 80)
            || (self.scheme == "https" && self.port == 443) {
            self.host.clone()
        } else {
            format!("{}:{}", self.host, self.port)
        }
    }
}

impl fmt::Display for ParsedURL {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_url() {
        let url = ParsedURL::parse("http://example.com").unwrap();
        assert_eq!(url.scheme, "http");
        assert_eq!(url.host, "example.com");
        assert_eq!(url.port, 80);
        assert_eq!(url.path, "/");
    }

    #[test]
    fn test_scheme_normalized_to_lowercase() {
        let url = ParsedURL::parse("HTTPS://Example.COM/Path").unwrap();
        assert_eq!(url.scheme, "https");
        assert_eq!(url.host, "example.com");
        assert_eq!(url.port, 443);
        assert_eq!(url.path, "/Path");
    }

    #[test]
    fn test_parse_https_with_port() {
        let url = ParsedURL::parse("https://example.com:8443/path").unwrap();
        assert_eq!(url.scheme, "https");
        assert_eq!(url.host, "example.com");
        assert_eq!(url.port, 8443);
        assert_eq!(url.path, "/path");
    }

    #[test]
    fn test_parse_with_query_and_fragment() {
        let url = ParsedURL::parse("http://example.com/search?q=rust#section").unwrap();
        assert_eq!(url.path, "/search");
        assert_eq!(url.query.as_deref(), Some("q=rust"));
        assert_eq!(url.fragment.as_deref(), Some("section"));
    }

    #[test]
    fn test_fragment_always_after_query() {
        // Per RFC 3986, fragment comes after query
        let url = ParsedURL::parse("http://example.com/path?q=1#frag").unwrap();
        assert_eq!(url.path, "/path");
        assert_eq!(url.query.as_deref(), Some("q=1"));
        assert_eq!(url.fragment.as_deref(), Some("frag"));
    }

    #[test]
    fn test_ipv6_address() {
        let url = ParsedURL::parse("http://[::1]:8080/path").unwrap();
        assert_eq!(url.host, "::1");
        assert_eq!(url.port, 8080);
    }

    #[test]
    fn test_ipv6_without_brackets_rejected() {
        assert!(ParsedURL::parse("http://::1/path").is_err());
    }

    #[test]
    fn test_default_scheme() {
        let url = ParsedURL::parse("example.com/page").unwrap();
        assert_eq!(url.scheme, "http");
        assert_eq!(url.host, "example.com");
        assert_eq!(url.path, "/page");
    }

    #[test]
    fn test_unsupported_scheme() {
        assert!(ParsedURL::parse("ftp://example.com").is_err());
    }

    #[test]
    fn test_empty_url() {
        assert!(ParsedURL::parse("").is_err());
    }

    #[test]
    fn test_too_long_url() {
        let long = "a".repeat(9000);
        assert!(ParsedURL::parse(&format!("http://example.com/{}", long)).is_err());
    }

    #[test]
    fn test_host_normalized_to_lowercase() {
        let url = ParsedURL::parse("http://Example.COM:8080").unwrap();
        assert_eq!(url.host, "example.com");
    }
}
