// Flexbox Layout - Basic row/column layout implementation

use crate::LayoutBox;
use crate::BoxType;

pub struct FlexLayout;

impl FlexLayout {
    /// Perform flex layout on children
    pub fn layout_children(container: &mut LayoutBox, content_width: f32, content_height: f32) {
        let display = &container.computed_style.display;
        if display != "flex" { return; }

        // Default: row direction
        let is_row = true; // flex-direction: row (default)
        let mut offset = if is_row { container.padding.left } else { container.padding.top };
        let spacing = 8.0f32; // gap between items

        let child_count = container.children.len() as f32;
        let available = if is_row {
            content_width - container.padding.left - container.padding.right
        } else {
            content_height - container.padding.top - container.padding.bottom
        };
        let item_size = if child_count > 0.0 {
            (available - spacing * (child_count - 1.0)) / child_count
        } else {
            available
        };

        for child in container.children.iter_mut() {
            if child.box_type == BoxType::BlockNode || child.box_type == BoxType::InlineNode {
                if is_row {
                    child.x = offset;
                    child.y = container.padding.top;
                    child.width = item_size.max(50.0);
                    child.height = content_height - container.padding.top - container.padding.bottom;
                } else {
                    child.x = container.padding.left;
                    child.y = offset;
                    child.width = content_width - container.padding.left - container.padding.right;
                    child.height = item_size.max(50.0);
                }
                offset += item_size + spacing;
            }
        }
    }
}
