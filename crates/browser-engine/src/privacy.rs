// ============================================================
// Privacy Enhancement System
//
// - EasyList/EasyPrivacy filter format support
// - Privacy score panel (per-site tracker/cookie/encryption rating)
// - Cookie auto-cleanup with site whitelist
// - Referrer policy enforcement
// - Granular browsing data clearing
// - Privacy Sandbox interface reservation
// ============================================================

use std::collections::{HashMap, HashSet};
use std::time::{SystemTime, Duration};

/// Filter rule from EasyList/EasyPrivacy format
#[derive(Debug, Clone)]
pub struct FilterRule {
    pub raw: String,
    pub rule_type: FilterRuleType,
    pub pattern: String,
    /// Domains where this rule applies (None = all)
    pub domains: Option<Vec<String>>,
    /// Domains excluded from this rule
    pub exclude_domains: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilterRuleType {
    /// Block the request entirely
    Block,
    /// Allow (exception rule, starts with @@)
    Allow,
    /// Hide element (cosmetic filter, starts with ##)
    HideElement,
    /// Block and collapse element
    BlockAndCollapse,
}

/// Filter list manager for ad/tracker blocking
pub struct FilterListManager {
    /// All loaded filter rules
    rules: Vec<FilterRule>,
    /// Blocked domains (fast lookup)
    blocked_domains: HashSet<String>,
    /// Whitelisted domains (user exceptions)
    whitelist: HashSet<String>,
    /// Statistics
    total_blocked: u64,
    blocked_by_rule: HashMap<String, u64>,
    /// Filter list subscription URLs
    subscriptions: Vec<FilterSubscription>,
}

#[derive(Debug, Clone)]
pub struct FilterSubscription {
    pub name: String,
    pub url: String,
    pub last_updated: SystemTime,
    pub rule_count: usize,
    pub enabled: bool,
}

impl FilterListManager {
    pub fn new() -> Self {
        FilterListManager {
            rules: Vec::new(),
            blocked_domains: HashSet::new(),
            whitelist: HashSet::new(),
            total_blocked: 0,
            blocked_by_rule: HashMap::new(),
            subscriptions: Vec::new(),
        }
    }

    /// Load default EasyList/EasyPrivacy rules
    pub fn load_default_lists(&mut self) {
        // EasyList (ad blocking)
        self.subscriptions.push(FilterSubscription {
            name: "EasyList".into(),
            url: "https://easylist.to/easylist/easylist.txt".into(),
            last_updated: SystemTime::now(),
            rule_count: 0,
            enabled: true,
        });
        // EasyPrivacy (tracker blocking)
        self.subscriptions.push(FilterSubscription {
            name: "EasyPrivacy".into(),
            url: "https://easylist.to/easylist/easyprivacy.txt".into(),
            last_updated: SystemTime::now(),
            rule_count: 0,
            enabled: true,
        });
        // Local Chinese filter list
        self.subscriptions.push(FilterSubscription {
            name: "CJX's Annoyance List".into(),
            url: "https://raw.githubusercontent.com/cjx82630/cjxlist/master/cjx-annoyance.txt".into(),
            last_updated: SystemTime::now(),
            rule_count: 0,
            enabled: false,
        });

        // Load built-in basic rules
        self.add_builtin_rules();
    }

    fn add_builtin_rules(&mut self) {
        let builtin = vec![
            "||doubleclick.net^",
            "||google-analytics.com^",
            "||googletagmanager.com^",
            "||facebook.net^$third-party",
            "||hotjar.com^",
            "||newrelic.com^",
            "||mixpanel.com^",
            "||amplitude.com^",
            "||segment.io^",
            "||scorecardresearch.com^",
            "||quantserve.com^",
            "||outbrain.com^",
            "||taboola.com^",
        ];
        for rule in builtin {
            self.rules.push(FilterRule {
                raw: rule.into(),
                rule_type: FilterRuleType::Block,
                pattern: rule.trim_start_matches("||").to_string(),
                domains: None,
                exclude_domains: Vec::new(),
            });
        }
    }

    /// Check if a URL should be blocked
    pub fn should_block(&self, url: &str, source_domain: &str) -> bool {
        if self.whitelist.contains(source_domain) {
            return false;
        }
        // Fast domain check
        for rule in &self.rules {
            if rule.rule_type == FilterRuleType::Block && url.contains(&rule.pattern) {
                return true;
            }
        }
        false
    }

    /// Add a domain to the whitelist
    pub fn whitelist_domain(&mut self, domain: &str) {
        self.whitelist.insert(domain.to_string());
    }

    /// Get statistics
    pub fn stats(&self) -> FilterStats {
        FilterStats {
            total_rules: self.rules.len(),
            subscriptions: self.subscriptions.len(),
            total_blocked: self.total_blocked,
            whitelisted_domains: self.whitelist.len(),
        }
    }
}

/// Privacy score for a website
#[derive(Debug, Clone)]
pub struct PrivacyScore {
    /// Overall score (0-100, higher = more private)
    pub score: u8,
    /// Number of trackers detected
    pub tracker_count: u32,
    /// Number of third-party cookies set
    pub third_party_cookies: u32,
    /// Whether the site uses HTTPS
    pub is_encrypted: bool,
    /// Whether the site has a privacy policy
    pub has_privacy_policy: bool,
    /// Grade: A+ through F
    pub grade: PrivacyGrade,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum PrivacyGrade {
    APLUS, A, B, C, D, F,
}

impl PrivacyScore {
    pub fn new() -> Self {
        PrivacyScore {
            score: 100,
            tracker_count: 0,
            third_party_cookies: 0,
            is_encrypted: false,
            has_privacy_policy: false,
            grade: PrivacyGrade::A,
        }
    }

    pub fn calculate_grade(&mut self) {
        let mut s = 100i32;
        s -= self.tracker_count as i32 * 5;
        s -= self.third_party_cookies as i32 * 3;
        if !self.is_encrypted { s -= 30; }
        s = s.max(0).min(100);
        self.score = s as u8;
        self.grade = match self.score {
            95..=100 => PrivacyGrade::APLUS,
            85..=94 => PrivacyGrade::A,
            70..=84 => PrivacyGrade::B,
            50..=69 => PrivacyGrade::C,
            30..=49 => PrivacyGrade::D,
            _ => PrivacyGrade::F,
        };
    }
}

/// Cookie auto-cleanup manager
pub struct CookieCleanupManager {
    /// Domains to always keep cookies for
    keep_list: HashSet<String>,
    /// Auto-cleanup enabled
    auto_cleanup: bool,
    /// Cleanup on browser exit
    cleanup_on_exit: bool,
}

impl CookieCleanupManager {
    pub fn new() -> Self {
        CookieCleanupManager {
            keep_list: HashSet::new(),
            auto_cleanup: false,
            cleanup_on_exit: false,
        }
    }

    /// Add domain to keep list
    pub fn keep_domain(&mut self, domain: &str) {
        self.keep_list.insert(domain.to_string());
    }

    /// Should cookies be kept for this domain?
    pub fn should_keep(&self, domain: &str) -> bool {
        self.keep_list.contains(domain)
    }
}

/// Referrer policy
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReferrerPolicy {
    NoReferrer,
    NoReferrerWhenDowngrade,
    Origin,
    OriginWhenCrossOrigin,
    SameOrigin,
    StrictOrigin,
    StrictOriginWhenCrossOrigin,
    UnsafeUrl,
}

impl Default for ReferrerPolicy {
    fn default() -> Self {
        ReferrerPolicy::StrictOriginWhenCrossOrigin
    }
}

/// Granular browsing data clearing
pub struct DataClearManager {
    /// Time ranges for clearing
    pub time_ranges: Vec<DataClearTimeRange>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DataClearTimeRange {
    LastHour,
    Last24Hours,
    Last7Days,
    Last4Weeks,
    AllTime,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DataClearType {
    BrowsingHistory,
    Cookies,
    Cache,
    FormData,
    Passwords,
    Downloads,
    All,
}

impl DataClearManager {
    pub fn new() -> Self {
        DataClearManager {
            time_ranges: vec![
                DataClearTimeRange::LastHour,
                DataClearTimeRange::Last24Hours,
                DataClearTimeRange::Last7Days,
                DataClearTimeRange::Last4Weeks,
                DataClearTimeRange::AllTime,
            ],
        }
    }

    /// Clear specific data types for a time range
    pub fn clear(&self, _types: &[DataClearType], _range: DataClearTimeRange) {
        // Clear specified data types within the time range
    }
}

/// Privacy Sandbox interface reservation
pub struct PrivacySandbox {
    /// Topics API (replacement for third-party cookie tracking)
    pub topics_enabled: bool,
    /// FLEDGE (remarketing without cross-site tracking)
    pub fledge_enabled: bool,
    /// Attribution Reporting
    pub attribution_enabled: bool,
    /// Shared Storage API
    pub shared_storage_enabled: bool,
    /// Whether Privacy Sandbox APIs are available
    pub available: bool,
}

impl PrivacySandbox {
    pub fn new() -> Self {
        PrivacySandbox {
            topics_enabled: false,
            fledge_enabled: false,
            attribution_enabled: false,
            shared_storage_enabled: false,
            available: false, // Not yet implemented
        }
    }
}

#[derive(Debug, Clone)]
pub struct FilterStats {
    pub total_rules: usize,
    pub subscriptions: usize,
    pub total_blocked: u64,
    pub whitelisted_domains: usize,
}

impl Default for FilterListManager { fn default() -> Self { Self::new() } }
impl Default for CookieCleanupManager { fn default() -> Self { Self::new() } }
impl Default for DataClearManager { fn default() -> Self { Self::new() } }
impl Default for PrivacySandbox { fn default() -> Self { Self::new() } }
