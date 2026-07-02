// Layout Engine - Placeholder for Phase 2

pub mod box_model;
pub mod block;
pub mod inline;
pub mod flex;

use css_parser::ComputedStyle;

/// A layout box in the render tree
pub struct LayoutBox {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub margin: EdgeSizes,
    pub padding: EdgeSizes,
    pub border: EdgeSizes,
    pub computed_style: ComputedStyle,
    pub box_type: BoxType,
    pub children: Vec<LayoutBox>,
}

/// Edge sizes for margin/padding/border
pub struct EdgeSizes {
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub left: f32,
}

impl EdgeSizes {
    pub fn zero() -> Self {
        EdgeSizes { top: 0.0, right: 0.0, bottom: 0.0, left: 0.0 }
    }
}

/// Types of layout boxes
pub enum BoxType {
    BlockNode,
    InlineNode,
    TextNode(String),
    AnonymousBlock,
}

/// Layout engine
pub struct LayoutEngine;

impl LayoutEngine {
    pub fn new() -> Self {
        LayoutEngine
    }

    pub fn layout(&self, _root: &LayoutBox, _viewport_width: f32, _viewport_height: f32) -> LayoutBox {
        // TODO: Implement layout algorithms
        LayoutBox {
            x: 0.0, y: 0.0,
            width: _viewport_width,
            height: _viewport_height,
            margin: EdgeSizes::zero(),
            padding: EdgeSizes::zero(),
            border: EdgeSizes::zero(),
            computed_style: ComputedStyle::default_style(),
            box_type: BoxType::BlockNode,
            children: Vec::new(),
        }
    }
}
