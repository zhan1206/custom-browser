// Inline Layout Algorithm - Complete implementation

use crate::LayoutBox;
use crate::BoxType;

pub struct InlineLayout;

impl InlineLayout {
    /// Layout inline children within a block container
    pub fn layout_children(container: &mut LayoutBox, content_width: f32, start_y: f32) {
        let mut current_x = container.padding.left;
        let mut current_y = start_y + container.padding.top;
        let line_height = 20.0f32; // Default line height
        let max_x = container.padding.left + content_width;

        for child in container.children.iter_mut() {
            match &child.box_type {
                BoxType::InlineNode | BoxType::TextNode(_) => {
                    // Estimate text width (rough: 8px per char for 16px font)
                    let text_width = match &child.box_type {
                        BoxType::TextNode(s) => (s.len() as f32) * 8.0,
                        _ => 50.0, // Default inline element width
                    };

                    // Wrap to next line if needed
                    if current_x + text_width > max_x && current_x > container.padding.left {
                        current_x = container.padding.left;
                        current_y += line_height;
                    }

                    child.x = current_x;
                    child.y = current_y;
                    child.width = text_width.min(content_width);
                    child.height = line_height;

                    current_x += child.width;
                }
                BoxType::BlockNode => {
                    // Block in inline context: start new line
                    current_x = container.padding.left;
                    current_y += line_height;
                    child.x = container.padding.left;
                    child.y = current_y;
                }
                _ => {}
            }
        }

        // Update container height
        if container.computed_style.height == "auto" || container.height == 0.0 {
            container.height = (current_y + line_height + container.padding.bottom).max(20.0);
        }
    }
}
