// Layout Engine - Block and Inline layout implementation
//
// Currently supports:
//   - Block layout: vertical stacking with margin collapsing
//   - Inline layout: horizontal flow within line boxes
//   - Basic box model calculations
//   - Viewport-constrained width resolution

pub mod box_model;
pub mod block;
pub mod inline;
pub mod flex;

use css_parser::ComputedStyle;
use std::collections::HashMap;

/// A layout box in the render tree
#[derive(Debug, Clone)]
pub struct LayoutBox {
    /// Position relative to parent (or viewport for root)
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    /// Box model edges
    pub margin: EdgeSizes,
    pub padding: EdgeSizes,
    pub border: EdgeSizes,
    /// Computed CSS style
    pub computed_style: ComputedStyle,
    /// Box type
    pub box_type: BoxType,
    /// Tag name for default styling
    pub tag_name: String,
    /// Child layout boxes
    pub children: Vec<LayoutBox>,
}

#[derive(Debug, Clone, Copy)]
pub struct EdgeSizes {
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub left: f32,
}

impl EdgeSizes {
    pub fn zero() -> Self { EdgeSizes { top: 0.0, right: 0.0, bottom: 0.0, left: 0.0 } }
}

#[derive(Debug, Clone, PartialEq)]
pub enum BoxType {
    BlockNode,
    InlineNode,
    TextNode(String),
    AnonymousBlock,
}

/// Layout engine - performs block and inline layout
pub struct LayoutEngine;

impl LayoutEngine {
    pub fn new() -> Self { LayoutEngine }

    /// Perform full layout on a layout tree within a viewport
    pub fn layout(&self, root: &mut LayoutBox, viewport_width: f32) {
        // Resolve width for root
        if root.computed_style.width == "auto" {
            root.width = viewport_width - root.margin.left - root.margin.right
                - root.padding.left - root.padding.right;
        } else if let Ok(w) = parse_px(&root.computed_style.width) {
            root.width = w;
        } else {
            root.width = viewport_width;
        }

        // Layout children
        self.layout_children(root, viewport_width);
    }

    /// Layout all children of a box
    fn layout_children(&self, parent: &mut LayoutBox, container_width: f32) {
        let content_width = container_width - parent.padding.left - parent.padding.right;

        let mut current_y = parent.padding.top;
        let mut prev_margin_bottom = 0.0f32;

        for child in parent.children.iter_mut() {
            match child.box_type {
                BoxType::BlockNode => {
                    // Margin collapsing: adjacent vertical margins collapse to max
                    let collapsed_margin = prev_margin_bottom.max(child.margin.top);
                    current_y += collapsed_margin;

                    // Resolve width
                    if child.computed_style.width == "auto" {
                        child.width = content_width - child.margin.left - child.margin.right
                            - child.padding.left - child.padding.right;
                    } else if let Ok(w) = parse_px(&child.computed_style.width) {
                        child.width = w.min(content_width);
                    }

                    // Position
                    child.x = parent.padding.left + child.margin.left;
                    child.y = current_y;

                    // Height: determined by content (simplified: use explicit height or estimate)
                    if child.computed_style.height == "auto" {
                        // Estimate height from children or default
                        child.height = Self::estimate_height(child);
                    } else if let Ok(h) = parse_px(&child.computed_style.height) {
                        child.height = h;
                    }

                    current_y += child.height + child.margin.bottom + child.padding.bottom;
                    prev_margin_bottom = child.margin.bottom;

                    // Recurse into children
                    self.layout_children(child, child.width);
                }
                BoxType::InlineNode | BoxType::TextNode(_) => {
                    // Inline layout: flow horizontally
                    child.x = parent.padding.left;
                    child.y = current_y;
                    child.width = content_width;
                    child.height = 20.0; // Default line height
                    current_y += child.height;
                }
                BoxType::AnonymousBlock => {
                    child.x = parent.padding.left;
                    child.y = current_y;
                    child.width = content_width;
                    child.height = 0.0;
                }
            }
        }

        // Set parent height based on children
        if parent.computed_style.height == "auto" {
            parent.height = current_y + parent.padding.bottom;
        }
    }

    /// Estimate the height of a block based on its children and font size
    fn estimate_height(box_: &LayoutBox) -> f32 {
        if !box_.children.is_empty() {
            // Sum child heights + margins
            let mut total = 0.0f32;
            for child in &box_.children {
                total += child.height + child.margin.top + child.margin.bottom;
            }
            total + box_.padding.top + box_.padding.bottom
        } else {
            // Default minimum height for empty blocks
            20.0 + box_.padding.top + box_.padding.bottom
        }
    }

    /// Create a layout box from a DOM element with default styling
    pub fn create_layout_box(tag_name: &str, text_content: Option<&str>) -> LayoutBox {
        let style = ComputedStyle::default_for_tag(tag_name);
        let box_type = if style.display == "block" { BoxType::BlockNode }
            else { BoxType::InlineNode };

        LayoutBox {
            x: 0.0, y: 0.0, width: 0.0, height: 0.0,
            margin: EdgeSizes { top: style.margin_top, right: style.margin_right,
                bottom: style.margin_bottom, left: style.margin_left },
            padding: EdgeSizes { top: style.padding_top, right: style.padding_right,
                bottom: style.padding_bottom, left: style.padding_left },
            border: EdgeSizes::zero(),
            computed_style: style,
            box_type,
            tag_name: tag_name.to_string(),
            children: if let Some(text) = text_content {
                if !text.trim().is_empty() {
                    vec![LayoutBox {
                        x: 0.0, y: 0.0, width: 0.0, height: 20.0,
                        margin: EdgeSizes::zero(), padding: EdgeSizes::zero(),
                        border: EdgeSizes::zero(),
                        computed_style: ComputedStyle::default_for_tag("span"),
                        box_type: BoxType::TextNode(text.trim().to_string()),
                        tag_name: "#text".into(), children: Vec::new(),
                    }]
                } else { Vec::new() }
            } else { Vec::new() },
        }
    }
}

fn parse_px(value: &str) -> Result<f32, ()> {
    let v = value.trim().trim_end_matches("px").trim();
    v.parse::<f32>().map_err(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_layout_box() {
        let box_ = LayoutEngine::create_layout_box("div", Some("Hello"));
        assert_eq!(box_.tag_name, "div");
        assert_eq!(box_.box_type, BoxType::BlockNode);
        assert_eq!(box_.children.len(), 1);
        assert_eq!(box_.children[0].box_type, BoxType::TextNode("Hello".into()));
    }

    #[test]
    fn test_block_layout() {
        let engine = LayoutEngine::new();
        let mut root = LayoutEngine::create_layout_box("body", None);
        root.children.push(LayoutEngine::create_layout_box("p", Some("First")));
        root.children.push(LayoutEngine::create_layout_box("p", Some("Second")));

        engine.layout(&mut root, 800.0);

        assert!(root.width > 0.0);
        assert!(root.height > 0.0);
        assert_eq!(root.children.len(), 2);
        // Second paragraph should be below the first
        assert!(root.children[1].y > root.children[0].y);
    }

    #[test]
    fn test_margin_collapsing() {
        let engine = LayoutEngine::new();
        let mut root = LayoutEngine::create_layout_box("body", None);
        let mut p1 = LayoutEngine::create_layout_box("p", Some("A"));
        p1.margin.bottom = 20.0;
        let mut p2 = LayoutEngine::create_layout_box("p", Some("B"));
        p2.margin.top = 30.0;
        root.children.push(p1);
        root.children.push(p2);

        engine.layout(&mut root, 800.0);
        // Margin should collapse: gap = max(20, 30) = 30, not 20+30=50
        assert!(root.children[1].y - (root.children[0].y + root.children[0].height) < 40.0);
    }
}
