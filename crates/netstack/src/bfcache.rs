// ============================================================
// Back/Forward Cache (bfcache)
//
// Stores complete page state (DOM, JS heap, scroll position)
// for instant back/forward navigation without reloading.
// ============================================================

use std::collections::HashMap;
use std::time::{Instant, Duration};

/// A cached page entry in the back/forward cache
#[derive(Debug, Clone)]
pub struct BFCacheEntry {
    pub url: String,
    pub title: String,
    /// Serialized DOM state
    pub dom_state: Vec<u8>,
    /// Scroll position (x, y)
    pub scroll_x: f64,
    pub scroll_y: f64,
    /// Page zoom level
    pub zoom_level: f64,
    /// When this entry was cached
    pub cached_at: Instant,
    /// Size of the cached entry in bytes
    pub size_bytes: usize,
}

/// Back/Forward Cache for instant navigation
pub struct BFCache {
    /// URL -> cached page entry
    entries: HashMap<String, BFCacheEntry>,
    /// Maximum number of cached pages
    max_entries: usize,
    /// Maximum total cache size (bytes)
    max_total_size: usize,
    /// Current total size
    total_size: usize,
    /// Cache hit/miss statistics
    hits: u64,
    misses: u64,
}

impl BFCache {
    pub fn new() -> Self {
        BFCache {
            entries: HashMap::new(),
            max_entries: 50,
            max_total_size: 500 * 1024 * 1024, // 500 MB
            total_size: 0,
            hits: 0,
            misses: 0,
        }
    }

    /// Store a page in the back/forward cache
    pub fn store(&mut self, url: &str, title: &str, dom_state: Vec<u8>,
                 scroll_x: f64, scroll_y: f64, zoom_level: f64) {
        let size = dom_state.len();

        // Evict entries if needed
        while self.entries.len() >= self.max_entries
            || self.total_size + size > self.max_total_size
        {
            self.evict_oldest();
        }

        let entry = BFCacheEntry {
            url: url.to_string(),
            title: title.to_string(),
            dom_state,
            scroll_x,
            scroll_y,
            zoom_level,
            cached_at: Instant::now(),
            size_bytes: size,
        };

        self.total_size += size;
        self.entries.insert(url.to_string(), entry);
    }

    /// Restore a page from the back/forward cache
    pub fn restore(&mut self, url: &str) -> Option<BFCacheEntry> {
        if let Some(entry) = self.entries.remove(url) {
            self.total_size -= entry.size_bytes;
            self.hits += 1;
            Some(entry)
        } else {
            self.misses += 1;
            None
        }
    }

    /// Check if a URL is in the cache
    pub fn contains(&self, url: &str) -> bool {
        self.entries.contains_key(url)
    }

    /// Get the number of cached entries
    pub fn entry_count(&self) -> usize {
        self.entries.len()
    }

    /// Get total cache size
    pub fn total_size(&self) -> usize {
        self.total_size
    }

    /// Get cache hit rate
    pub fn hit_rate(&self) -> f64 {
        let total = self.hits + self.misses;
        if total == 0 { 0.0 } else { self.hits as f64 / total as f64 }
    }

    /// Clear all cached entries
    pub fn clear(&mut self) {
        self.entries.clear();
        self.total_size = 0;
    }

    /// Get statistics
    pub fn stats(&self) -> BFCacheStats {
        BFCacheStats {
            entries: self.entries.len(),
            total_size: self.total_size,
            hits: self.hits,
            misses: self.misses,
            hit_rate: self.hit_rate(),
        }
    }

    fn evict_oldest(&mut self) {
        let mut oldest_url: Option<String> = None;
        let mut oldest_time = Instant::now();

        for (url, entry) in &self.entries {
            if entry.cached_at < oldest_time {
                oldest_time = entry.cached_at;
                oldest_url = Some(url.clone());
            }
        }

        if let Some(url) = oldest_url {
            if let Some(entry) = self.entries.remove(&url) {
                self.total_size -= entry.size_bytes;
            }
        }
    }
}

#[derive(Debug, Clone)]
pub struct BFCacheStats {
    pub entries: usize,
    pub total_size: usize,
    pub hits: u64,
    pub misses: u64,
    pub hit_rate: f64,
}

impl Default for BFCache {
    fn default() -> Self {
        Self::new()
    }
}
