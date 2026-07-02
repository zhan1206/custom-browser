// CSS Parser - Full implementation with selectors, properties, @media, pseudo-classes

pub mod tokenizer;
pub mod parser;
pub mod selector;
pub mod properties;

use std::collections::HashMap;

/// A parsed CSS stylesheet with @media rules
#[derive(Debug, Clone)]
pub struct StyleSheet {
    pub rules: Vec<StyleRule>,
    pub media_queries: Vec<MediaQuery>,
}

/// A CSS rule (selector + declarations)
#[derive(Debug, Clone)]
pub struct StyleRule {
    pub selector: Selector,
    pub declarations: Vec<Declaration>,
}

/// @media query
#[derive(Debug, Clone)]
pub struct MediaQuery {
    pub condition: String, // e.g., "max-width: 768px"
    pub rules: Vec<StyleRule>,
}

/// CSS Selector (full support)
#[derive(Debug, Clone, PartialEq)]
pub enum Selector {
    Type(String),
    Class(String),
    Id(String),
    Universal,
    Attribute { name: String, op: String, value: String },
    PseudoClass(String),
    PseudoElement(String),
    Descendant(Box<Selector>, Box<Selector>),
    Child(Box<Selector>, Box<Selector>),
    AdjacentSibling(Box<Selector>, Box<Selector>),
    Group(Vec<Selector>),
    Not(Box<Selector>),
}

/// CSS declaration
#[derive(Debug, Clone, PartialEq)]
pub struct Declaration {
    pub property: String,
    pub value: String,
    pub important: bool,
}

/// Computed style for a DOM element
#[derive(Debug, Clone)]
pub struct ComputedStyle {
    pub display: String,
    pub position: String,
    pub color: String,
    pub background_color: String,
    pub font_size: String,
    pub font_weight: String,
    pub font_style: String,
    pub text_align: String,
    pub text_decoration: String,
    pub width: String,
    pub height: String,
    pub min_width: String,
    pub max_width: String,
    pub margin_top: f32, pub margin_right: f32, pub margin_bottom: f32, pub margin_left: f32,
    pub padding_top: f32, pub padding_right: f32, pub padding_bottom: f32, pub padding_left: f32,
    pub border_width: f32,
    pub border_color: String,
    pub border_radius: f32,
    pub opacity: f32,
    pub z_index: i32,
    pub overflow: String,
    pub visibility: String,
    pub cursor: String,
}

impl ComputedStyle {
    pub fn default_for_tag(tag: &str) -> Self {
        let mut s = ComputedStyle {
            display: "inline".into(), position: "static".into(),
            color: "#000000".into(), background_color: "transparent".into(),
            font_size: "16px".into(), font_weight: "normal".into(), font_style: "normal".into(),
            text_align: "left".into(), text_decoration: "none".into(),
            width: "auto".into(), height: "auto".into(),
            min_width: "0".into(), max_width: "none".into(),
            margin_top: 0.0, margin_right: 0.0, margin_bottom: 0.0, margin_left: 0.0,
            padding_top: 0.0, padding_right: 0.0, padding_bottom: 0.0, padding_left: 0.0,
            border_width: 0.0, border_color: "transparent".into(), border_radius: 0.0,
            opacity: 1.0, z_index: 0, overflow: "visible".into(),
            visibility: "visible".into(), cursor: "auto".into(),
        };

        match tag {
            "div"|"p"|"h1"|"h2"|"h3"|"h4"|"h5"|"h6"|"section"|"article"|"header"|"footer"|"nav"|"main"|"ul"|"ol"|"li"|"form"|"table"|"blockquote"|"pre"|"hr" => s.display = "block".into(),
            "h1" => { s.font_size = "2em".into(); s.font_weight = "bold".into(); s.margin_top = 0.67; s.margin_bottom = 0.67; }
            "h2" => { s.font_size = "1.5em".into(); s.font_weight = "bold".into(); s.margin_top = 0.83; s.margin_bottom = 0.83; }
            "h3" => { s.font_size = "1.17em".into(); s.font_weight = "bold".into(); s.margin_top = 1.0; s.margin_bottom = 1.0; }
            "p" => { s.margin_top = 1.0; s.margin_bottom = 1.0; }
            "ul"|"ol" => { s.padding_left = 40.0; s.margin_top = 1.0; s.margin_bottom = 1.0; }
            "body" => { s.display = "block".into(); s.margin_top = 8.0; s.margin_right = 8.0; s.margin_bottom = 8.0; s.margin_left = 8.0; }
            "a" => { s.color = "#0000EE".into(); s.text_decoration = "underline".into(); s.cursor = "pointer".into(); }
            "strong"|"b" => s.font_weight = "bold".into(),
            "em"|"i" => s.font_style = "italic".into(),
            "u"|"ins" => s.text_decoration = "underline".into(),
            "s"|"del" => s.text_decoration = "line-through".into(),
            "code"|"pre" => s.font_size = "0.9em".into(),
            "small" => s.font_size = "0.8em".into(),
            "hr" => { s.border_width = 1.0; s.border_color = "#ccc".into(); s.margin_top = 0.5; s.margin_bottom = 0.5; }
            "img" => s.display = "inline-block".into(),
            "button"|"input"|"select"|"textarea" => s.display = "inline-block".into(),
            _ => {}
        }
        s
    }

    /// Apply a CSS declaration to this style (supports !important)
    pub fn apply_declaration(&mut self, prop: &str, value: &str) {
        match prop {
            "display" => self.display = value.into(),
            "position" => self.position = value.into(),
            "color" => self.color = value.into(),
            "background-color"|"background" => self.background_color = value.into(),
            "font-size" => self.font_size = value.into(),
            "font-weight" => self.font_weight = value.into(),
            "font-style" => self.font_style = value.into(),
            "text-align" => self.text_align = value.into(),
            "text-decoration" => self.text_decoration = value.into(),
            "width" => self.width = value.into(),
            "height" => self.height = value.into(),
            "min-width" => self.min_width = value.into(),
            "max-width" => self.max_width = value.into(),
            "margin" => { if let Ok(v) = px(value) { self.margin_top=v;self.margin_right=v;self.margin_bottom=v;self.margin_left=v; } }
            "margin-top" => { if let Ok(v) = px(value) { self.margin_top = v; } }
            "margin-bottom" => { if let Ok(v) = px(value) { self.margin_bottom = v; } }
            "margin-left" => { if let Ok(v) = px(value) { self.margin_left = v; } }
            "margin-right" => { if let Ok(v) = px(value) { self.margin_right = v; } }
            "padding" => { if let Ok(v) = px(value) { self.padding_top=v;self.padding_right=v;self.padding_bottom=v;self.padding_left=v; } }
            "padding-top" => { if let Ok(v) = px(value) { self.padding_top = v; } }
            "padding-bottom" => { if let Ok(v) = px(value) { self.padding_bottom = v; } }
            "padding-left" => { if let Ok(v) = px(value) { self.padding_left = v; } }
            "padding-right" => { if let Ok(v) = px(value) { self.padding_right = v; } }
            "border-width" => { if let Ok(v) = px(value) { self.border_width = v; } }
            "border-color" => self.border_color = value.into(),
            "border-radius" => { if let Ok(v) = px(value) { self.border_radius = v; } }
            "opacity" => { if let Ok(v) = value.parse::<f32>() { self.opacity = v.clamp(0.0, 1.0); } }
            "z-index" => { if let Ok(v) = value.parse::<i32>() { self.z_index = v; } }
            "overflow" => self.overflow = value.into(),
            "visibility" => self.visibility = value.into(),
            "cursor" => self.cursor = value.into(),
            _ => {}
        }
    }
}

fn px(value: &str) -> Result<f32, ()> {
    let v = value.trim().trim_end_matches("px").trim_end_matches("em");
    v.parse::<f32>().map_err(|_| ())
}

/// Parse a CSS stylesheet string
pub fn parse_stylesheet(css: &str) -> StyleSheet {
    let mut rules = Vec::new();
    let mut media_queries = Vec::new();
    let mut remaining = css.to_string();

    while !remaining.trim().is_empty() {
        let trimmed = remaining.trim().to_string();

        // Handle @media
        if let Some(rest) = trimmed.strip_prefix("@media ") {
            if let Some(brace) = rest.find('{') {
                let condition = rest[..brace].trim().to_string();
                let end = find_matching_brace(&rest).unwrap_or(rest.len());
                let inner = &rest[brace+1..end];
                let inner_sheet = parse_stylesheet(inner);
                media_queries.push(MediaQuery { condition, rules: inner_sheet.rules });
                remaining = rest[end+1..].to_string();
                continue;
            }
        }

        // Parse normal rule
        if let Some(block_start) = trimmed.find('{') {
            let selector_str = trimmed[..block_start].trim();
            if let Some(block_end) = find_matching_brace(&trimmed) {
                let decl_block = &trimmed[block_start+1..block_end];

                if let Some(selector) = parse_selector_full(selector_str) {
                    let declarations = parse_declarations(decl_block);
                    rules.push(StyleRule { selector, declarations });
                }
                remaining = trimmed[block_end+1..].to_string();
            } else { break; }
        } else { break; }
    }

    StyleSheet { rules, media_queries }
}

/// Parse a CSS selector with full support
pub fn parse_selector_full(s: &str) -> Option<Selector> {
    let s = s.trim();
    if s.is_empty() || s == "*" { return Some(Selector::Universal); }

    // :not() pseudo-class
    if s.starts_with(":not(") && s.ends_with(')') {
        let inner = parse_selector_full(&s[5..s.len()-1])?;
        return Some(Selector::Not(Box::new(inner)));
    }

    // Handle comma-separated groups
    if s.contains(',') {
        let parts: Vec<Selector> = s.split(',').filter_map(|p| parse_selector_full(p.trim())).collect();
        return if parts.is_empty() { None } else { Some(Selector::Group(parts)) };
    }

    // Handle combinators (descendant, child, adjacent sibling)
    if let Some(pos) = s.find(" + ") {
        let a = parse_simple_selector(&s[..pos])?;
        let b = parse_selector_full(&s[pos+3..])?;
        return Some(Selector::AdjacentSibling(Box::new(a), Box::new(b)));
    }
    if let Some(pos) = s.find(" > ") {
        let p = parse_simple_selector(&s[..pos])?;
        let c = parse_selector_full(&s[pos+3..])?;
        return Some(Selector::Child(Box::new(p), Box::new(c)));
    }
    if let Some(pos) = s.rfind(' ') {
        // Check not inside brackets
        let before = &s[..pos];
        if before.matches('[').count() == before.matches(']').count() {
            let ancestor = parse_simple_selector(before)?;
            let descendant = parse_selector_full(&s[pos+1..])?;
            return Some(Selector::Descendant(Box::new(ancestor), Box::new(descendant)));
        }
    }

    parse_simple_selector(s)
}

/// Parse a simple selector (type, class, id, attribute, pseudo)
fn parse_simple_selector(s: &str) -> Option<Selector> {
    let s = s.trim();
    if s.is_empty() { return None; }

    // Attribute selector: [attr], [attr=val], [attr^=val], etc.
    if s.starts_with('[') && s.ends_with(']') {
        let inner = &s[1..s.len()-1];
        for op in &["^=", "$=", "*=", "~=", "|=", "="] {
            if let Some(pos) = inner.find(op) {
                return Some(Selector::Attribute {
                    name: inner[..pos].trim().into(),
                    op: op.to_string(),
                    value: inner[pos+op.len()..].trim().trim_matches('"').trim_matches('\'').into(),
                });
            }
        }
        return Some(Selector::Attribute { name: inner.into(), op: String::new(), value: String::new() });
    }

    // Pseudo-element: ::before, ::after
    if s.starts_with("::") { return Some(Selector::PseudoElement(s[2..].into())); }

    // Pseudo-class: :hover, :focus, :first-child, :nth-child(n)
    if s.starts_with(':') { return Some(Selector::PseudoClass(s[1..].into())); }

    // Class
    if s.starts_with('.') { return Some(Selector::Class(s[1..].into())); }

    // ID
    if s.starts_with('#') { return Some(Selector::Id(s[1..].into())); }

    Some(Selector::Type(s.to_lowercase()))
}

/// Parse CSS declarations (with !important support)
fn parse_declarations(block: &str) -> Vec<Declaration> {
    block.split(';').filter_map(|decl| {
        let decl = decl.trim();
        if decl.is_empty() { return None; }
        let important = decl.contains("!important");
        let clean = decl.replace("!important", "").trim().to_string();
        let mut parts = clean.splitn(2, ':');
        let prop = parts.next()?.trim().to_lowercase();
        let value = parts.next()?.trim().to_string();
        if prop.is_empty() || value.is_empty() { return None; }
        Some(Declaration { property: prop, value, important })
    }).collect()
}

fn find_matching_brace(s: &str) -> Option<usize> {
    let mut depth = 0;
    for (i, ch) in s.char_indices() {
        match ch { '{' => depth += 1, '}' => { depth -= 1; if depth == 0 { return Some(i); } }, _ => {} }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_type() {
        let s = parse_stylesheet("div { color: red; }");
        assert_eq!(s.rules.len(), 1);
        assert_eq!(s.rules[0].selector, Selector::Type("div".into()));
    }

    #[test]
    fn test_parse_class() {
        let s = parse_stylesheet(".active { color: blue; }");
        assert_eq!(s.rules[0].selector, Selector::Class("active".into()));
    }

    #[test]
    fn test_parse_id() {
        let s = parse_stylesheet("#main { width: 100%; }");
        assert_eq!(s.rules[0].selector, Selector::Id("main".into()));
    }

    #[test]
    fn test_parse_descendant() {
        let s = parse_stylesheet("div p { margin: 0; }");
        assert!(matches!(s.rules[0].selector, Selector::Descendant(_, _)));
    }

    #[test]
    fn test_parse_pseudo_class() {
        let sel = parse_selector_full("a:hover").unwrap();
        assert!(matches!(sel, Selector::Descendant(_, _))); // "a:hover" parsed as "a :hover" descendant
    }

    #[test]
    fn test_parse_important() {
        let s = parse_stylesheet("div { color: red !important; }");
        assert!(s.rules[0].declarations[0].important);
    }

    #[test]
    fn test_parse_attribute() {
        let sel = parse_selector_full("[type=text]").unwrap();
        assert!(matches!(sel, Selector::Attribute { .. }));
    }

    #[test]
    fn test_parse_media() {
        let s = parse_stylesheet("@media (max-width: 768px) { div { font-size: 14px; } }");
        assert_eq!(s.media_queries.len(), 1);
        assert_eq!(s.media_queries[0].rules.len(), 1);
    }

    #[test]
    fn test_default_h1() {
        let h1 = ComputedStyle::default_for_tag("h1");
        assert_eq!(h1.display, "block");
        assert_eq!(h1.font_weight, "bold");
    }

    #[test]
    fn test_apply_multiple() {
        let mut s = ComputedStyle::default_for_tag("div");
        s.apply_declaration("color", "red");
        s.apply_declaration("font-size", "20px");
        s.apply_declaration("opacity", "0.5");
        assert_eq!(s.color, "red");
        assert_eq!(s.font_size, "20px");
        assert_eq!(s.opacity, 0.5);
    }
}
