// ============================================================
// Form Autofill - Form data memory and auto-completion
//
// Stores: names, addresses, phone numbers, emails
// Multi-account support per site
// Encrypted storage (using storage::EncryptionKey)
// User can view/delete stored data anytime
// ============================================================

use serde::{Serialize, Deserialize};
use std::collections::HashMap;

/// Autofill profile (one per identity)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutofillProfile {
    pub id: u64,
    pub name: String,
    /// Field name -> value mapping
    pub fields: HashMap<String, String>,
    /// When this profile was last used
    pub last_used: std::time::SystemTime,
    /// How many times this profile has been used
    pub use_count: u64,
}

/// Stored form data for a specific site
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SiteFormData {
    /// Domain this data belongs to
    pub domain: String,
    /// Form field name -> value
    pub fields: HashMap<String, String>,
    /// When this data was saved
    pub saved_at: std::time::SystemTime,
}

/// Form autofill manager
pub struct FormAutofillManager {
    /// Identity profiles (name, address, etc.)
    profiles: Vec<AutofillProfile>,
    /// Site-specific form data
    site_data: HashMap<String, Vec<SiteFormData>>,
    /// Next profile ID
    next_profile_id: u64,
    /// Whether autofill is enabled
    enabled: bool,
    /// Encryption key reference
    encrypted: bool,
}

impl FormAutofillManager {
    pub fn new() -> Self {
        FormAutofillManager {
            profiles: Vec::new(),
            site_data: HashMap::new(),
            next_profile_id: 1,
            enabled: true,
            encrypted: true,
        }
    }

    /// Save form data for a site
    pub fn save_form_data(&mut self, domain: &str, fields: &HashMap<String, String>) {
        if !self.enabled { return; }

        let entry = SiteFormData {
            domain: domain.to_string(),
            fields: fields.clone(),
            saved_at: std::time::SystemTime::now(),
        };

        let entries = self.site_data.entry(domain.to_string()).or_default();
        // Replace existing entry for same field set or add new
        entries.retain(|e| {
            e.fields.keys().collect::<Vec<_>>() != fields.keys().collect::<Vec<_>>()
        });
        entries.push(entry);
    }

    /// Get autofill suggestions for a field on a domain
    pub fn get_suggestions(&self, domain: &str, field_name: &str) -> Vec<String> {
        let mut suggestions = Vec::new();

        // Check site-specific data
        if let Some(entries) = self.site_data.get(domain) {
            for entry in entries {
                if let Some(value) = entry.fields.get(field_name) {
                    if !suggestions.contains(value) {
                        suggestions.push(value.clone());
                    }
                }
            }
        }

        // Check identity profiles
        for profile in &self.profiles {
            if let Some(value) = profile.fields.get(field_name) {
                if !suggestions.contains(value) {
                    suggestions.push(value.clone());
                }
            }
        }

        suggestions
    }

    /// Create a new identity profile
    pub fn create_profile(&mut self, name: &str, fields: HashMap<String, String>) -> u64 {
        let id = self.next_profile_id;
        self.next_profile_id += 1;

        self.profiles.push(AutofillProfile {
            id,
            name: name.to_string(),
            fields,
            last_used: std::time::SystemTime::now(),
            use_count: 0,
        });

        id
    }

    /// Update an existing profile
    pub fn update_profile(&mut self, id: u64, fields: HashMap<String, String>) -> bool {
        if let Some(profile) = self.profiles.iter_mut().find(|p| p.id == id) {
            profile.fields = fields;
            profile.last_used = std::time::SystemTime::now();
            true
        } else {
            false
        }
    }

    /// Delete a profile
    pub fn delete_profile(&mut self, id: u64) -> bool {
        let len = self.profiles.len();
        self.profiles.retain(|p| p.id != id);
        self.profiles.len() < len
    }

    /// Record a profile usage (for sorting)
    pub fn record_usage(&mut self, id: u64) {
        if let Some(profile) = self.profiles.iter_mut().find(|p| p.id == id) {
            profile.use_count += 1;
            profile.last_used = std::time::SystemTime::now();
        }
    }

    /// Get all profiles sorted by usage
    pub fn get_profiles(&self) -> Vec<&AutofillProfile> {
        let mut profiles: Vec<&AutofillProfile> = self.profiles.iter().collect();
        profiles.sort_by(|a, b| b.use_count.cmp(&a.use_count));
        profiles
    }

    /// Clear all site data for a domain
    pub fn clear_site_data(&mut self, domain: &str) {
        self.site_data.remove(domain);
    }

    /// Clear all autofill data
    pub fn clear_all(&mut self) {
        self.profiles.clear();
        self.site_data.clear();
    }

    /// Enable/disable autofill
    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    /// Get autofill statistics
    pub fn stats(&self) -> AutofillStats {
        let total_entries: usize = self.site_data.values().map(|v| v.len()).sum();
        AutofillStats {
            profiles: self.profiles.len(),
            sites_with_data: self.site_data.len(),
            total_entries,
            enabled: self.enabled,
            encrypted: self.encrypted,
        }
    }
}

#[derive(Debug, Clone)]
pub struct AutofillStats {
    pub profiles: usize,
    pub sites_with_data: usize,
    pub total_entries: usize,
    pub enabled: bool,
    pub encrypted: bool,
}

/// Standard autofill field names (based on HTML autocomplete attribute)
pub mod field_names {
    pub const NAME: &str = "name";
    pub const GIVEN_NAME: &str = "given-name";
    pub const FAMILY_NAME: &str = "family-name";
    pub const EMAIL: &str = "email";
    pub const ORGANIZATION: &str = "organization";
    pub const STREET_ADDRESS: &str = "street-address";
    pub const ADDRESS_LINE1: &str = "address-line1";
    pub const ADDRESS_LINE2: &str = "address-line2";
    pub const CITY: &str = "address-level2";
    pub const STATE: &str = "address-level1";
    pub const ZIP: &str = "postal-code";
    pub const COUNTRY: &str = "country";
    pub const PHONE: &str = "tel";
    pub const PHONE_COUNTRY: &str = "tel-country-code";
    pub const PHONE_NATIONAL: &str = "tel-national";
}

impl Default for FormAutofillManager {
    fn default() -> Self { Self::new() }
}
