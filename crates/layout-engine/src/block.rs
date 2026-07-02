// Block Layout Algorithm - Complete implementation

use crate::LayoutBox;
use crate::BoxType;

pub struct BlockLayout;

impl BlockLayout {
    /// Perform block layout on children within a container
    pub fn layout_children(container: &mut LayoutBox, content_width: f32) {
        let mut current_y = container.padding.top;
        let mut prev_margin_bottom = 0.0f32;

        for child in container.children.iter_mut() {
            if child.box_type != BoxType::BlockNode { continue; }

            // Margin collapsing: adjacent vertical margins collapse to max
            current_y += prev_margin_bottom.max(child.margin.top);

            // Resolve width (auto, percentage, or fixed)
            child.width = Self::resolve_width(child, content_width);

            // Position horizontally
            let available = content_width - child.margin.left - child.margin.right;
            if child.computed_style.display == "block" && child.width < available {
                // Center block if narrower than container (auto margins)
                let remaining = available - child.width;
                child.x = container.padding.left + child.margin.left + remaining / 2.0;
            } else {
                child.x = container.padding.left + child.margin.left;
            }

            child.y = current_y;

            // Resolve height
            child.height = Self::resolve_height(child);

            current_y += child.height + child.margin.bottom;
            prev_margin_bottom = child.margin.bottom;
        }

        if container.computed_style.height == "auto" || container.height == 0.0 {
            container.height = (current_y + container.padding.bottom).max(20.0);
        }
    }

    fn resolve_width(box_: &LayoutBox, container_width: f32) -> f32 {
        let style = &box_.computed_style;
        match style.width.as_str() {
            "auto" => {
                container_width - box_.margin.left - box_.margin.right
                    - box_.padding.left - box_.padding.right
            }
            w if w.ends_with('%') => {
                let pct: f32 = w.trim_end_matches('%').parse().unwrap_or(100.0);
                container_width * pct / 100.0
            }
            w if w.ends_with("px") => {
                w.trim_end_matches("px").parse().unwrap_or(container_width)
            }
            _ => container_width,
        }
    }

    fn resolve_height(box_: &LayoutBox) -> f32 {
        let style = &box_.computed_style;
        match style.height.as_str() {
            "auto" => {
                // Estimate from children or use minimum
                if !box_.children.is_empty() {
                    box_.children.iter().map(|c| c.y + c.height - box_.y).fold(0.0f32, f32::max)
                        + box_.padding.bottom
                } else {
                    20.0 + box_.padding.top + box_.padding.bottom
                }
            }
            h if h.ends_with("px") => {
                h.trim_end_matches("px").parse().unwrap_or(20.0)
            }
            _ => 20.0 + box_.padding.top + box_.padding.bottom,
        }
    }
}
