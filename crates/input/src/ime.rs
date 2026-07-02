// ============================================================
// IME (Input Method Editor) Support
//
// Windows: TSF (Text Services Framework) + IMM32 fallback
// macOS: InputMethodKit
// Linux: IBus / Fcitx via DBus or XIM
//
// Handles:
// - Composition string display (underlined text)
// - Candidate window positioning
// - Cursor following during composition
// - Composition events (compositionstart/update/end)
// ============================================================

/// IME backend type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IMEBackend {
    /// Windows Text Services Framework
    TSF,
    /// Windows IMM32 (legacy)
    IMM32,
    /// macOS InputMethodKit
    InputMethodKit,
    /// Linux IBus
    IBus,
    /// Linux Fcitx
    Fcitx,
    /// No IME support
    None,
}

/// Detect the appropriate IME backend for the current platform
pub fn detect_ime_backend() -> IMEBackend {
    #[cfg(target_os = "windows")]
    { IMEBackend::TSF }

    #[cfg(target_os = "macos")]
    { IMEBackend::InputMethodKit }

    #[cfg(target_os = "linux")]
    { IMEBackend::IBus }

    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    { IMEBackend::None }
}

/// IME manager - platform-specific IME handling
pub struct IMEManager {
    backend: IMEBackend,
    /// Currently active composition
    composition_active: bool,
    /// Current composing text (before confirmation)
    composing_text: String,
    /// Cursor position in the composing text
    composition_cursor: usize,
    /// Whether to show candidate window
    show_candidate_window: bool,
    /// Candidate window position (screen coordinates)
    candidate_x: i32,
    candidate_y: i32,
}

impl IMEManager {
    pub fn new() -> Self {
        IMEManager {
            backend: detect_ime_backend(),
            composition_active: false,
            composing_text: String::new(),
            composition_cursor: 0,
            show_candidate_window: false,
            candidate_x: 0,
            candidate_y: 0,
        }
    }

    /// Start IME composition at the current cursor position
    pub fn start_composition(&mut self, cursor_x: i32, cursor_y: i32) {
        self.composition_active = true;
        self.composing_text.clear();
        self.composition_cursor = 0;
        self.show_candidate_window = true;
        self.candidate_x = cursor_x;
        self.candidate_y = cursor_y + 20; // Below cursor
    }

    /// Handle IME composition update
    pub fn update_composition(&mut self, text: &str, cursor_pos: usize) {
        self.composing_text = text.to_string();
        self.composition_cursor = cursor_pos;
    }

    /// Confirm the current composition (finalize text)
    pub fn confirm_composition(&mut self) -> String {
        let text = std::mem::take(&mut self.composing_text);
        self.composition_active = false;
        self.show_candidate_window = false;
        text
    }

    /// Cancel composition without confirming
    pub fn cancel_composition(&mut self) {
        self.composing_text.clear();
        self.composition_active = false;
        self.show_candidate_window = false;
    }

    /// Check if composition is active
    pub fn is_composing(&self) -> bool {
        self.composition_active
    }

    /// Get the current composing text (underlined preview)
    pub fn composing_text(&self) -> &str {
        &self.composing_text
    }

    /// Get IME backend name
    pub fn backend_name(&self) -> &str {
        match self.backend {
            IMEBackend::TSF => "TSF",
            IMEBackend::IMM32 => "IMM32",
            IMEBackend::InputMethodKit => "InputMethodKit",
            IMEBackend::IBus => "IBus",
            IMEBackend::Fcitx => "Fcitx",
            IMEBackend::None => "None",
        }
    }
}

impl Default for IMEManager {
    fn default() -> Self {
        Self::new()
    }
}
