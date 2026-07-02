// Renderer - Complete CPU rendering pipeline
//
// Pipeline: Layout → Paint → Rasterize → Composite → Display
// Tiled rendering for viewport optimization

pub mod paint;
pub mod layer;
pub mod compositor;
pub mod tile;
pub mod raster;
pub mod gpu;

/// Renderer configuration
pub struct RenderConfig {
    pub viewport_width: u32,
    pub viewport_height: u32,
    pub device_pixel_ratio: f32,
    pub gpu_accelerated: bool,
    pub tile_size: u32,
}

impl Default for RenderConfig {
    fn default() -> Self {
        RenderConfig { viewport_width: 1920, viewport_height: 1080, device_pixel_ratio: 1.0, gpu_accelerated: false, tile_size: 256 }
    }
}

/// Main renderer - orchestrates the full pipeline
pub struct Renderer {
    pub config: RenderConfig,
    layer_tree: layer::LayerTree,
    tile_manager: tile::TileManager,
    compositor: compositor::Compositor,
}

impl Renderer {
    pub fn new(config: RenderConfig) -> Self {
        Renderer {
            config,
            layer_tree: layer::LayerTree::new(),
            tile_manager: tile::TileManager::new(config.tile_size, 4),
            compositor: compositor::Compositor::new(config.viewport_width, config.viewport_height),
        }
    }

    /// Execute the full rendering pipeline
    pub fn render_frame(&mut self) -> Vec<u8> {
        self.layer_tree.build();
        let tiles = self.tile_manager.rasterize_layers(
            &self.layer_tree, self.config.viewport_width, self.config.viewport_height, self.config.device_pixel_ratio,
        );
        self.compositor.composite_tiles(&tiles, self.config.viewport_width, self.config.viewport_height)
    }

    /// Add a paint command to a layer
    pub fn add_paint_command(&mut self, layer_id: u32, cmd: paint::PaintCommand) {
        if let Some(layer) = self.layer_tree.get_layer_mut(layer_id) {
            layer.paint_list.push(cmd);
            layer.dirty = true;
        }
    }

    /// Create a new composite layer
    pub fn create_layer(&mut self, width: f32, height: f32) -> u32 {
        self.layer_tree.add_layer(width, height)
    }

    /// Invalidate a region for re-rendering
    pub fn invalidate_region(&mut self, x: u32, y: u32, w: u32, h: u32) {
        self.tile_manager.invalidate_region(x, y, w, h);
    }
}
