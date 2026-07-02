// ============================================================
// Find-in-Page (Ctrl+F) - Page Search with Highlights
//
// Features:
//   - Keyword highlighting with configurable colors
//   - Match navigation (next/previous)
//   - Match counter (e.g., "3 of 15")
//   - Case-sensitive / whole-word matching
//   - Regex support (optional)
//   - Cross-tab search (optional)
// ============================================================

use std::collections::HashMap;

/// Find-in-page state
#[derive(Debug, Clone)]
pub struct FindState {
    /// Current search query
    pub query: String,
    /// Whether search is case-sensitive
    pub case_sensitive: bool,
    /// Whether to match whole words only
    pub whole_word: bool,
    /// Whether to use regex
    pub use_regex: bool,
    /// All match positions: (start_byte, end_byte)
    pub matches: Vec<(usize, usize)>,
    /// Current match index (0-based)
    pub current_match: usize,
    /// Whether the find bar is visible
    pub visible: bool,
    /// Highlight color for all matches
    pub highlight_color: String,
    /// Highlight color for the active match
    pub active_highlight_color: String,
}

impl Default for FindState {
    fn default() -> Self {
        FindState {
            query: String::new(),
            case_sensitive: false,
            whole_word: false,
            use_regex: false,
            matches: Vec::new(),
            current_match: 0,
            visible: false,
            highlight_color: "#FFFF00".into(),       // Yellow
            active_highlight_color: "#FFA500".into(), // Orange
        }
    }
}

/// Find-in-page engine
pub struct FindInPage {
    /// Per-tab find state
    states: HashMap<u32, FindState>,
}

impl FindInPage {
    pub fn new() -> Self {
        FindInPage { states: HashMap::new() }
    }

    /// Start/update a search in a tab
    pub fn search(&mut self, tab_id: u32, query: &str, content: &str,
                  case_sensitive: bool, whole_word: bool) -> FindResult {
        let state = self.states.entry(tab_id).or_default();
        state.query = query.to_string();
        state.case_sensitive = case_sensitive;
        state.whole_word = whole_word;
        state.matches.clear();
        state.current_match = 0;
        state.visible = true;

        if query.is_empty() {
            return FindResult {
                total_matches: 0,
                current_index: 0,
                matches: Vec::new(),
            };
        }

        // Find all matches
        let search_content = if case_sensitive { content.to_string() }
            else { content.to_lowercase() };
        let search_query = if case_sensitive { query.to_string() }
            else { query.to_lowercase() };

        let mut pos = 0;
        while let Some(start) = search_content[pos..].find(&search_query) {
            let abs_start = pos + start;
            let abs_end = abs_start + search_query.len();

            if whole_word {
                // Check word boundaries
                let is_word_start = abs_start == 0
                    || !content.as_bytes().get(abs_start - 1).map(|b| b.is_ascii_alphanumeric()).unwrap_or(false);
                let is_word_end = abs_end >= content.len()
                    || !content.as_bytes().get(abs_end).map(|b| b.is_ascii_alphanumeric()).unwrap_or(false);
                if is_word_start && is_word_end {
                    state.matches.push((abs_start, abs_end));
                }
            } else {
                state.matches.push((abs_start, abs_end));
            }
            pos = abs_start + 1;
        }

        let total = state.matches.len();
        FindResult {
            total_matches: total,
            current_index: if total > 0 { 1 } else { 0 },
            matches: state.matches.clone(),
        }
    }

    /// Navigate to the next match
    pub fn next_match(&mut self, tab_id: u32) -> Option<usize> {
        if let Some(state) = self.states.get_mut(&tab_id) {
            if state.matches.is_empty() { return None; }
            state.current_match = (state.current_match + 1) % state.matches.len();
            Some(state.current_match + 1) // 1-based index
        } else {
            None
        }
    }

    /// Navigate to the previous match
    pub fn prev_match(&mut self, tab_id: u32) -> Option<usize> {
        if let Some(state) = self.states.get_mut(&tab_id) {
            if state.matches.is_empty() { return None; }
            if state.current_match == 0 {
                state.current_match = state.matches.len() - 1;
            } else {
                state.current_match -= 1;
            }
            Some(state.current_match + 1)
        } else {
            None
        }
    }

    /// Get the active match position
    pub fn active_match(&self, tab_id: u32) -> Option<(usize, usize)> {
        self.states.get(&tab_id)
            .and_then(|s| s.matches.get(s.current_match))
            .copied()
    }

    /// Close the find bar
    pub fn close(&mut self, tab_id: u32) {
        if let Some(state) = self.states.get_mut(&tab_id) {
            state.visible = false;
            state.matches.clear();
            state.current_match = 0;
        }
    }

    /// Get match statistics
    pub fn stats(&self, tab_id: u32) -> FindStats {
        if let Some(state) = self.states.get(&tab_id) {
            FindStats {
                total: state.matches.len(),
                current: if state.matches.is_empty() { 0 } else { state.current_match + 1 },
                visible: state.visible,
                query: state.query.clone(),
            }
        } else {
            FindStats { total: 0, current: 0, visible: false, query: String::new() }
        }
    }

    /// Generate highlighted HTML for display
    pub fn highlight_content(&self, tab_id: u32, content: &str) -> String {
        let state = match self.states.get(&tab_id) {
            Some(s) => s,
            None => return content.to_string(),
        };

        if state.matches.is_empty() || state.query.is_empty() {
            return content.to_string();
        }

        let mut result = String::with_capacity(content.len() * 2);
        let mut last_end = 0;

        for (i, &(start, end)) in state.matches.iter().enumerate() {
            // Text before this match
            result.push_str(&content[last_end..start]);

            // Highlighted match
            let is_active = i == state.current_match;
            let color = if is_active { &state.active_highlight_color } else { &state.highlight_color };
            result.push_str(&format!(
                "<mark style=\"background-color:{};{}\">{}</mark>",
                color,
                if is_active { "border: 1px solid red;" } else { "" },
                &content[start..end]
            ));

            last_end = end;
        }

        // Remaining text
        result.push_str(&content[last_end..]);
        result
    }
}

/// Search result
#[derive(Debug, Clone)]
pub struct FindResult {
    pub total_matches: usize,
    pub current_index: usize,
    pub matches: Vec<(usize, usize)>,
}

/// Find statistics for UI display
#[derive(Debug, Clone)]
pub struct FindStats {
    pub total: usize,
    pub current: usize,
    pub visible: bool,
    pub query: String,
}

/// Cross-tab search (optional advanced feature)
pub struct CrossTabSearch {
    /// Tab ID -> page content cache
    page_cache: HashMap<u32, String>,
    /// Search results: tab_id -> FindResult
    results: HashMap<u32, FindResult>,
}

impl CrossTabSearch {
    pub fn new() -> Self {
        CrossTabSearch { page_cache: HashMap::new(), results: HashMap::new() }
    }

    /// Cache a tab's content for cross-tab search
    pub fn cache_tab_content(&mut self, tab_id: u32, content: &str) {
        self.page_cache.insert(tab_id, content.to_string());
    }

    /// Search across all cached tabs
    pub fn search_all(&mut self, query: &str) -> Vec<(u32, FindResult)> {
        self.results.clear();
        let mut all_results = Vec::new();

        for (&tab_id, content) in &self.page_cache {
            let mut finder = FindInPage::new();
            let result = finder.search(tab_id, query, content, false, false);
            self.results.insert(tab_id, result.clone());
            if result.total_matches > 0 {
                all_results.push((tab_id, result));
            }
        }

        all_results.sort_by_key(|(_, r)| -(r.total_matches as i32));
        all_results
    }
}

impl Default for FindInPage {
    fn default() -> Self { Self::new() }
}

impl Default for CrossTabSearch {
    fn default() -> Self { Self::new() }
}
