// CSS Parser - Placeholder for future implementation
// Phase 2: Will implement full CSS parsing, selector matching, and style computation

pub mod tokenizer;
pub mod parser;
pub mod selector;
pub mod properties;

/// Represents a parsed CSS stylesheet
pub struct StyleSheet {
    pub rules: Vec<StyleRule>,
}

/// A single CSS rule
pub struct StyleRule {
    pub selector: Selector,
    pub declarations: Vec<Declaration>,
}

/// CSS Selector (simplified)
pub enum Selector {
    Type(String),           // e.g., "div"
    Class(String),          // e.g., ".my-class"
    Id(String),             // e.g., "#my-id"
    Universal,              // e.g., "*"
    Descendant(Box<Selector>, Box<Selector>),  // e.g., "div p"
    Child(Box<Selector>, Box<Selector>),       // e.g., "div > p"
    Group(Vec<Selector>),   // e.g., "h1, h2, h3"
}

/// A CSS declaration
pub struct Declaration {
    pub property: String,
    pub value: String,
}

/// Computed style for a DOM element
pub struct ComputedStyle {
    pub color: Option<String>,
    pub background_color: Option<String>,
    pub font_size: Option<String>,
    pub font_family: Option<String>,
    pub display: Option<String>,
    pub width: Option<String>,
    pub height: Option<String>,
    pub margin: Option<String>,
    pub padding: Option<String>,
    pub border: Option<String>,
}

impl ComputedStyle {
    pub fn default_style() -> Self {
        ComputedStyle {
            color: Some("black".to_string()),
            background_color: Some("transparent".to_string()),
            font_size: Some("16px".to_string()),
            font_family: Some("sans-serif".to_string()),
            display: Some("inline".to_string()),
            width: None,
            height: None,
            margin: None,
            padding: None,
            border: None,
        }
    }
}
