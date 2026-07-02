// DNS Resolver - Domain name resolution with caching

use std::collections::HashMap;
use std::net::{ToSocketAddrs, SocketAddr};
use std::time::{Instant, Duration};
use log::{debug, warn};

/// DNS cache entry
struct DNSCacheEntry {
    addresses: Vec<SocketAddr>,
    expires_at: Instant,
}

/// DNS resolver with LRU cache
pub struct DNSResolver {
    cache: HashMap<String, DNSCacheEntry>,
    cache_ttl: Duration,
    max_cache_size: usize,
}

impl DNSResolver {
    pub fn new() -> Self {
        DNSResolver {
            cache: HashMap::new(),
            cache_ttl: Duration::from_secs(300), // 5 minutes default TTL
            max_cache_size: 1000,
        }
    }

    /// Resolve a hostname to socket addresses
    pub fn resolve(&mut self, host: &str, port: u16) -> Result<Vec<SocketAddr>, String> {
        let host_lower = host.to_lowercase();

        // Check cache first (and remove expired entries proactively)
        if let Some(entry) = self.cache.get(&host_lower) {
            if entry.expires_at > Instant::now() {
                debug!("DNS cache hit for: {}", host_lower);
                let result: Vec<SocketAddr> = entry.addresses.iter()
                    .map(|a| {
                        let mut addr = *a;
                        addr.set_port(port);
                        addr
                    })
                    .collect();
                return Ok(result);
            } else {
                // Remove expired entry immediately
                self.cache.remove(&host_lower);
            }
        }

        // Clean up all expired entries periodically (every 100 resolves)
        if self.cache.len() > 0 && self.cache.len() % 100 == 0 {
            let now = Instant::now();
            self.cache.retain(|_, v| v.expires_at > now);
        }

        // Perform DNS resolution
        debug!("DNS resolving: {}", host);
        let addr_str = format!("{}:{}", host, port);
        
        match addr_str.to_socket_addrs() {
            Ok(addrs) => {
                let addresses: Vec<SocketAddr> = addrs.collect();
                
                if addresses.is_empty() {
                    return Err(format!("No addresses found for: {}", host));
                }
                
                // Cache the result (store without port, using lowercase host)
                let cache_addrs: Vec<SocketAddr> = addresses.iter()
                    .map(|a| {
                        let mut addr = *a;
                        addr.set_port(0); // Store without port
                        addr
                    })
                    .collect();
                
                // Evict oldest entries if cache is full
                if self.cache.len() >= self.max_cache_size {
                    self.evict_oldest();
                }
                
                self.cache.insert(host_lower.clone(), DNSCacheEntry {
                    addresses: cache_addrs,
                    expires_at: Instant::now() + self.cache_ttl,
                });
                
                Ok(addresses)
            }
            Err(e) => {
                warn!("DNS resolution failed for {}: {}", host, e);
                Err(format!("DNS resolution failed: {}", e))
            }
        }
    }

    /// Clear the DNS cache
    pub fn clear_cache(&mut self) {
        self.cache.clear();
        debug!("DNS cache cleared");
    }

    /// Get cache statistics
    pub fn cache_stats(&self) -> (usize, usize) {
        let now = Instant::now();
        let valid = self.cache.values()
            .filter(|e| e.expires_at > now)
            .count();
        (valid, self.cache.len())
    }

    fn evict_oldest(&mut self) {
        let now = Instant::now();
        // Remove expired entries first
        self.cache.retain(|_, v| v.expires_at > now);
        
        // If still too many, remove random entries
        if self.cache.len() >= self.max_cache_size {
            let keys: Vec<String> = self.cache.keys().take(100).cloned().collect();
            for key in keys {
                self.cache.remove(&key);
            }
        }
    }
}

impl Default for DNSResolver {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dns_cache() {
        let mut resolver = DNSResolver::new();
        // Test that we can create the resolver
        let stats = resolver.cache_stats();
        assert_eq!(stats, (0, 0));
    }
}
