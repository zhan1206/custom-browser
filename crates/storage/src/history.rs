// Browsing History Management
// Supports: time-based filtering, search, CRUD operations

use serde::{Serialize, Deserialize};
use std::time::{SystemTime, Duration, UNIX_EPOCH};

/// A history entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub id: Option<u64>,
    pub url: String,
    pub title: String,
    pub visit_count: u32,
    pub last_visited: SystemTime,
}

/// Time range for history filtering
#[derive(Debug, Clone, PartialEq)]
pub enum TimeRange {
    Today,
    Yesterday,
    Last7Days,
    Last30Days,
    All,
    Custom { start: SystemTime, end: SystemTime },
}

/// History manager
pub struct HistoryManager {
    entries: Vec<HistoryEntry>,
    next_id: u64,
}

impl HistoryManager {
    pub fn new() -> Self {
        HistoryManager {
            entries: Vec::new(),
            next_id: 1,
        }
    }

    /// Add or update a history entry
    pub fn add_visit(&mut self, url: &str, title: &str) {
        if let Some(entry) = self.entries.iter_mut().find(|e| e.url == url) {
            entry.visit_count += 1;
            entry.last_visited = SystemTime::now();
            entry.title = title.to_string();
        } else {
            self.entries.push(HistoryEntry {
                id: Some(self.next_id),
                url: url.to_string(),
                title: title.to_string(),
                visit_count: 1,
                last_visited: SystemTime::now(),
            });
            self.next_id += 1;
        }
    }

    /// Get recent history entries
    pub fn get_recent(&self, limit: usize) -> Vec<&HistoryEntry> {
        let mut entries: Vec<&HistoryEntry> = self.entries.iter().collect();
        entries.sort_by(|a, b| b.last_visited.cmp(&a.last_visited));
        entries.truncate(limit);
        entries
    }

    /// Get today's history
    pub fn get_today(&self) -> Vec<&HistoryEntry> {
        let start_of_today = start_of_day(SystemTime::now());
        self.filter_by_time(start_of_today, SystemTime::now())
    }

    /// Get yesterday's history
    pub fn get_yesterday(&self) -> Vec<&HistoryEntry> {
        let start_of_yesterday = start_of_day(SystemTime::now()) - Duration::from_secs(86400);
        let end_of_yesterday = start_of_day(SystemTime::now());
        self.filter_by_time(start_of_yesterday, end_of_yesterday)
    }

    /// Get last 7 days history
    pub fn get_last_7_days(&self) -> Vec<&HistoryEntry> {
        let seven_days_ago = SystemTime::now() - Duration::from_secs(7 * 86400);
        self.filter_by_time(seven_days_ago, SystemTime::now())
    }

    /// Get last 30 days history
    pub fn get_last_30_days(&self) -> Vec<&HistoryEntry> {
        let thirty_days_ago = SystemTime::now() - Duration::from_secs(30 * 86400);
        self.filter_by_time(thirty_days_ago, SystemTime::now())
    }

    /// Get history in a custom time range
    pub fn get_by_range(&self, range: TimeRange) -> Vec<&HistoryEntry> {
        match range {
            TimeRange::Today => self.get_today(),
            TimeRange::Yesterday => self.get_yesterday(),
            TimeRange::Last7Days => self.get_last_7_days(),
            TimeRange::Last30Days => self.get_last_30_days(),
            TimeRange::All => {
                let mut entries: Vec<&HistoryEntry> = self.entries.iter().collect();
                entries.sort_by(|a, b| b.last_visited.cmp(&a.last_visited));
                entries
            }
            TimeRange::Custom { start, end } => self.filter_by_time(start, end),
        }
    }

    /// Search history
    pub fn search(&self, query: &str) -> Vec<&HistoryEntry> {
        let query = query.to_lowercase();
        let mut results: Vec<&HistoryEntry> = self.entries.iter()
            .filter(|e| {
                e.title.to_lowercase().contains(&query)
                || e.url.to_lowercase().contains(&query)
            })
            .collect();
        results.sort_by(|a, b| b.last_visited.cmp(&a.last_visited));
        results
    }

    /// Delete a single entry
    pub fn delete_entry(&mut self, id: u64) -> bool {
        let len_before = self.entries.len();
        self.entries.retain(|e| e.id != Some(id));
        self.entries.len() < len_before
    }

    /// Clear entries in a time range
    pub fn clear_range(&mut self, range: TimeRange) -> usize {
        let entries_to_remove: Vec<u64> = self.get_by_range(range)
            .iter()
            .filter_map(|e| e.id)
            .collect();
        let count = entries_to_remove.len();
        self.entries.retain(|e| !entries_to_remove.contains(&e.id.unwrap_or(0)));
        count
    }

    /// Clear all history
    pub fn clear(&mut self) {
        self.entries.clear();
    }

    /// Clear entries older than a duration
    pub fn clear_older_than(&mut self, duration: Duration) -> usize {
        let cutoff = SystemTime::now() - duration;
        let len_before = self.entries.len();
        self.entries.retain(|e| e.last_visited >= cutoff);
        len_before - self.entries.len()
    }

    /// Get total entry count
    pub fn count(&self) -> usize {
        self.entries.len()
    }

    /// Export history as JSON
    pub fn to_json(&self) -> String {
        let entries: Vec<serde_json::Value> = self.entries.iter()
            .map(|e| serde_json::json!({
                "id": e.id,
                "url": e.url,
                "title": e.title,
                "visit_count": e.visit_count,
                "last_visited": e.last_visited.duration_since(UNIX_EPOCH).unwrap_or_default().as_secs(),
            }))
            .collect();
        serde_json::to_string(&entries).unwrap_or_else(|_| "[]".to_string())
    }

    // ============================================================
    // Helpers
    // ============================================================

    fn filter_by_time(&self, start: SystemTime, end: SystemTime) -> Vec<&HistoryEntry> {
        let mut results: Vec<&HistoryEntry> = self.entries.iter()
            .filter(|e| e.last_visited >= start && e.last_visited <= end)
            .collect();
        results.sort_by(|a, b| b.last_visited.cmp(&a.last_visited));
        results
    }
}

/// Get the start of today (midnight)
fn start_of_day(time: SystemTime) -> SystemTime {
    let duration_since_epoch = time.duration_since(UNIX_EPOCH).unwrap_or_default();
    let secs_since_midnight = duration_since_epoch.as_secs() % 86400;
    time - Duration::from_secs(secs_since_midnight)
}

impl Default for HistoryManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;

    #[test]
    fn test_add_and_get_recent() {
        let mut mgr = HistoryManager::new();
        mgr.add_visit("http://example.com", "Example");
        mgr.add_visit("http://test.com", "Test");
        
        let recent = mgr.get_recent(10);
        assert_eq!(recent.len(), 2);
    }

    #[test]
    fn test_get_today() {
        let mut mgr = HistoryManager::new();
        mgr.add_visit("http://example.com", "Example");
        
        let today = mgr.get_today();
        assert_eq!(today.len(), 1);
    }

    #[test]
    fn test_time_ranges() {
        let mut mgr = HistoryManager::new();
        mgr.add_visit("http://example.com", "Example");
        
        assert!(mgr.get_today().len() >= 1);
        assert!(mgr.get_last_7_days().len() >= 1);
        assert!(mgr.get_last_30_days().len() >= 1);
    }

    #[test]
    fn test_search() {
        let mut mgr = HistoryManager::new();
        mgr.add_visit("http://rust-lang.org", "Rust Programming");
        mgr.add_visit("http://python.org", "Python");
        
        let results = mgr.search("rust");
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].title, "Rust Programming");
    }

    #[test]
    fn test_clear_range() {
        let mut mgr = HistoryManager::new();
        mgr.add_visit("http://example.com", "Example");
        
        let count = mgr.clear_range(TimeRange::Today);
        assert!(count >= 1);
        assert_eq!(mgr.count(), 0);
    }

    #[test]
    fn test_delete_entry() {
        let mut mgr = HistoryManager::new();
        mgr.add_visit("http://example.com", "Example");
        
        assert!(mgr.delete_entry(1));
        assert_eq!(mgr.count(), 0);
    }
}
