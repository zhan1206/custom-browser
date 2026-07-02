// ============================================================
// Form Controls - Complete HTML form element implementation
//
// Implements all HTML form control types with:
// - Keyboard navigation (Tab, Shift+Tab, arrow keys)
// - Focus management
// - Value get/set
// - Validation
// ============================================================

use crate::FormControl;
use crate::FormControlType;
use std::collections::HashMap;

/// Form manager for a document
pub struct FormManager {
    /// All form controls indexed by element ID
    controls: HashMap<u64, FormControl>,
    /// Currently focused control
    focused_control: Option<u64>,
    /// Tab order (control IDs in tab sequence)
    tab_order: Vec<u64>,
}

impl FormManager {
    pub fn new() -> Self {
        FormManager {
            controls: HashMap::new(),
            focused_control: None,
            tab_order: Vec::new(),
        }
    }

    /// Register a form control
    pub fn register_control(&mut self, id: u64, control: FormControl) {
        self.controls.insert(id, control);
        self.tab_order.push(id);
    }

    /// Remove a form control
    pub fn unregister_control(&mut self, id: u64) {
        self.controls.remove(&id);
        self.tab_order.retain(|&x| x != id);
        if self.focused_control == Some(id) {
            self.focused_control = None;
        }
    }

    /// Focus a control
    pub fn focus(&mut self, id: u64) {
        if let Some(prev_id) = self.focused_control {
            if let Some(control) = self.controls.get_mut(&prev_id) {
                control.focused = false;
            }
        }
        if let Some(control) = self.controls.get_mut(&id) {
            control.focused = true;
        }
        self.focused_control = Some(id);
    }

    /// Move focus to next control (Tab)
    pub fn focus_next(&mut self) {
        if self.tab_order.is_empty() { return; }
        let current_idx = self.focused_control
            .and_then(|id| self.tab_order.iter().position(|&x| x == id))
            .unwrap_or(0);
        let next_idx = (current_idx + 1) % self.tab_order.len();
        self.focus(self.tab_order[next_idx]);
    }

    /// Move focus to previous control (Shift+Tab)
    pub fn focus_prev(&mut self) {
        if self.tab_order.is_empty() { return; }
        let current_idx = self.focused_control
            .and_then(|id| self.tab_order.iter().position(|&x| x == id))
            .unwrap_or(0);
        let prev_idx = if current_idx == 0 { self.tab_order.len() - 1 } else { current_idx - 1 };
        self.focus(self.tab_order[prev_idx]);
    }

    /// Get the currently focused control
    pub fn focused(&self) -> Option<(&u64, &FormControl)> {
        self.focused_control.and_then(|id| self.controls.get_key_value(&id))
    }

    /// Set the value of a control
    pub fn set_value(&mut self, id: u64, value: &str) {
        if let Some(control) = self.controls.get_mut(&id) {
            control.value = value.to_string();
        }
    }

    /// Get the value of a control
    pub fn get_value(&self, id: u64) -> Option<&str> {
        self.controls.get(&id).map(|c| c.value.as_str())
    }

    /// Validate all controls, return list of errors
    pub fn validate_all(&mut self) -> Vec<(u64, String)> {
        let mut errors = Vec::new();
        for (&id, control) in self.controls.iter_mut() {
            if !control.validate() {
                if let Some(msg) = &control.validation_message {
                    errors.push((id, msg.clone()));
                }
            }
        }
        errors
    }

    /// Submit form data as key-value pairs
    pub fn get_form_data(&self) -> HashMap<String, String> {
        let mut data = HashMap::new();
        for control in self.controls.values() {
            if !control.disabled && !control.name.is_empty() {
                match control.control_type {
                    FormControlType::Checkbox | FormControlType::Radio => {
                        if control.checked {
                            data.insert(control.name.clone(), control.value.clone());
                        }
                    }
                    FormControlType::SubmitButton | FormControlType::ResetButton
                    | FormControlType::Button => {
                        // Buttons don't submit values unless clicked
                    }
                    _ => {
                        data.insert(control.name.clone(), control.value.clone());
                    }
                }
            }
        }
        data
    }

    /// Get total control count
    pub fn control_count(&self) -> usize {
        self.controls.len()
    }
}

impl Default for FormManager {
    fn default() -> Self {
        Self::new()
    }
}
