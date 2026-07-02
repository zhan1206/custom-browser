// ============================================================
// Internationalization (i18n) & Localization (L10n)
//
// Multi-language UI framework with hot-reloadable language packs.
// RTL (Right-to-Left) layout support for Arabic, Hebrew, etc.
// Locale-aware date/time/number formatting and collation.
// ============================================================

use serde::{Serialize, Deserialize};
use std::collections::HashMap;

/// Supported language codes
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Language {
    English,
    ChineseSimplified,
    ChineseTraditional,
    Japanese,
    Korean,
    French,
    German,
    Spanish,
    Arabic,
    Hebrew,
    Russian,
    Portuguese,
    Italian,
    Dutch,
    Polish,
    Turkish,
}

impl Language {
    /// Get the BCP 47 language tag
    pub fn tag(&self) -> &str {
        match self {
            Language::English => "en",
            Language::ChineseSimplified => "zh-CN",
            Language::ChineseTraditional => "zh-TW",
            Language::Japanese => "ja",
            Language::Korean => "ko",
            Language::French => "fr",
            Language::German => "de",
            Language::Spanish => "es",
            Language::Arabic => "ar",
            Language::Hebrew => "he",
            Language::Russian => "ru",
            Language::Portuguese => "pt",
            Language::Italian => "it",
            Language::Dutch => "nl",
            Language::Polish => "pl",
            Language::Turkish => "tr",
        }
    }

    /// Check if this language is RTL
    pub fn is_rtl(&self) -> bool {
        matches!(self, Language::Arabic | Language::Hebrew)
    }

    /// Get native name
    pub fn native_name(&self) -> &str {
        match self {
            Language::English => "English",
            Language::ChineseSimplified => "简体中文",
            Language::ChineseTraditional => "繁體中文",
            Language::Japanese => "日本語",
            Language::Korean => "한국어",
            Language::French => "Français",
            Language::German => "Deutsch",
            Language::Spanish => "Español",
            Language::Arabic => "العربية",
            Language::Hebrew => "עברית",
            Language::Russian => "Русский",
            Language::Portuguese => "Português",
            Language::Italian => "Italiano",
            Language::Dutch => "Nederlands",
            Language::Polish => "Polski",
            Language::Turkish => "Türkçe",
        }
    }
}

/// A single translation entry
pub type TranslationMap = HashMap<String, String>;

/// Complete language pack
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LanguagePack {
    pub language: String,
    pub version: String,
    pub translations: TranslationMap,
    /// Plural rules for this language
    pub plural_rule: Option<String>,
}

/// Collation (sorting) rules
#[derive(Debug, Clone, Copy)]
pub enum CollationType {
    /// Default Unicode collation
    Default,
    /// Chinese: sort by Pinyin
    Pinyin,
    /// Chinese: sort by stroke count
    Stroke,
    /// Japanese: sort by Kana
    Kana,
}

/// i18n Manager
pub struct I18nManager {
    /// Currently active language
    current_language: Language,
    /// All loaded language packs
    loaded_packs: HashMap<Language, LanguagePack>,
    /// Whether RTL layout is active
    rtl_active: bool,
    /// Collation type for sorting
    collation: CollationType,
    /// Language pack directory
    pack_dir: std::path::PathBuf,
}

impl I18nManager {
    pub fn new(data_dir: &std::path::Path) -> Self {
        let mut manager = I18nManager {
            current_language: Language::English,
            loaded_packs: HashMap::new(),
            rtl_active: false,
            collation: CollationType::Default,
            pack_dir: data_dir.join("locales"),
        };

        // Load built-in English pack
        manager.load_builtin_english();
        manager
    }

    /// Load the built-in English translations
    fn load_builtin_english(&mut self) {
        let mut translations = TranslationMap::new();

        // Menu items
        translations.insert("menu.file".into(), "File");
        translations.insert("menu.edit".into(), "Edit");
        translations.insert("menu.view".into(), "View");
        translations.insert("menu.history".into(), "History");
        translations.insert("menu.bookmarks".into(), "Bookmarks");
        translations.insert("menu.tools".into(), "Tools");
        translations.insert("menu.help".into(), "Help");

        // File menu
        translations.insert("file.new_tab".into(), "New Tab");
        translations.insert("file.new_window".into(), "New Window");
        translations.insert("file.open_file".into(), "Open File...");
        translations.insert("file.save_page".into(), "Save Page As...");
        translations.insert("file.exit".into(), "Exit");

        // Edit menu
        translations.insert("edit.undo".into(), "Undo");
        translations.insert("edit.redo".into(), "Redo");
        translations.insert("edit.cut".into(), "Cut");
        translations.insert("edit.copy".into(), "Copy");
        translations.insert("edit.paste".into(), "Paste");
        translations.insert("edit.select_all".into(), "Select All");
        translations.insert("edit.find".into(), "Find...");

        // View menu
        translations.insert("view.bookmarks".into(), "Bookmarks");
        translations.insert("view.history".into(), "History");
        translations.insert("view.downloads".into(), "Downloads");
        translations.insert("view.zoom_in".into(), "Zoom In");
        translations.insert("view.zoom_out".into(), "Zoom Out");
        translations.insert("view.zoom_reset".into(), "Reset Zoom");
        translations.insert("view.full_screen".into(), "Full Screen");

        // Toolbar
        translations.insert("toolbar.back".into(), "Go back");
        translations.insert("toolbar.forward".into(), "Go forward");
        translations.insert("toolbar.refresh".into(), "Refresh");
        translations.insert("toolbar.home".into(), "Home");
        translations.insert("toolbar.stop".into(), "Stop");
        translations.insert("toolbar.new_tab".into(), "New tab");

        // Address bar
        translations.insert("address.placeholder".into(), "Search or enter URL...");
        translations.insert("address.search_engine".into(), "Search Engine");

        // Tabs
        translations.insert("tabs.new_tab".into(), "New Tab");
        translations.insert("tabs.loading".into(), "Loading...");
        translations.insert("tabs.error".into(), "Error");

        // Bookmarks
        translations.insert("bookmarks.add".into(), "Bookmark this page");
        translations.insert("bookmarks.manager".into(), "Bookmark Manager");
        translations.insert("bookmarks.bar".into(), "Bookmarks Bar");
        translations.insert("bookmarks.new_folder".into(), "New Folder");
        translations.insert("bookmarks.delete".into(), "Delete");
        translations.insert("bookmarks.edit".into(), "Edit");
        translations.insert("bookmarks.search".into(), "Search bookmarks...");

        // History
        translations.insert("history.title".into(), "History");
        translations.insert("history.search".into(), "Search history...");
        translations.insert("history.today".into(), "Today");
        translations.insert("history.yesterday".into(), "Yesterday");
        translations.insert("history.last_7_days".into(), "Last 7 Days");
        translations.insert("history.last_30_days".into(), "Last 30 Days");
        translations.insert("history.all".into(), "All Time");
        translations.insert("history.clear".into(), "Clear Browsing Data");
        translations.insert("history.delete_selected".into(), "Delete Selected");

        // Downloads
        translations.insert("downloads.title".into(), "Downloads");
        translations.insert("downloads.pause".into(), "Pause");
        translations.insert("downloads.resume".into(), "Resume");
        translations.insert("downloads.cancel".into(), "Cancel");
        translations.insert("downloads.open".into(), "Open File");
        translations.insert("downloads.clear".into(), "Clear Completed");

        // Settings
        translations.insert("settings.title".into(), "Settings");
        translations.insert("settings.general".into(), "General");
        translations.insert("settings.appearance".into(), "Appearance");
        translations.insert("settings.privacy".into(), "Privacy & Security");
        translations.insert("settings.data".into(), "Data");
        translations.insert("settings.homepage".into(), "Home page");
        translations.insert("settings.search_engine".into(), "Search engine");
        translations.insert("settings.download_path".into(), "Download path");
        translations.insert("settings.theme".into(), "Theme");
        translations.insert("settings.theme_light".into(), "Light");
        translations.insert("settings.theme_dark".into(), "Dark");
        translations.insert("settings.theme_system".into(), "Follow System");
        translations.insert("settings.save".into(), "Save");
        translations.insert("settings.cancel".into(), "Cancel");

        // Privacy
        translations.insert("privacy.tracker_blocking".into(), "Block known trackers and ads");
        translations.insert("privacy.third_party_cookies".into(), "Block third-party cookies");
        translations.insert("privacy.https_only".into(), "Always use HTTPS");
        translations.insert("privacy.do_not_track".into(), "Send \"Do Not Track\" request");
        translations.insert("privacy.clear_on_exit".into(), "Clear browsing data on exit");
        translations.insert("privacy.clear_now".into(), "Clear Browsing Data Now");

        // DevTools
        translations.insert("devtools.inspector".into(), "Element Inspector");
        translations.insert("devtools.console".into(), "JavaScript Console");
        translations.insert("devtools.network".into(), "Network Monitor");
        translations.insert("devtools.performance".into(), "Performance");
        translations.insert("devtools.memory".into(), "Memory");

        // Status
        translations.insert("status.ready".into(), "Ready");
        translations.insert("status.loading".into(), "Loading: %s");
        translations.insert("status.loaded".into(), "Loaded: %s");
        translations.insert("status.error".into(), "Error: %s");
        translations.insert("status.crashed".into(), "Page crashed - recovered");

        // About
        translations.insert("about.title".into(), "About Custom Browser");
        translations.insert("about.version".into(), "Version %s");
        translations.insert("about.description".into(), "A fully self-built web browser.");

        let pack = LanguagePack {
            language: "en".into(),
            version: "1.0".into(),
            translations,
            plural_rule: Some("n != 1".into()),
        };

        self.loaded_packs.insert(Language::English, pack);
    }

    /// Load a language pack from a JSON file
    pub fn load_language_pack(&mut self, lang: Language) -> Result<(), String> {
        let file_path = self.pack_dir.join(format!("{}.json", lang.tag()));
        if !file_path.exists() {
            return Err(format!("Language pack not found: {}", lang.tag()));
        }

        let json = std::fs::read_to_string(&file_path)
            .map_err(|e| format!("Failed to read: {}", e))?;
        let pack: LanguagePack = serde_json::from_str(&json)
            .map_err(|e| format!("Invalid language pack: {}", e))?;

        self.loaded_packs.insert(lang, pack);
        Ok(())
    }

    /// Switch to a different language
    pub fn switch_language(&mut self, lang: Language) -> Result<(), String> {
        // Load pack if not already loaded
        if !self.loaded_packs.contains_key(&lang) {
            self.load_language_pack(lang)?;
        }

        self.current_language = lang;
        self.rtl_active = lang.is_rtl();

        // Update collation for CJK languages
        self.collation = match lang {
            Language::ChineseSimplified | Language::ChineseTraditional => CollationType::Pinyin,
            Language::Japanese => CollationType::Kana,
            _ => CollationType::Default,
        };

        Ok(())
    }

    /// Get a translated string by key
    pub fn t(&self, key: &str) -> String {
        self.loaded_packs.get(&self.current_language)
            .and_then(|pack| pack.translations.get(key))
            .cloned()
            .unwrap_or_else(|| {
                // Fallback to English
                self.loaded_packs.get(&Language::English)
                    .and_then(|pack| pack.translations.get(key))
                    .cloned()
                    .unwrap_or_else(|| key.to_string())
            })
    }

    /// Get a translated string with substitution
    pub fn t_with(&self, key: &str, args: &[(&str, &str)]) -> String {
        let mut text = self.t(key);
        for (placeholder, value) in args {
            text = text.replace(&format!("%{}", placeholder), value);
        }
        text
    }

    /// Check if RTL layout is active
    pub fn is_rtl(&self) -> bool {
        self.rtl_active
    }

    /// Get current language
    pub fn current_language(&self) -> Language {
        self.current_language
    }

    /// Get available languages
    pub fn available_languages(&self) -> Vec<Language> {
        self.loaded_packs.keys().copied().collect()
    }
}

impl Default for I18nManager {
    fn default() -> Self {
        Self::new(&std::path::PathBuf::from("./browser_data"))
    }
}
