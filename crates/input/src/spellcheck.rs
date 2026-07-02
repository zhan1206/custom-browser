// ============================================================
// Spell Checking - Hunspell integration
//
// Multi-language spell checking for text inputs and contenteditable.
// Uses Hunspell dictionaries (.aff + .dic files).
// ============================================================

use std::collections::{HashMap, HashSet};

/// Spell check suggestion
#[derive(Debug, Clone)]
pub struct SpellCheckResult {
    /// Whether the word is correctly spelled
    pub is_correct: bool,
    /// Suggested corrections (if incorrect)
    pub suggestions: Vec<String>,
}

/// Language-specific spell checker
pub struct SpellChecker {
    /// Language code (e.g., "en_US", "zh_CN")
    language: String,
    /// Known correct words
    dictionary: HashSet<String>,
    /// Hunspell affix rules
    affix_rules: HashMap<String, Vec<String>>,
    /// Whether spell checking is enabled
    enabled: bool,
}

impl SpellChecker {
    pub fn new(language: &str) -> Self {
        SpellChecker {
            language: language.to_string(),
            dictionary: HashSet::new(),
            affix_rules: HashMap::new(),
            enabled: true,
        }
    }

    /// Load a Hunspell dictionary
    pub fn load_dictionary(&mut self, _aff_data: &str, dic_data: &str) -> Result<(), String> {
        // Parse .dic file: each line is a word (optionally with flags)
        for line in dic_data.lines() {
            let word = line.split('/').next().unwrap_or("").trim().to_lowercase();
            if !word.is_empty() && !word.starts_with(|c: char| c.is_numeric()) {
                self.dictionary.insert(word);
            }
        }
        Ok(())
    }

    /// Check if a word is spelled correctly
    pub fn check(&self, word: &str) -> SpellCheckResult {
        if !self.enabled {
            return SpellCheckResult { is_correct: true, suggestions: Vec::new() };
        }

        let lower = word.to_lowercase();

        // Skip words that are too short, numbers, or URLs
        if lower.len() <= 1 || lower.chars().all(|c| c.is_numeric() || c.is_ascii_punctuation()) {
            return SpellCheckResult { is_correct: true, suggestions: Vec::new() };
        }

        if self.dictionary.contains(&lower) {
            return SpellCheckResult { is_correct: true, suggestions: Vec::new() };
        }

        // Generate suggestions (edit distance based)
        let suggestions = self.generate_suggestions(&lower);
        SpellCheckResult {
            is_correct: false,
            suggestions,
        }
    }

    /// Generate spelling suggestions using edit distance
    fn generate_suggestions(&self, word: &str) -> Vec<String> {
        let mut candidates: Vec<(usize, &String)> = self.dictionary.iter()
            .filter_map(|dict_word| {
                let dist = Self::edit_distance(word, dict_word);
                if dist <= 2 {
                    Some((dist, dict_word))
                } else {
                    None
                }
            })
            .collect();

        candidates.sort_by_key(|(dist, _)| *dist);
        candidates.truncate(5);
        candidates.into_iter().map(|(_, w)| w.clone()).collect()
    }

    /// Levenshtein edit distance
    fn edit_distance(a: &str, b: &str) -> usize {
        let a_chars: Vec<char> = a.chars().collect();
        let b_chars: Vec<char> = b.chars().collect();
        let m = a_chars.len();
        let n = b_chars.len();

        let mut dp = vec![vec![0usize; n + 1]; m + 1];
        for i in 0..=m { dp[i][0] = i; }
        for j in 0..=n { dp[0][j] = j; }

        for i in 1..=m {
            for j in 1..=n {
                let cost = if a_chars[i - 1] == b_chars[j - 1] { 0 } else { 1 };
                dp[i][j] = (dp[i - 1][j] + 1)
                    .min(dp[i][j - 1] + 1)
                    .min(dp[i - 1][j - 1] + cost);
            }
        }
        dp[m][n]
    }

    /// Enable/disable spell checking
    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    /// Get dictionary word count
    pub fn word_count(&self) -> usize {
        self.dictionary.len()
    }
}

impl Default for SpellChecker {
    fn default() -> Self {
        Self::new("en_US")
    }
}
