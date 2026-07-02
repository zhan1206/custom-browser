// ============================================================
// Resource Loading Scheduler & Performance Metrics
//
// Priority-based loading: Critical > High > Medium > Low > Idle
// Preload Scanner: parallel resource discovery during HTML parse
// Core Web Vitals: LCP, FID, CLS monitoring
// Bandwidth adaptation for weak network conditions
// ============================================================

use std::collections::{HashMap, BinaryHeap, VecDeque};
use std::cmp::Ordering;
use std::time::{Instant, Duration};

/// Resource loading priority
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LoadPriority {
    /// Critical: HTML, blocking CSS, fonts (must load first)
    Critical = 0,
    /// High: Above-fold images, critical JS
    High = 1,
    /// Medium: Below-fold images, non-critical CSS
    Medium = 2,
    /// Low: Async scripts, analytics
    Low = 3,
    /// Idle: Prefetch, lazy images, background resources
    Idle = 4,
}

/// A resource to load
#[derive(Debug, Clone)]
pub struct ResourceRequest {
    pub id: u64,
    pub url: String,
    pub resource_type: ResourceType,
    pub priority: LoadPriority,
    pub size_estimate: Option<u64>,
    pub enqueued_at: Instant,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResourceType {
    Document,   // HTML
    StyleSheet, // CSS
    Script,     // JS
    Image,      // Images
    Font,       // Web fonts
    Media,      // Video/Audio
    Fetch,      // XHR/Fetch
    Other,
}

/// Priority queue for resource loading
pub struct ResourceScheduler {
    /// Pending resource requests ordered by priority
    queue: BinaryHeap<PrioritizedRequest>,
    /// Currently loading resources
    in_flight: HashMap<u64, ResourceRequest>,
    /// Maximum concurrent requests
    max_concurrent: usize,
    /// Maximum connections per host
    max_per_host: usize,
    /// Current bandwidth estimate (bytes/sec)
    bandwidth_bps: u64,
    /// Whether bandwidth is limited
    is_weak_network: bool,
    /// Next request ID
    next_id: u64,
}

#[derive(Debug, Clone)]
struct PrioritizedRequest {
    resource: ResourceRequest,
}

impl Ord for PrioritizedRequest {
    fn cmp(&self, other: &Self) -> Ordering {
        // Reverse order: lower priority number = higher priority
        other.resource.priority.cmp(&self.resource.priority)
            .then(self.resource.enqueued_at.cmp(&other.resource.enqueued_at))
    }
}

impl PartialOrd for PrioritizedRequest {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for PrioritizedRequest {
    fn eq(&self, other: &Self) -> bool {
        self.resource.id == other.resource.id
    }
}

impl Eq for PrioritizedRequest {}

impl ResourceScheduler {
    pub fn new() -> Self {
        ResourceScheduler {
            queue: BinaryHeap::new(),
            in_flight: HashMap::new(),
            max_concurrent: 6,
            max_per_host: 2,
            bandwidth_bps: 10_000_000, // Assume 10 Mbps
            is_weak_network: false,
            next_id: 1,
        }
    }

    /// Enqueue a resource for loading
    pub fn enqueue(&mut self, url: &str, resource_type: ResourceType, priority: LoadPriority, size: Option<u64>) -> u64 {
        let id = self.next_id;
        self.next_id += 1;

        self.queue.push(PrioritizedRequest {
            resource: ResourceRequest {
                id,
                url: url.to_string(),
                resource_type,
                priority,
                size_estimate: size,
                enqueued_at: Instant::now(),
            }
        });
        id
    }

    /// Get the next batch of resources to load
    pub fn dequeue_batch(&mut self, count: usize) -> Vec<ResourceRequest> {
        let available = self.max_concurrent - self.in_flight.len();
        let count = count.min(available);
        let mut batch = Vec::with_capacity(count);

        while batch.len() < count {
            if let Some(prioritized) = self.queue.pop() {
                self.in_flight.insert(prioritized.resource.id, prioritized.resource.clone());
                batch.push(prioritized.resource);
            } else {
                break;
            }
        }

        batch
    }

    /// Mark a resource as loaded
    pub fn complete(&mut self, id: u64, bytes: u64, elapsed: Duration) {
        self.in_flight.remove(&id);

        // Update bandwidth estimate
        if elapsed.as_secs_f64() > 0.0 {
            self.bandwidth_bps = (bytes as f64 / elapsed.as_secs_f64()) as u64;
        }

        // Detect weak network (< 1 Mbps)
        self.is_weak_network = self.bandwidth_bps < 1_000_000;
    }

    /// Check if network is weak
    pub fn is_weak_network(&self) -> bool {
        self.is_weak_network
    }

    /// Get current bandwidth estimate
    pub fn bandwidth_bps(&self) -> u64 {
        self.bandwidth_bps
    }
}

/// Preload Scanner - scans HTML for resource hints during parsing
pub struct PreloadScanner {
    /// Discovered resource URLs
    discovered: Vec<ResourceHint>,
}

#[derive(Debug, Clone)]
pub struct ResourceHint {
    pub url: String,
    pub resource_type: ResourceType,
    pub hint_type: HintType,
    pub priority: LoadPriority,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HintType {
    /// <link rel="preload">
    Preload,
    /// <link rel="prefetch">
    Prefetch,
    /// <link rel="preconnect">
    Preconnect,
    /// <link rel="dns-prefetch">
    DnsPrefetch,
    /// Discovered via <img src>, <script src>, etc.
    Discovered,
}

impl PreloadScanner {
    pub fn new() -> Self {
        PreloadScanner { discovered: Vec::new() }
    }

    /// Scan an HTML chunk for resource hints
    pub fn scan(&mut self, html_chunk: &str) -> Vec<ResourceHint> {
        let mut hints = Vec::new();

        // Scan for <link> tags
        for link in Self::extract_tags(html_chunk, "link") {
            if let (Some(rel), Some(href)) = (Self::get_attr(&link, "rel"), Self::get_attr(&link, "href")) {
                let (hint_type, priority) = match rel.to_lowercase().as_str() {
                    "preload" => (HintType::Preload, LoadPriority::High),
                    "prefetch" => (HintType::Prefetch, LoadPriority::Low),
                    "preconnect" => (HintType::Preconnect, LoadPriority::Medium),
                    "dns-prefetch" => (HintType::DnsPrefetch, LoadPriority::Idle),
                    "stylesheet" => (HintType::Discovered, LoadPriority::Critical),
                    _ => continue,
                };
                hints.push(ResourceHint {
                    url: href,
                    resource_type: ResourceType::StyleSheet,
                    hint_type,
                    priority,
                });
            }
        }

        // Scan for <img> tags
        for img in Self::extract_tags(html_chunk, "img") {
            if let Some(src) = Self::get_attr(&img, "src") {
                let loading = Self::get_attr(&img, "loading").unwrap_or_default();
                let priority = if loading == "lazy" { LoadPriority::Idle } else { LoadPriority::High };
                hints.push(ResourceHint {
                    url: src,
                    resource_type: ResourceType::Image,
                    hint_type: HintType::Discovered,
                    priority,
                });
            }
        }

        // Scan for <script> tags
        for script in Self::extract_tags(html_chunk, "script") {
            if let Some(src) = Self::get_attr(&script, "src") {
                let is_async = script.contains("async");
                let is_defer = script.contains("defer");
                let priority = if is_async || is_defer { LoadPriority::Low } else { LoadPriority::High };
                hints.push(ResourceHint {
                    url: src,
                    resource_type: ResourceType::Script,
                    hint_type: HintType::Discovered,
                    priority,
                });
            }
        }

        self.discovered.extend(hints.clone());
        hints
    }

    fn extract_tags(html: &str, tag: &str) -> Vec<String> {
        let mut results = Vec::new();
        let open = format!("<{}", tag);
        let mut pos = 0;
        while let Some(start) = html[pos..].find(&open) {
            let abs_start = pos + start;
            if let Some(end) = html[abs_start..].find('>') {
                results.push(html[abs_start..abs_start + end + 1].to_string());
                pos = abs_start + end + 1;
            } else {
                break;
            }
        }
        results
    }

    fn get_attr(tag: &str, attr: &str) -> Option<String> {
        let patterns = [
            format!("{}=\"", attr),
            format!("{}='", attr),
            format!("{}=", attr),
        ];
        for pattern in &patterns {
            if let Some(start) = tag.find(pattern) {
                let value_start = start + pattern.len();
                let quote = if tag.as_bytes().get(start + pattern.len() - 1) == Some(&b'"') { '"' }
                    else if tag.as_bytes().get(start + pattern.len() - 1) == Some(&b'\'') { '\'' }
                    else { ' ' };
                if let Some(end) = tag[value_start..].find(quote) {
                    return Some(tag[value_start..value_start + end].to_string());
                }
            }
        }
        None
    }
}

/// Core Web Vitals monitoring
#[derive(Debug, Clone)]
pub struct CoreWebVitals {
    /// Largest Contentful Paint (ms)
    pub lcp: Option<f64>,
    /// First Input Delay (ms)
    pub fid: Option<f64>,
    /// Cumulative Layout Shift (score)
    pub cls: Option<f64>,
    /// First Contentful Paint (ms)
    pub fcp: Option<f64>,
    /// Time to Interactive (ms)
    pub tti: Option<f64>,
    /// Total Blocking Time (ms)
    pub tbt: Option<f64>,
    /// Navigation timing
    pub navigation_start: Option<Instant>,
    pub dom_content_loaded: Option<Instant>,
    pub page_loaded: Option<Instant>,
}

impl CoreWebVitals {
    pub fn new() -> Self {
        CoreWebVitals {
            lcp: None, fid: None, cls: None,
            fcp: None, tti: None, tbt: None,
            navigation_start: None,
            dom_content_loaded: None,
            page_loaded: None,
        }
    }

    /// Record navigation start
    pub fn record_navigation_start(&mut self) {
        self.navigation_start = Some(Instant::now());
    }

    /// Record DOM content loaded
    pub fn record_dom_loaded(&mut self) {
        self.dom_content_loaded = Some(Instant::now());
        if let Some(start) = self.navigation_start {
            self.fcp = Some(self.dom_content_loaded.unwrap().duration_since(start).as_secs_f64() * 1000.0);
        }
    }

    /// Record page load complete
    pub fn record_page_loaded(&mut self) {
        self.page_loaded = Some(Instant::now());
    }

    /// Record LCP (Largest Contentful Paint)
    pub fn record_lcp(&mut self, time_ms: f64) {
        self.lcp = Some(time_ms);
    }

    /// Record CLS (Cumulative Layout Shift)
    pub fn record_cls(&mut self, score: f64) {
        self.cls = Some(self.cls.unwrap_or(0.0) + score);
    }

    /// Get performance rating
    pub fn rating(&self) -> PerformanceRating {
        let lcp_ok = self.lcp.map(|v| v < 2500.0).unwrap_or(false);
        let fid_ok = self.fid.map(|v| v < 100.0).unwrap_or(false);
        let cls_ok = self.cls.map(|v| v < 0.1).unwrap_or(false);

        match (lcp_ok, fid_ok, cls_ok) {
            (true, true, true) => PerformanceRating::Good,
            (true, _, _) | (_, true, _) | (_, _, true) => PerformanceRating::NeedsImprovement,
            _ => PerformanceRating::Poor,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PerformanceRating {
    Good,
    NeedsImprovement,
    Poor,
}

impl Default for ResourceScheduler {
    fn default() -> Self { Self::new() }
}

impl Default for PreloadScanner {
    fn default() -> Self { Self::new() }
}

impl Default for CoreWebVitals {
    fn default() -> Self { Self::new() }
}
