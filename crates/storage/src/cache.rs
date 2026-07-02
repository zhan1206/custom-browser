// HTTP Cache - LRU-based disk cache

use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{SystemTime, Duration};
use log::debug;

/// A cache entry
struct CacheEntry {
    key: String,
    data: Vec<u8>,
    size: usize,
    last_accessed: SystemTime,
    hit_count: u64,
}

/// LRU Cache manager
pub struct CacheManager {
    entries: HashMap<String, CacheEntry>,
    max_size: usize,
    current_size: usize,
    cache_dir: PathBuf,
}

impl CacheManager {
    pub fn new(cache_dir: PathBuf) -> Self {
        CacheManager {
            entries: HashMap::new(),
            max_size: 100 * 1024 * 1024, // 100MB default
            current_size: 0,
            cache_dir,
        }
    }

    /// Initialize cache directory
    pub fn init(&mut self) -> Result<(), String> {
        std::fs::create_dir_all(&self.cache_dir)
            .map_err(|e| format!("Failed to create cache dir: {}", e))?;
        debug!("Cache initialized at: {:?}", self.cache_dir);
        Ok(())
    }

    /// Get a cached item
    pub fn get(&mut self, key: &str) -> Option<&[u8]> {
        if let Some(entry) = self.entries.get_mut(key) {
            entry.last_accessed = SystemTime::now();
            entry.hit_count += 1;
            Some(&entry.data)
        } else {
            None
        }
    }

    /// Store an item in the cache
    pub fn put(&mut self, key: &str, data: Vec<u8>) {
        let size = data.len();
        
        // If item is too large for cache, skip it
        if size > self.max_size / 4 {
            return;
        }
        
        // Evict entries if needed
        while self.current_size + size > self.max_size {
            self.evict_lru();
        }
        
        self.current_size += size;
        self.entries.insert(key.to_string(), CacheEntry {
            key: key.to_string(),
            data,
            size,
            last_accessed: SystemTime::now(),
            hit_count: 0,
        });
    }

    /// Remove a cached item
    pub fn remove(&mut self, key: &str) {
        if let Some(entry) = self.entries.remove(key) {
            self.current_size -= entry.size;
        }
    }

    /// Clear all cache
    pub fn clear(&mut self) {
        self.entries.clear();
        self.current_size = 0;
        debug!("Cache cleared");
    }

    /// Get cache statistics
    pub fn stats(&self) -> CacheStats {
        CacheStats {
            entry_count: self.entries.len(),
            total_size: self.current_size,
            max_size: self.max_size,
        }
    }

    fn evict_lru(&mut self) {
        // Find the least recently used entry
        let mut oldest_key: Option<String> = None;
        let mut oldest_time = SystemTime::now();
        
        for (key, entry) in &self.entries {
            if entry.last_accessed < oldest_time {
                oldest_time = entry.last_accessed;
                oldest_key = Some(key.clone());
            }
        }
        
        if let Some(key) = oldest_key {
            self.remove(&key);
        }
    }
}

/// Cache statistics
#[derive(Debug)]
pub struct CacheStats {
    pub entry_count: usize,
    pub total_size: usize,
    pub max_size: usize,
}

impl Default for CacheManager {
    fn default() -> Self {
        Self::new(PathBuf::from("./browser_data/cache"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cache_put_get() {
        let mut cache = CacheManager::new(PathBuf::from("./test_cache"));
        cache.put("test_key", b"test_data".to_vec());
        
        let result = cache.get("test_key");
        assert!(result.is_some());
        assert_eq!(result.unwrap(), b"test_data");
    }

    #[test]
    fn test_cache_clear() {
        let mut cache = CacheManager::new(PathBuf::from("./test_cache"));
        cache.put("key1", b"data1".to_vec());
        cache.put("key2", b"data2".to_vec());
        
        let stats = cache.stats();
        assert_eq!(stats.entry_count, 2);
        
        cache.clear();
        assert_eq!(cache.stats().entry_count, 0);
    }
}
