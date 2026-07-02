// ============================================================
// HTTP Cache Strategy
//
// - Strong cache (Cache-Control: max-age, Expires)
// - Negotiated cache (ETag, Last-Modified / If-None-Match, If-Modified-Since)
// - Service Worker cache (Cache API)
// - Cache tiers: memory cache → disk cache → network
// ============================================================

use std::collections::HashMap;
use std::time::{SystemTime, Duration};

/// Cache entry metadata
#[derive(Debug, Clone)]
pub struct CacheEntry {
    pub url: String,
    pub data: Vec<u8>,
    pub content_type: String,
    /// When the entry was cached
    pub cached_at: SystemTime,
    /// Cache-Control: max-age value (seconds)
    pub max_age: Option<u64>,
    /// Expires header
    pub expires: Option<SystemTime>,
    /// ETag for validation
    pub etag: Option<String>,
    /// Last-Modified for validation
    pub last_modified: Option<String>,
    /// Size in bytes
    pub size: usize,
}

/// HTTP cache with strong and negotiated caching
pub struct CacheStrategy {
    /// Memory cache (fast, small)
    memory_cache: HashMap<String, CacheEntry>,
    /// Maximum memory cache size
    max_memory_size: usize,
    current_memory_size: usize,
    /// Statistics
    hits: u64,
    misses: u64,
    strong_cache_hits: u64,
    negotiated_cache_hits: u64,
}

impl CacheStrategy {
    pub fn new() -> Self {
        CacheStrategy {
            memory_cache: HashMap::new(),
            max_memory_size: 50 * 1024 * 1024, // 50 MB
            current_memory_size: 0,
            hits: 0,
            misses: 0,
            strong_cache_hits: 0,
            negotiated_cache_hits: 0,
        }
    }

    /// Check if a URL has a valid strong cache entry
    pub fn check_strong_cache(&self, url: &str) -> Option<&CacheEntry> {
        if let Some(entry) = self.memory_cache.get(url) {
            // Check if still fresh
            if self.is_fresh(entry) {
                return Some(entry);
            }
        }
        None
    }

    /// Check if a URL needs revalidation (negotiated cache)
    pub fn check_negotiated_cache(&self, url: &str) -> Option<(&CacheEntry, String, String)> {
        if let Some(entry) = self.memory_cache.get(url) {
            if let Some(ref etag) = entry.etag {
                return Some((entry, "If-None-Match".to_string(), etag.clone()));
            }
            if let Some(ref last_modified) = entry.last_modified {
                return Some((entry, "If-Modified-Since".to_string(), last_modified.clone()));
            }
        }
        None
    }

    /// Store a response in the cache
    pub fn store(&mut self, url: &str, data: Vec<u8>, content_type: &str,
                 max_age: Option<u64>, etag: Option<&str>, last_modified: Option<&str>) {
        let size = data.len();

        // Evict entries if memory cache is full (LRU eviction)
        while self.current_memory_size + size > self.max_memory_size {
            self.evict_lru();
        }

        let entry = CacheEntry {
            url: url.to_string(),
            data,
            content_type: content_type.to_string(),
            cached_at: SystemTime::now(),
            max_age,
            expires: max_age.map(|age| SystemTime::now() + Duration::from_secs(age)),
            etag: etag.map(|s| s.to_string()),
            last_modified: last_modified.map(|s| s.to_string()),
            size,
        };

        self.current_memory_size += size;
        self.memory_cache.insert(url.to_string(), entry);
    }

    /// Record a cache hit
    pub fn record_hit(&mut self, is_strong: bool) {
        self.hits += 1;
        if is_strong {
            self.strong_cache_hits += 1;
        } else {
            self.negotiated_cache_hits += 1;
        }
    }

    /// Record a cache miss
    pub fn record_miss(&mut self) {
        self.misses += 1;
    }

    /// Get cache statistics
    pub fn stats(&self) -> CacheStats {
        let total = self.hits + self.misses;
        CacheStats {
            entries: self.memory_cache.len(),
            memory_size: self.current_memory_size,
            hits: self.hits,
            misses: self.misses,
            strong_hits: self.strong_cache_hits,
            negotiated_hits: self.negotiated_cache_hits,
            hit_rate: if total > 0 { self.hits as f64 / total as f64 } else { 0.0 },
        }
    }

    /// Clear all cache entries
    pub fn clear(&mut self) {
        self.memory_cache.clear();
        self.current_memory_size = 0;
    }

    fn is_fresh(&self, entry: &CacheEntry) -> bool {
        if let Some(expires) = entry.expires {
            return SystemTime::now() < expires;
        }
        if let Some(max_age) = entry.max_age {
            if let Ok(elapsed) = entry.cached_at.elapsed() {
                return elapsed.as_secs() < max_age;
            }
        }
        false
    }

    fn evict_lru(&mut self) {
        let mut oldest_url: Option<String> = None;
        let mut oldest_time = SystemTime::now();

        for (url, entry) in &self.memory_cache {
            if entry.cached_at < oldest_time {
                oldest_time = entry.cached_at;
                oldest_url = Some(url.clone());
            }
        }

        if let Some(url) = oldest_url {
            if let Some(entry) = self.memory_cache.remove(&url) {
                self.current_memory_size -= entry.size;
            }
        }
    }
}

#[derive(Debug, Clone)]
pub struct CacheStats {
    pub entries: usize,
    pub memory_size: usize,
    pub hits: u64,
    pub misses: u64,
    pub strong_hits: u64,
    pub negotiated_hits: u64,
    pub hit_rate: f64,
}

impl Default for CacheStrategy {
    fn default() -> Self {
        Self::new()
    }
}
