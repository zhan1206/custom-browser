// ============================================================
// Paint Commands - Complete paint instruction set
//
// Supports: fills, text, images, borders, gradients,
// shadows, rounded corners, clipping, transforms
// ============================================================

/// A complete paint command for the rendering pipeline
#[derive(Debug, Clone)]
pub enum PaintCommand {
    /// Fill a rectangle with a solid color
    FillRect {
        x: f32, y: f32,
        width: f32, height: f32,
        color: [u8; 4], // RGBA
    },
    /// Draw text
    DrawText {
        text: String,
        x: f32, y: f32,
        font_size: f32,
        font_family: String,
        color: [u8; 4],
        bold: bool,
        italic: bool,
    },
    /// Draw an image
    DrawImage {
        x: f32, y: f32,
        width: f32, height: f32,
        image_data: Vec<u8>,
        source_x: Option<f32>,
        source_y: Option<f32>,
        source_width: Option<f32>,
        source_height: Option<f32>,
    },
    /// Draw a border
    DrawBorder {
        x: f32, y: f32,
        width: f32, height: f32,
        border_width: f32,
        border_style: BorderStyle,
        color: [u8; 4],
        radius: f32, // Border radius for rounded corners
    },
    /// Draw a linear gradient
    DrawGradient {
        x: f32, y: f32,
        width: f32, height: f32,
        start_color: [u8; 4],
        end_color: [u8; 4],
        direction: f32, // Angle in degrees (0=top-to-bottom)
    },
    /// Draw a box shadow
    DrawShadow {
        x: f32, y: f32,
        width: f32, height: f32,
        color: [u8; 4],
        blur_radius: f32,
        offset_x: f32,
        offset_y: f32,
        inset: bool,
    },
    /// Push a clip region
    PushClip {
        x: f32, y: f32,
        width: f32, height: f32,
        radius: f32,
    },
    /// Pop the current clip region
    PopClip,
    /// Push a transform
    PushTransform {
        matrix: [f32; 6], // 2D affine transform matrix
    },
    /// Pop the current transform
    PopTransform,
    /// Set the global opacity for subsequent commands
    SetOpacity {
        opacity: f32,
    },
}

/// Border style
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BorderStyle {
    Solid,
    Dashed,
    Dotted,
    Double,
    Groove,
    Ridge,
    Inset,
    Outset,
    None,
}

/// Paint command list with memory tracking
#[derive(Debug, Clone)]
pub struct PaintList {
    pub commands: Vec<PaintCommand>,
    estimated_memory: usize,
}

impl PaintList {
    pub fn new() -> Self {
        PaintList {
            commands: Vec::new(),
            estimated_memory: 0,
        }
    }

    pub fn with_capacity(capacity: usize) -> Self {
        PaintList {
            commands: Vec::with_capacity(capacity),
            estimated_memory: 0,
        }
    }

    /// Add a paint command
    pub fn push(&mut self, cmd: PaintCommand) {
        self.estimated_memory += Self::estimate_cmd_memory(&cmd);
        self.commands.push(cmd);
    }

    /// Clear all commands
    pub fn clear(&mut self) {
        self.commands.clear();
        self.estimated_memory = 0;
    }

    /// Get the number of commands
    pub fn len(&self) -> usize {
        self.commands.len()
    }

    /// Check if empty
    pub fn is_empty(&self) -> bool {
        self.commands.is_empty()
    }

    /// Get estimated memory usage
    pub fn memory_estimate(&self) -> usize {
        self.estimated_memory
    }

    /// Iterate over commands
    pub fn iter(&self) -> impl Iterator<Item = &PaintCommand> {
        self.commands.iter()
    }

    fn estimate_cmd_memory(cmd: &PaintCommand) -> usize {
        match cmd {
            PaintCommand::FillRect { .. } => 32,
            PaintCommand::DrawText { text, .. } => 64 + text.len(),
            PaintCommand::DrawImage { image_data, .. } => 128 + image_data.len(),
            PaintCommand::DrawBorder { .. } => 48,
            PaintCommand::DrawGradient { .. } => 64,
            PaintCommand::DrawShadow { .. } => 56,
            PaintCommand::PushClip { .. } => 32,
            PaintCommand::PopClip => 8,
            PaintCommand::PushTransform { .. } => 56,
            PaintCommand::PopTransform => 8,
            PaintCommand::SetOpacity { .. } => 16,
        }
    }
}

impl Default for PaintList {
    fn default() -> Self {
        Self::new()
    }
}
