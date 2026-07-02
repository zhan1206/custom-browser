// ============================================================
// Service Workers & PWA Support
//
// Service Worker lifecycle: Register → Install → Activate → Fetch
// Cache API for offline storage
// Web App Manifest for PWA installation
// Background Sync & Push Notifications
// ============================================================

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use serde::{Serialize, Deserialize};

/// Service Worker lifecycle state
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SWState {
    /// Initial state before registration
    Parsed,
    /// Being installed (install event firing)
    Installing,
    /// Installed but not yet active (waiting)
    Installed,
    /// Activating (activate event firing)
    Activating,
    /// Active and controlling pages
    Activated,
    /// Being replaced by a new version
    Redundant,
    /// Error state
    Error,
}

/// A registered Service Worker
#[derive(Debug, Clone)]
pub struct ServiceWorker {
    pub id: u64,
    pub scope: String,
    pub script_url: String,
    pub state: SWState,
    /// Cache storage for this SW
    pub caches: HashMap<String, CacheStorage>,
    /// Pages controlled by this SW
    pub controlled_pages: Vec<u32>, // tab IDs
}

/// Cache API storage (Key-Value store for responses)
#[derive(Debug, Clone)]
pub struct CacheStorage {
    pub name: String,
    /// Request URL → Response data
    entries: HashMap<String, CachedResponse>,
    /// Total size in bytes
    total_size: usize,
}

#[derive(Debug, Clone)]
pub struct CachedResponse {
    pub url: String,
    pub status: u16,
    pub headers: HashMap<String, String>,
    pub body: Vec<u8>,
    pub cached_at: std::time::SystemTime,
}

/// Cache strategy for Service Worker fetch handling
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CacheStrategy {
    /// Try cache first, fallback to network
    CacheFirst,
    /// Try network first, fallback to cache
    NetworkFirst,
    /// Use cache, update from network in background
    StaleWhileRevalidate,
    /// Network only (no cache)
    NetworkOnly,
    /// Cache only (no network)
    CacheOnly,
}

/// Web App Manifest for PWA installation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebAppManifest {
    pub name: String,
    pub short_name: Option<String>,
    pub description: Option<String>,
    pub start_url: String,
    pub display: DisplayMode,
    pub background_color: Option<String>,
    pub theme_color: Option<String>,
    pub icons: Vec<ManifestIcon>,
    pub scope: Option<String>,
    pub orientation: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DisplayMode {
    Fullscreen,
    Standalone,
    MinimalUI,
    Browser,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManifestIcon {
    pub src: String,
    pub sizes: String,
    pub icon_type: Option<String>,
}

/// Service Worker manager
pub struct ServiceWorkerManager {
    /// All registered service workers
    workers: HashMap<u64, ServiceWorker>,
    /// Global Cache API (accessible via caches global)
    global_caches: HashMap<String, CacheStorage>,
    next_id: u64,
    /// Whether Service Workers are enabled
    enabled: bool,
    /// Background sync queue
    sync_queue: Vec<BackgroundSyncTask>,
    /// Push notification subscriptions
    push_subscriptions: Vec<PushSubscription>,
}

#[derive(Debug, Clone)]
pub struct BackgroundSyncTask {
    pub tag: String,
    pub url: String,
    pub retry_count: u32,
    pub max_retries: u32,
}

#[derive(Debug, Clone)]
pub struct PushSubscription {
    pub endpoint: String,
    pub keys: PushKeys,
}

#[derive(Debug, Clone)]
pub struct PushKeys {
    pub p256dh: String,
    pub auth: String,
}

impl ServiceWorkerManager {
    pub fn new() -> Self {
        ServiceWorkerManager {
            workers: HashMap::new(),
            global_caches: HashMap::new(),
            next_id: 1,
            enabled: true,
            sync_queue: Vec::new(),
            push_subscriptions: Vec::new(),
        }
    }

    /// Register a new Service Worker
    pub fn register(&mut self, scope: &str, script_url: &str) -> Result<u64, String> {
        // Check if a SW already exists for this scope
        for worker in self.workers.values() {
            if worker.scope == scope && worker.state == SWState::Activated {
                return Err(format!("Service Worker already registered for scope: {}", scope));
            }
        }

        let id = self.next_id;
        self.next_id += 1;

        let worker = ServiceWorker {
            id,
            scope: scope.to_string(),
            script_url: script_url.to_string(),
            state: SWState::Installing,
            caches: HashMap::new(),
            controlled_pages: Vec::new(),
        };

        self.workers.insert(id, worker);
        Ok(id)
    }

    /// Transition a Service Worker to the next lifecycle state
    pub fn transition(&mut self, id: u64, new_state: SWState) {
        if let Some(worker) = self.workers.get_mut(&id) {
            worker.state = new_state;
        }
    }

    /// Open a Cache API cache for a Service Worker
    pub fn cache_open(&mut self, worker_id: u64, cache_name: &str) -> &mut CacheStorage {
        let worker = self.workers.get_mut(&worker_id).unwrap();
        worker.caches.entry(cache_name.to_string())
            .or_insert_with(|| CacheStorage::new(cache_name))
    }

    /// Put a response into a cache
    pub fn cache_put(&mut self, worker_id: u64, cache_name: &str,
                     url: &str, response: CachedResponse) {
        let cache = self.cache_open(worker_id, cache_name);
        cache.put(url, response);
    }

    /// Match a request against all caches for a worker
    pub fn cache_match(&self, worker_id: u64, url: &str) -> Option<&CachedResponse> {
        let worker = self.workers.get(&worker_id)?;
        for cache in worker.caches.values() {
            if let Some(response) = cache.match_url(url) {
                return Some(response);
            }
        }
        None
    }

    /// Handle a fetch event through the SW with the given strategy
    pub fn handle_fetch(&self, worker_id: u64, url: &str, strategy: CacheStrategy) -> Option<&CachedResponse> {
        match strategy {
            CacheStrategy::CacheFirst | CacheStrategy::StaleWhileRevalidate => {
                self.cache_match(worker_id, url)
            }
            CacheStrategy::CacheOnly => {
                self.cache_match(worker_id, url)
            }
            _ => None, // NetworkFirst / NetworkOnly: go to network
        }
    }

    /// Add a background sync task
    pub fn add_sync_task(&mut self, tag: &str, url: &str) {
        self.sync_queue.push(BackgroundSyncTask {
            tag: tag.to_string(),
            url: url.to_string(),
            retry_count: 0,
            max_retries: 3,
        });
    }

    /// Process background sync queue (called when network is restored)
    pub fn process_sync_queue(&mut self) -> Vec<BackgroundSyncTask> {
        let tasks: Vec<BackgroundSyncTask> = self.sync_queue.drain(..).collect();
        tasks
    }

    /// Parse a Web App Manifest from JSON
    pub fn parse_manifest(json: &str) -> Result<WebAppManifest, String> {
        serde_json::from_str(json)
            .map_err(|e| format!("Invalid manifest.json: {}", e))
    }

    /// Get Service Worker statistics
    pub fn stats(&self) -> SWStats {
        let total_cached: usize = self.workers.values()
            .flat_map(|w| w.caches.values())
            .map(|c| c.entry_count())
            .sum();
        SWStats {
            registered_workers: self.workers.len(),
            active_workers: self.workers.values()
                .filter(|w| w.state == SWState::Activated).count(),
            total_cached_responses: total_cached,
            sync_queue_size: self.sync_queue.len(),
        }
    }
}

impl CacheStorage {
    pub fn new(name: &str) -> Self {
        CacheStorage {
            name: name.to_string(),
            entries: HashMap::new(),
            total_size: 0,
        }
    }

    pub fn put(&mut self, url: &str, response: CachedResponse) {
        self.total_size += response.body.len();
        self.entries.insert(url.to_string(), response);
    }

    pub fn match_url(&self, url: &str) -> Option<&CachedResponse> {
        self.entries.get(url)
    }

    pub fn delete(&mut self, url: &str) -> bool {
        if let Some(entry) = self.entries.remove(url) {
            self.total_size -= entry.body.len();
            true
        } else {
            false
        }
    }

    pub fn entry_count(&self) -> usize {
        self.entries.len()
    }

    pub fn total_size(&self) -> usize {
        self.total_size
    }
}

#[derive(Debug, Clone)]
pub struct SWStats {
    pub registered_workers: usize,
    pub active_workers: usize,
    pub total_cached_responses: usize,
    pub sync_queue_size: usize,
}

impl Default for ServiceWorkerManager {
    fn default() -> Self { Self::new() }
}
