// ============================================================
// Accessibility (a11y) - AX Tree + ARIA + Screen Reader Integration
//
// Maps the render tree to a semantic accessibility tree.
// Platform integration:
//   Windows: UI Automation (UIA)
//   macOS:   AX API (VoiceOver)
//   Linux:   AT-SPI (Orca)
// ============================================================

use serde::{Serialize, Deserialize};
use std::collections::HashMap;

/// Accessibility role (WAI-ARIA 1.2 compatible)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AXRole {
    // Document structure
    Document, Article, Section, Navigation, Banner, ContentInfo,
    Complementary, Region, Main, Aside, Footer, Header,
    // Interactive
    Button, Link, Checkbox, Radio, Switch, TextBox, SearchBox,
    Slider, SpinButton, ComboBox, ListBox, Option, Tab, TabPanel,
    Menu, MenuItem, MenuBar, Toolbar,
    // Content
    Heading, Paragraph, Image, Figure, Table, Row, Cell, ColumnHeader,
    RowGroup, List, ListItem, Separator,
    // Live regions
    Alert, AlertDialog, Dialog, Status, Timer, Log, Marquee,
    // Misc
    Application, Group, Presentation, None,
    Generic,
}

/// ARIA property states
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum AXProperty {
    // Name/Description
    Name(String),
    Description(String),
    // States
    Checked(bool),
    Disabled(bool),
    Expanded(bool),
    Selected(bool),
    Pressed(bool),
    ReadOnly(bool),
    Required(bool),
    Hidden(bool),
    Invalid(bool),
    Multiline(bool),
    Multiselectable(bool),
    Modal(bool),
    // Values
    ValueMin(f64),
    ValueMax(f64),
    ValueNow(f64),
    ValueText(String),
    // Levels
    Level(u32),
    PosInSet(u32),
    SetSize(u32),
    // Relations
    ActiveDescendant(String),
    Controls(Vec<String>),
    DescribedBy(Vec<String>),
    FlowTo(Vec<String>),
    LabelledBy(Vec<String>),
    Owns(Vec<String>),
    // Live regions
    Live(LiveRegion),
    Atomic(bool),
    Relevant(String),
}

/// Live region politeness
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LiveRegion {
    Off,
    Polite,
    Assertive,
}

/// A node in the accessibility tree
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AXNode {
    pub id: u64,
    pub role: AXRole,
    pub properties: Vec<AXProperty>,
    pub children: Vec<AXNode>,
    /// Bounding rectangle in screen coordinates
    pub bounds: (f64, f64, f64, f64), // x, y, width, height
    /// Whether this node is focused
    pub focused: bool,
    /// DOM node ID this AX node maps to
    pub dom_node_id: Option<u64>,
}

/// The full accessibility tree
#[derive(Debug, Clone)]
pub struct AXTree {
    pub root: AXNode,
    /// Platform-specific accessibility bridge
    bridge: AXBridge,
    /// Whether accessibility is enabled
    enabled: bool,
    /// High contrast mode
    high_contrast: bool,
    /// Reduced motion preference
    reduced_motion: bool,
    /// Current zoom level
    zoom_level: f64,
}

/// Platform-specific accessibility bridge
#[derive(Debug, Clone)]
enum AXBridge {
    /// Windows: UI Automation
    #[cfg(target_os = "windows")]
    UIA,
    /// macOS: Accessibility API (VoiceOver)
    #[cfg(target_os = "macos")]
    AX,
    /// Linux: AT-SPI (Orca)
    #[cfg(target_os = "linux")]
    AtSpi,
    /// Unknown/headless
    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    None,
}

impl AXTree {
    pub fn new() -> Self {
        AXTree {
            root: AXNode {
                id: 0,
                role: AXRole::Document,
                properties: Vec::new(),
                children: Vec::new(),
                bounds: (0.0, 0.0, 1920.0, 1080.0),
                focused: false,
                dom_node_id: None,
            },
            bridge: AXBridge::detect(),
            enabled: false,
            high_contrast: false,
            reduced_motion: false,
            zoom_level: 1.0,
        }
    }

    /// Enable accessibility and connect to platform screen reader
    pub fn enable(&mut self) {
        self.enabled = true;
        self.bridge.connect();
    }

    /// Build the AX tree from the DOM/render tree
    pub fn build_from_dom(&mut self, _dom_root: &html_parser::Node) {
        // Walk the DOM tree and create corresponding AX nodes
        // based on element semantics and ARIA attributes
        // e.g., <button> → AXRole::Button
        //        <a href="..."> → AXRole::Link
        //        <h1> → AXRole::Heading + Level(1)
        //        role="navigation" → AXRole::Navigation
    }

    /// Notify screen reader of a change
    pub fn notify(&self, notification: AXNotification) {
        if !self.enabled { return; }
        self.bridge.send_notification(notification);
    }

    /// Check if high contrast mode is active
    pub fn is_high_contrast(&self) -> bool {
        self.high_contrast
    }

    /// Enable high contrast mode
    pub fn enable_high_contrast(&mut self) {
        self.high_contrast = true;
    }

    /// Check reduced motion preference
    pub fn prefers_reduced_motion(&self) -> bool {
        self.reduced_motion
    }

    /// Set reduced motion preference
    pub fn set_reduced_motion(&mut self, reduced: bool) {
        self.reduced_motion = reduced;
    }

    /// Get current zoom level
    pub fn zoom_level(&self) -> f64 {
        self.zoom_level
    }

    /// Set zoom level (for text-only zoom)
    pub fn set_zoom(&mut self, level: f64) {
        self.zoom_level = level.clamp(0.25, 5.0);
    }
}

/// Accessibility notification types
#[derive(Debug, Clone)]
pub enum AXNotification {
    /// Focus moved to a new element
    FocusChanged { node_id: u64 },
    /// Element state changed
    StateChanged { node_id: u64, property: String, value: String },
    /// Live region updated
    LiveRegionChanged { node_id: u64, text: String },
    /// Value changed (e.g., slider, progress)
    ValueChanged { node_id: u64, value: String },
    /// New content added
    ContentInserted { parent_id: u64, child_id: u64 },
    /// Content removed
    ContentRemoved { parent_id: u64, child_id: u64 },
    /// Page loaded
    PageLoaded,
}

impl AXBridge {
    fn detect() -> Self {
        #[cfg(target_os = "windows")] { AXBridge::UIA }
        #[cfg(target_os = "macos")] { AXBridge::AX }
        #[cfg(target_os = "linux")] { AXBridge::AtSpi }
        #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
        { AXBridge::None }
    }

    /// Connect to the platform accessibility API
    fn connect(&self) {
        match self {
            #[cfg(target_os = "windows")]
            AXBridge::UIA => {
                // Initialize UI Automation provider
                // Register as a UIA provider window
                // Expose IRawElementProviderSimple interface
            }
            #[cfg(target_os = "macos")]
            AXBridge::AX => {
                // Register with NSAccessibility
                // Set accessibility attributes on the window
            }
            #[cfg(target_os = "linux")]
            AXBridge::AtSpi => {
                // Register with AT-SPI bus
                // Export accessible objects via D-Bus
            }
            AXBridge::None => {}
        }
    }

    fn send_notification(&self, notification: AXNotification) {
        match self {
            #[cfg(target_os = "windows")]
            AXBridge::UIA => {
                // Use UiaRaiseAutomationEvent or UiaRaiseNotificationEvent
                match notification {
                    AXNotification::FocusChanged { node_id } => {
                        // UiaRaiseAutomationEvent for UIA_AutomationFocusChangedEventId
                    }
                    AXNotification::LiveRegionChanged { text, .. } => {
                        // UiaRaiseNotificationEvent for live region announcements
                    }
                    _ => {}
                }
            }
            #[cfg(target_os = "macos")]
            AXBridge::AX => {
                // Use NSAccessibilityPostNotification
            }
            #[cfg(target_os = "linux")]
            AXBridge::AtSpi => {
                // Emit D-Bus signals on AT-SPI bus
            }
            AXBridge::None => {}
        }
    }
}

/// ARIA attribute parser
pub struct ARIAParser;

impl ARIAParser {
    /// Parse ARIA attributes from HTML element attributes
    pub fn parse_attributes(attrs: &HashMap<String, String>) -> Vec<AXProperty> {
        let mut props = Vec::new();

        for (name, value) in attrs {
            match name.as_str() {
                "aria-label" => props.push(AXProperty::Name(value.clone())),
                "aria-description" => props.push(AXProperty::Description(value.clone())),
                "aria-checked" => {
                    props.push(AXProperty::Checked(value == "true"));
                }
                "aria-disabled" => {
                    props.push(AXProperty::Disabled(value == "true"));
                }
                "aria-expanded" => {
                    props.push(AXProperty::Expanded(value == "true"));
                }
                "aria-selected" => {
                    props.push(AXProperty::Selected(value == "true"));
                }
                "aria-hidden" => {
                    props.push(AXProperty::Hidden(value == "true"));
                }
                "aria-required" => {
                    props.push(AXProperty::Required(value == "true"));
                }
                "aria-readonly" => {
                    props.push(AXProperty::ReadOnly(value == "true"));
                }
                "aria-level" => {
                    if let Ok(level) = value.parse() {
                        props.push(AXProperty::Level(level));
                    }
                }
                "aria-valuemin" => {
                    if let Ok(v) = value.parse() {
                        props.push(AXProperty::ValueMin(v));
                    }
                }
                "aria-valuemax" => {
                    if let Ok(v) = value.parse() {
                        props.push(AXProperty::ValueMax(v));
                    }
                }
                "aria-valuenow" => {
                    if let Ok(v) = value.parse() {
                        props.push(AXProperty::ValueNow(v));
                    }
                }
                "aria-live" => {
                    let live = match value.as_str() {
                        "polite" => LiveRegion::Polite,
                        "assertive" => LiveRegion::Assertive,
                        _ => LiveRegion::Off,
                    };
                    props.push(AXProperty::Live(live));
                }
                "aria-atomic" => {
                    props.push(AXProperty::Atomic(value == "true"));
                }
                _ => {}
            }
        }

        props
    }

    /// Map HTML tag name to AXRole
    pub fn tag_to_role(tag: &str) -> AXRole {
        match tag.to_lowercase().as_str() {
            "a" => AXRole::Link,
            "button" => AXRole::Button,
            "input" => AXRole::TextBox,
            "textarea" => AXRole::TextBox,
            "select" => AXRole::ComboBox,
            "img" => AXRole::Image,
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => AXRole::Heading,
            "p" => AXRole::Paragraph,
            "nav" => AXRole::Navigation,
            "main" => AXRole::Main,
            "header" => AXRole::Banner,
            "footer" => AXRole::ContentInfo,
            "aside" => AXRole::Complementary,
            "section" => AXRole::Region,
            "article" => AXRole::Article,
            "table" => AXRole::Table,
            "tr" => AXRole::Row,
            "td" | "th" => AXRole::Cell,
            "ul" | "ol" => AXRole::List,
            "li" => AXRole::ListItem,
            "form" => AXRole::Region,
            "label" => AXRole::Generic,
            "dialog" => AXRole::Dialog,
            _ => AXRole::Generic,
        }
    }
}

/// Keyboard navigation manager
pub struct KeyboardNavigation {
    /// Current focused element ID
    focused_id: Option<u64>,
    /// Tab order (focusable elements in DOM order)
    tab_order: Vec<u64>,
    /// Whether focus indicator is visible
    focus_visible: bool,
}

impl KeyboardNavigation {
    pub fn new() -> Self {
        KeyboardNavigation {
            focused_id: None,
            tab_order: Vec::new(),
            focus_visible: false,
        }
    }

    /// Handle Tab key (forward navigation)
    pub fn tab_forward(&mut self) -> Option<u64> {
        if self.tab_order.is_empty() { return None; }
        let current_idx = self.focused_id
            .and_then(|id| self.tab_order.iter().position(|x| *x == id))
            .unwrap_or(0);
        let next_idx = (current_idx + 1) % self.tab_order.len();
        self.focused_id = Some(self.tab_order[next_idx]);
        self.focus_visible = true;
        self.focused_id
    }

    /// Handle Shift+Tab (backward navigation)
    pub fn tab_backward(&mut self) -> Option<u64> {
        if self.tab_order.is_empty() { return None; }
        let current_idx = self.focused_id
            .and_then(|id| self.tab_order.iter().position(|x| *x == id))
            .unwrap_or(0);
        let prev_idx = if current_idx == 0 { self.tab_order.len() - 1 } else { current_idx - 1 };
        self.focused_id = Some(self.tab_order[prev_idx]);
        self.focus_visible = true;
        self.focused_id
    }

    /// Focus a specific element
    pub fn focus(&mut self, element_id: u64) {
        self.focused_id = Some(element_id);
        self.focus_visible = true;
    }

    /// Clear focus
    pub fn blur(&mut self) {
        self.focused_id = None;
        self.focus_visible = false;
    }
}

impl Default for KeyboardNavigation {
    fn default() -> Self { Self::new() }
}

impl Default for AXTree {
    fn default() -> Self { Self::new() }
}
