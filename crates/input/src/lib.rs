// ============================================================
// Input System - IME, Form Controls, Text Editing, Encoding
//
// IME: Windows TSF/IMM32, macOS InputMethodKit, Linux IBus/Fcitx
// Form Controls: <input>, <textarea>, <select>, <button>
// Text Editing: contenteditable, spell check, composition events
// Character Encoding: UTF-8, GBK, GB2312, Shift-JIS, EUC-KR
// ============================================================

pub mod ime;
pub mod forms;
pub mod encoding;
pub mod spellcheck;
pub mod composition;

use std::collections::HashMap;

/// IME composition state
#[derive(Debug, Clone)]
pub struct CompositionState {
    /// Current composing text (pre-confirmation)
    pub composing_text: String,
    /// Cursor position within composing text
    pub cursor_pos: usize,
    /// Selection range within composing text
    pub selection_start: usize,
    pub selection_end: usize,
    /// Whether IME composition is active
    pub is_composing: bool,
}

impl Default for CompositionState {
    fn default() -> Self {
        CompositionState {
            composing_text: String::new(),
            cursor_pos: 0,
            selection_start: 0,
            selection_end: 0,
            is_composing: false,
        }
    }
}

/// Input event types
#[derive(Debug, Clone)]
pub enum InputEvent {
    /// Character input
    KeyPress { key: String, code: String, modifiers: u32 },
    /// IME composition start
    CompositionStart,
    /// IME composition update
    CompositionUpdate { text: String, cursor: usize },
    /// IME composition end (text confirmed)
    CompositionEnd { text: String },
    /// Paste from clipboard
    Paste { text: String, html: Option<String> },
    /// Cut to clipboard
    Cut,
    /// Copy to clipboard
    Copy,
}

/// Form control types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormControlType {
    TextInput,
    PasswordInput,
    EmailInput,
    NumberInput,
    SearchInput,
    UrlInput,
    TelInput,
    DateInput,
    TextArea,
    Select,
    Checkbox,
    Radio,
    Button,
    SubmitButton,
    ResetButton,
    FileInput,
    ColorInput,
    RangeInput,
}

/// HTML form control element
#[derive(Debug, Clone)]
pub struct FormControl {
    pub control_type: FormControlType,
    pub name: String,
    pub value: String,
    pub placeholder: String,
    pub disabled: bool,
    pub read_only: bool,
    pub required: bool,
    pub max_length: Option<usize>,
    pub min_length: Option<usize>,
    /// For number inputs
    pub min_value: Option<f64>,
    pub max_value: Option<f64>,
    pub step: Option<f64>,
    /// For select
    pub options: Vec<String>,
    pub selected_index: i32,
    pub multiple: bool,
    /// For checkbox/radio
    pub checked: bool,
    /// Visual state
    pub focused: bool,
    pub validation_message: Option<String>,
}

impl FormControl {
    pub fn new(control_type: FormControlType) -> Self {
        FormControl {
            control_type,
            name: String::new(),
            value: String::new(),
            placeholder: String::new(),
            disabled: false,
            read_only: false,
            required: false,
            max_length: None,
            min_length: None,
            min_value: None,
            max_value: None,
            step: None,
            options: Vec::new(),
            selected_index: -1,
            multiple: false,
            checked: false,
            focused: false,
            validation_message: None,
        }
    }

    /// Validate the control's value
    pub fn validate(&mut self) -> bool {
        self.validation_message = None;

        // Required check
        if self.required && self.value.is_empty() {
            self.validation_message = Some("This field is required".to_string());
            return false;
        }

        // Length check
        if let Some(max) = self.max_length {
            if self.value.len() > max {
                self.validation_message = Some(format!("Maximum length is {}", max));
                return false;
            }
        }

        // Type-specific validation
        match self.control_type {
            FormControlType::EmailInput => {
                if !self.value.is_empty() && !self.value.contains('@') {
                    self.validation_message = Some("Please enter a valid email address".to_string());
                    return false;
                }
            }
            FormControlType::NumberInput => {
                if !self.value.is_empty() {
                    if let Ok(n) = self.value.parse::<f64>() {
                        if let Some(min) = self.min_value {
                            if n < min {
                                self.validation_message = Some(format!("Value must be >= {}", min));
                                return false;
                            }
                        }
                        if let Some(max) = self.max_value {
                            if n > max {
                                self.validation_message = Some(format!("Value must be <= {}", max));
                                return false;
                            }
                        }
                    } else {
                        self.validation_message = Some("Please enter a valid number".to_string());
                        return false;
                    }
                }
            }
            _ => {}
        }

        true
    }
}
