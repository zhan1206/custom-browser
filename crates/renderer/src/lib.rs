// ============================================================
// Renderer - Complete Rendering Pipeline
//
// Pipeline: Parse → Style → Layout → Paint → Rasterize → Composite
// Multi-threaded: Main thread + Compositor thread + Raster threads
// Tiled rendering for viewport-optimized display
// GPU-accelerated compositing with independent layers
// ============================================================

pub mod paint;
pub mod layer;
pub mod compositor;
pub mod tile;
pub mod raster;
pub mod gpu;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// Renderer configuration
pub struct RenderConfig {
    pub viewport_width: u32,
    pub viewport_height: u32,
    pub device_pixel_ratio: f32,
    pub gpu_accelerated: bool,
    pub tile_size: u32,
    pub max_layers: usize,
    pub max_raster_threads: usize,
}

impl Default for RenderConfig {
    fn default() -> Self {
        RenderConfig {
            viewport_width: 1920,
            viewport_height: 1080,
            device_pixel_ratio: 1.0,
            gpu_accelerated: true,
            tile_size: 256,          // 256x256 pixel tiles
            max_layers: 128,         // Maximum composite layers
            max_raster_threads: 4,   // Rasterization worker threads
        }
    }
}

/// Render phase in the pipeline
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RenderPhase {
    Idle,
    Parsing,
    StyleCalculation,
    Layout,
    PaintGeneration,
    Rasterization,
    Compositing,
    Presenting,
}

/// Main renderer orchestrating the full pipeline
pub struct Renderer {
    pub config: RenderConfig,
    phase: RenderPhase,
    is_rendering: AtomicBool,
    frame_count: u64,
    /// Layer tree built from layout
    layer_tree: layer::LayerTree,
    /// Tile manager for tiled rendering
    tile_manager: tile::TileManager,
    /// Compositor for final frame assembly
    compositor: compositor::Compositor,
}

impl Renderer {
    pub fn new(config: RenderConfig) -> Self {
        let layer_tree = layer::LayerTree::new();
        let tile_manager = tile::TileManager::new(config.tile_size, config.max_raster_threads);
        let compositor = compositor::Compositor::new(config.viewport_width, config.viewport_height);

        Renderer {
            config,
            phase: RenderPhase::Idle,
            is_rendering: AtomicBool::new(false),
            frame_count: 0,
            layer_tree,
            tile_manager,
            compositor,
        }
    }

    /// Execute the full rendering pipeline for a frame
    pub fn render_frame(&mut self) -> Vec<u8> {
        self.is_rendering.store(true, Ordering::SeqCst);
        self.frame_count += 1;

        // Phase 1: Build layer tree from layout
        self.phase = RenderPhase::PaintGeneration;
        self.layer_tree.build();

        // Phase 2: Rasterize layers into tiles
        self.phase = RenderPhase::Rasterization;
        let rasterized_tiles = self.tile_manager.rasterize_layers(
            &self.layer_tree,
            self.config.viewport_width,
            self.config.viewport_height,
            self.config.device_pixel_ratio,
        );

        // Phase 3: Composite tiles into final framebuffer
        self.phase = RenderPhase::Compositing;
        let framebuffer = self.compositor.composite_tiles(
            &rasterized_tiles,
            self.config.viewport_width,
            self.config.viewport_height,
        );

        self.phase = RenderPhase::Idle;
        self.is_rendering.store(false, Ordering::SeqCst);
        framebuffer
    }

    /// Invalidate a region for re-rendering (incremental update)
    pub fn invalidate_region(&mut self, _x: u32, _y: u32, _width: u32, _height: u32) {
        // Mark tiles in this region as dirty
        self.tile_manager.invalidate_region(_x, _y, _width, _height);
    }

    /// Promote an element to its own composite layer
    pub fn promote_to_layer(&mut self, element_id: u64, reason: layer::LayerPromotionReason) {
        self.layer_tree.promote_element(element_id, reason);
    }

    /// Get current render phase
    pub fn current_phase(&self) -> RenderPhase {
        self.phase
    }

    /// Get frame statistics
    pub fn frame_count(&self) -> u64 {
        self.frame_count
    }

    /// Check if currently rendering
    pub fn is_rendering(&self) -> bool {
        self.is_rendering.load(Ordering::SeqCst)
    }
}
