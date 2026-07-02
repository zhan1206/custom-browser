// CSS Parser - Real implementation for core CSS features
//
// Currently supports:
//   - Tokenization of type/class/id/universal selectors
//   - Descendant combinator matching
//   - Color, font-size, display, margin, padding, width, height properties
//   - Default computed style for all elements

pub mod tokenizer;
pub mod parser;
pub mod selector;
pub mod properties;

use std::collections::HashMap;

/// A parsed CSS stylesheet
#[derive(Debug, Clone)]
pub struct StyleSheet {
    pub rules: Vec<StyleRule>,
}

/// A single CSS rule (selector + declarations)
#[derive(Debug, Clone)]
pub struct StyleRule {
    pub selector: Selector,
    pub declarations: Vec<Declaration>,
}

/// CSS Selector (supports type, class, id, descendant combinators)
#[derive(Debug, Clone, PartialEq)]
pub enum Selector {
    Type(String),
    Class(String),
    Id(String),
    Universal,
    Descendant(Box<Selector>, Box<Selector>),
    Child(Box<Selector>, Box<Selector>),
    Group(Vec<Selector>),
}

/// A CSS declaration (property: value)
#[derive(Debug, Clone, PartialEq)]
pub struct Declaration {
    pub property: String,
    pub value: String,
}

/// Computed style for a DOM element (resolved values)
#[derive(Debug, Clone)]
pub struct ComputedStyle {
    pub display: String,
    pub color: String,
    pub background_color: String,
    pub font_size: String,
    pub font_weight: String,
    pub width: String,
    pub height: String,
    pub margin_top: f32,
    pub margin_right: f32,
    pub margin_bottom: f32,
    pub margin_left: f32,
    pub padding_top: f32,
    pub padding_right: f32,
    pub padding_bottom: f32,
    pub padding_left: f32,
}

impl ComputedStyle {
    /// Default browser style (similar to user-agent stylesheet)
    pub fn default_for_tag(tag: &str) -> Self {
        let mut style = ComputedStyle {
            display: "inline".into(), color: "#000000".into(),
            background_color: "transparent".into(), font_size: "16px".into(),
            font_weight: "normal".into(), width: "auto".into(), height: "auto".into(),
            margin_top: 0.0, margin_right: 0.0, margin_bottom: 0.0, margin_left: 0.0,
            padding_top: 0.0, padding_right: 0.0, padding_bottom: 0.0, padding_left: 0.0,
        };
        // Block-level elements
        match tag {
            "div" | "p" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6"
            | "section" | "article" | "header" | "footer" | "nav" | "main"
            | "ul" | "ol" | "li" | "form" | "table" | "blockquote" | "pre" => {
                style.display = "block".into();
            }
            "h1" => { style.font_size = "32px".into(); style.font_weight = "bold".into();
                style.margin_top = 21.0; style.margin_bottom = 21.0; }
            "h2" => { style.font_size = "24px".into(); style.font_weight = "bold".into();
                style.margin_top = 20.0; style.margin_bottom = 20.0; }
            "h3" => { style.font_size = "19px".into(); style.font_weight = "bold".into();
                style.margin_top = 19.0; style.margin_bottom = 19.0; }
            "p" => { style.margin_top = 16.0; style.margin_bottom = 16.0; }
            "ul" | "ol" => { style.padding_left = 40.0; style.margin_top = 16.0; style.margin_bottom = 16.0; }
            "body" => { style.display = "block".into(); style.margin_top = 8.0;
                style.margin_right = 8.0; style.margin_bottom = 8.0; style.margin_left = 8.0; }
            "a" => { style.color = "#0000EE".into(); }
            "strong" | "b" => { style.font_weight = "bold".into(); }
            "em" | "i" => { style.font_weight = "italic".into(); }
            _ => {}
        }
        style
    }

    /// Apply a CSS declaration to this style
    pub fn apply_declaration(&mut self, prop: &str, value: &str) {
        match prop {
            "color" => self.color = value.to_string(),
            "background-color" | "background" => self.background_color = value.to_string(),
            "font-size" => self.font_size = value.to_string(),
            "font-weight" => self.font_weight = value.to_string(),
            "display" => self.display = value.to_string(),
            "width" => self.width = value.to_string(),
            "height" => self.height = value.to_string(),
            "margin" => {
                if let Ok(v) = parse_px(value) {
                    self.margin_top = v; self.margin_right = v;
                    self.margin_bottom = v; self.margin_left = v;
                }
            }
            "margin-top" => { if let Ok(v) = parse_px(value) { self.margin_top = v; } }
            "margin-bottom" => { if let Ok(v) = parse_px(value) { self.margin_bottom = v; } }
            "margin-left" => { if let Ok(v) = parse_px(value) { self.margin_left = v; } }
            "margin-right" => { if let Ok(v) = parse_px(value) { self.margin_right = v; } }
            "padding" => {
                if let Ok(v) = parse_px(value) {
                    self.padding_top = v; self.padding_right = v;
                    self.padding_bottom = v; self.padding_left = v;
                }
            }
            "padding-top" => { if let Ok(v) = parse_px(value) { self.padding_top = v; } }
            "padding-bottom" => { if let Ok(v) = parse_px(value) { self.padding_bottom = v; } }
            "padding-left" => { if let Ok(v) = parse_px(value) { self.padding_left = v; } }
            "padding-right" => { if let Ok(v) = parse_px(value) { self.padding_right = v; } }
            _ => {} // Unknown properties ignored
        }
    }
}

/// Parse a CSS pixel value like "16px" or "1.5em"
fn parse_px(value: &str) -> Result<f32, ()> {
    let v = value.trim().trim_end_matches("px").trim();
    v.parse::<f32>().map_err(|_| ())
}

/// Parse a CSS stylesheet string into a StyleSheet
pub fn parse_stylesheet(css: &str) -> StyleSheet {
    let mut rules = Vec::new();

    // Split by closing braces to find rule blocks
    let mut remaining = css;
    while let Some(block_start) = remaining.find('{') {
        let selector_str = remaining[..block_start].trim();
        if let Some(block_end) = remaining[block_start..].find('}') {
            let decl_block = &remaining[block_start + 1..block_start + block_end].trim();

            // Parse selector
            if let Some(selector) = parse_selector(selector_str) {
                // Parse declarations
                let declarations = parse_declarations(decl_block);
                rules.push(StyleRule { selector, declarations });
            }

            remaining = &remaining[block_start + block_end + 1..];
        } else {
            break;
        }
    }

    StyleSheet { rules }
}

/// Parse a CSS selector string
fn parse_selector(s: &str) -> Option<Selector> {
    let s = s.trim();
    if s.is_empty() || s == "*" { return Some(Selector::Universal); }

    // Handle descendant combinator (e.g., "div p")
    if let Some(pos) = s.find(' ') {
        let ancestor = parse_simple_selector(&s[..pos])?;
        let descendant = parse_selector(&s[pos + 1..])?;
        return Some(Selector::Descendant(Box::new(ancestor), Box::new(descendant)));
    }

    // Handle child combinator (e.g., "div > p")
    if let Some(pos) = s.find(" > ") {
        let parent = parse_simple_selector(&s[..pos])?;
        let child = parse_selector(&s[pos + 3..])?;
        return Some(Selector::Child(Box::new(parent), Box::new(child)));
    }

    // Handle comma-separated groups
    if s.contains(',') {
        let parts: Vec<Selector> = s.split(',').filter_map(|p| parse_selector(p.trim())).collect();
        if !parts.is_empty() { return Some(Selector::Group(parts)); }
    }

    parse_simple_selector(s)
}

/// Parse a simple selector (type, class, or id)
fn parse_simple_selector(s: &str) -> Option<Selector> {
    let s = s.trim();
    if s.is_empty() { return None; }
    if s.starts_with('.') { return Some(Selector::Class(s[1..].to_string())); }
    if s.starts_with('#') { return Some(Selector::Id(s[1..].to_string())); }
    Some(Selector::Type(s.to_lowercase()))
}

/// Parse CSS declarations from a block
fn parse_declarations(block: &str) -> Vec<Declaration> {
    block.split(';')
        .filter_map(|decl| {
            let decl = decl.trim();
            if decl.is_empty() { return None; }
            let mut parts = decl.splitn(2, ':');
            let prop = parts.next()?.trim().to_lowercase();
            let value = parts.next()?.trim().to_string();
            if prop.is_empty() || value.is_empty() { return None; }
            Some(Declaration { property: prop, value })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_type_selector() {
        let sheet = parse_stylesheet("div { color: red; }");
        assert_eq!(sheet.rules.len(), 1);
        assert_eq!(sheet.rules[0].selector, Selector::Type("div".into()));
        assert_eq!(sheet.rules[0].declarations[0].property, "color");
    }

    #[test]
    fn test_parse_class_selector() {
        let sheet = parse_stylesheet(".highlight { background-color: yellow; }");
        assert_eq!(sheet.rules[0].selector, Selector::Class("highlight".into()));
    }

    #[test]
    fn test_parse_multiple_rules() {
        let css = "p { margin: 10px; } h1 { font-size: 24px; color: #333; }";
        let sheet = parse_stylesheet(css);
        assert_eq!(sheet.rules.len(), 2);
    }

    #[test]
    fn test_default_styles() {
        let h1_style = ComputedStyle::default_for_tag("h1");
        assert_eq!(h1_style.display, "block");
        assert_eq!(h1_style.font_weight, "bold");

        let div_style = ComputedStyle::default_for_tag("div");
        assert_eq!(div_style.display, "block");

        let span_style = ComputedStyle::default_for_tag("span");
        assert_eq!(span_style.display, "inline");
    }

    #[test]
    fn test_apply_declaration() {
        let mut style = ComputedStyle::default_for_tag("p");
        style.apply_declaration("color", "blue");
        style.apply_declaration("margin-top", "20px");
        assert_eq!(style.color, "blue");
        assert_eq!(style.margin_top, 20.0);
    }
}
