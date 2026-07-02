// ============================================================
// Preload Manager - Resource preloading and prefetching
//
// - DNS pre-resolution: resolve hostnames before navigation
// - Link prefetch: fetch likely-next resources at low priority
// - Resource preload: high-priority fetch for critical resources
// - Speculative pre-connect: TCP+TLS handshake before request
// ============================================================

use std::collections::{HashMap, VecDeque};
use std::time::{Instant, Duration};
use crate::dns::DNSResolver;
use log::{info, debug};

/// Preload hint type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PreloadType {
    /// DNS pre-resolution only
    DnsPrefetch,
    /// TCP+TLS pre-connect
    Preconnect,
    /// Full resource prefetch (low priority)
    Prefetch,
    /// Critical resource preload (high priority)
    Preload,
}

/// A preload task
#[derive(Debug, Clone)]
pub struct PreloadTask {
    pub url: String,
    pub preload_type: PreloadType,
    pub priority: u8, // 0=lowest, 255=highest
    pub created_at: Instant,
}

/// Manages DNS pre-resolution, preconnect, prefetch, and preload
pub struct PreloadManager {
    /// DNS resolver for pre-resolution
    dns_resolver: DNSResolver,
    /// Queue of pending preload tasks
    pending_tasks: VecDeque<PreloadTask>,
    /// Set of already resolved DNS names
    resolved_hosts: HashMap<String, Instant>,
    /// DNS cache TTL
    dns_cache_ttl: Duration,
    /// Maximum concurrent preload tasks
    max_concurrent: usize,
    /// Statistics
    total_preloads: u64,
    total_dns_prefetches: u64,
    total_preconnects: u64,
}

impl PreloadManager {
    pub fn new() -> Self {
        PreloadManager {
            dns_resolver: DNSResolver::new(),
            pending_tasks: VecDeque::new(),
            resolved_hosts: HashMap::new(),
            dns_cache_ttl: Duration::from_secs(300),
            max_concurrent: 6,
            total_preloads: 0,
            total_dns_prefetches: 0,
            total_preconnects: 0,
        }
    }

    /// Schedule a DNS pre-resolution
    pub fn dns_prefetch(&mut self, host: &str) {
        if self.resolved_hosts.contains_key(host) {
            return; // Already resolved
        }

        self.pending_tasks.push_back(PreloadTask {
            url: format!("dns://{}", host),
            preload_type: PreloadType::DnsPrefetch,
            priority: 100,
            created_at: Instant::now(),
        });
    }

    /// Schedule a preconnect (TCP + TLS)
    pub fn preconnect(&mut self, host: &str) {
        self.pending_tasks.push_back(PreloadTask {
            url: format!("preconnect://{}", host),
            preload_type: PreloadType::Preconnect,
            priority: 80,
            created_at: Instant::now(),
        });
    }

    /// Schedule a resource prefetch (low priority)
    pub fn prefetch(&mut self, url: &str) {
        self.pending_tasks.push_back(PreloadTask {
            url: url.to_string(),
            preload_type: PreloadType::Prefetch,
            priority: 30,
            created_at: Instant::now(),
        });
    }

    /// Schedule a critical resource preload (high priority)
    pub fn preload(&mut self, url: &str) {
        self.pending_tasks.push_back(PreloadTask {
            url: url.to_string(),
            preload_type: PreloadType::Preload,
            priority: 200,
            created_at: Instant::now(),
        });
    }

    /// Process pending preload tasks
    pub fn process_pending(&mut self) {
        // Sort by priority (highest first)
        let mut tasks: Vec<PreloadTask> = self.pending_tasks.drain(..).collect();
        tasks.sort_by_key(|t| -(t.priority as i32));

        let mut processed = 0;
        for task in tasks {
            if processed >= self.max_concurrent {
                self.pending_tasks.push_back(task);
                continue;
            }

            match task.preload_type {
                PreloadType::DnsPrefetch => {
                    let host = task.url.trim_start_matches("dns://");
                    if let Ok(_) = self.dns_resolver.resolve(host, 80) {
                        self.resolved_hosts.insert(host.to_string(), Instant::now());
                        self.total_dns_prefetches += 1;
                        debug!("DNS prefetch: {}", host);
                    }
                }
                PreloadType::Preconnect => {
                    let host = task.url.trim_start_matches("preconnect://");
                    // TCP + TLS preconnect would be initiated here
                    self.total_preconnects += 1;
                    debug!("Preconnect: {}", host);
                }
                _ => {
                    // Prefetch/Preload: initiate actual resource fetch
                    self.total_preloads += 1;
                    debug!("Preload: {}", task.url);
                }
            }
            processed += 1;
        }
    }

    /// Clean up expired DNS cache entries
    pub fn cleanup(&mut self) {
        let now = Instant::now();
        self.resolved_hosts.retain(|_, time| now - *time < self.dns_cache_ttl);
    }

    /// Get statistics
    pub fn stats(&self) -> PreloadStats {
        PreloadStats {
            pending_tasks: self.pending_tasks.len(),
            resolved_hosts: self.resolved_hosts.len(),
            total_preloads: self.total_preloads,
            total_dns_prefetches: self.total_dns_prefetches,
            total_preconnects: self.total_preconnects,
        }
    }
}

#[derive(Debug, Clone)]
pub struct PreloadStats {
    pub pending_tasks: usize,
    pub resolved_hosts: usize,
    pub total_preloads: u64,
    pub total_dns_prefetches: u64,
    pub total_preconnects: u64,
}

impl Default for PreloadManager {
    fn default() -> Self {
        Self::new()
    }
}
