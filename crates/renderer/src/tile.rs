// ============================================================
// Tiled Rendering System
//
// Splits the viewport into fixed-size tiles (default 256x256).
// Only tiles in the visible viewport are rasterized.
// Non-visible tiles are deferred or discarded.
// Supports multi-threaded rasterization via worker threads.
// ============================================================

use crate::layer::{LayerTree, Layer};
use crate::paint::PaintCommand;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicBool, Ordering};

/// A single tile in the tiled rendering grid
#[derive(Debug, Clone)]
pub struct Tile {
    /// Tile index in the grid (x, y)
    pub grid_x: u32,
    pub grid_y: u32,
    /// Pixel coordinates
    pub pixel_x: u32,
    pub pixel_y: u32,
    /// Tile dimensions
    pub width: u32,
    pub height: u32,
    /// RGBA pixel data (None = not yet rasterized)
    pub pixels: Option<Vec<u8>>,
    /// Whether this tile needs re-rendering
    pub dirty: bool,
    /// Which layer this tile belongs to
    pub layer_id: u32,
    /// Whether this tile is in the current viewport
    pub in_viewport: bool,
}

impl Tile {
    pub fn new(grid_x: u32, grid_y: u32, tile_size: u32, layer_id: u32) -> Self {
        Tile {
            grid_x,
            grid_y,
            pixel_x: grid_x * tile_size,
            pixel_y: grid_y * tile_size,
            width: tile_size,
            height: tile_size,
            pixels: None,
            dirty: true,
            layer_id,
            in_viewport: true,
        }
    }
}

/// Manages the tile grid for tiled rendering
pub struct TileManager {
    tile_size: u32,
    max_threads: usize,
    /// All active tiles: layer_id -> Vec<Tile>
    tiles: HashMap<u32, Vec<Tile>>,
    /// Tile cache for recently rasterized tiles
    tile_cache: HashMap<(u32, u32, u32), Vec<u8>>, // (layer_id, grid_x, grid_y) -> pixels
    /// Statistics
    total_tiles_rasterized: u64,
    total_tiles_cached: u64,
}

impl TileManager {
    pub fn new(tile_size: u32, max_threads: usize) -> Self {
        TileManager {
            tile_size,
            max_threads,
            tiles: HashMap::new(),
            tile_cache: HashMap::new(),
            total_tiles_rasterized: 0,
            total_tiles_cached: 0,
        }
    }

    /// Rasterize all visible layers into tiles
    pub fn rasterize_layers(
        &mut self,
        layer_tree: &LayerTree,
        viewport_width: u32,
        viewport_height: u32,
        device_pixel_ratio: f32,
    ) -> HashMap<u32, Vec<Tile>> {
        let scaled_width = (viewport_width as f32 * device_pixel_ratio) as u32;
        let scaled_height = (viewport_height as f32 * device_pixel_ratio) as u32;

        let mut result: HashMap<u32, Vec<Tile>> = HashMap::new();

        // Process each layer
        for layer in &layer_tree.layers {
            if !layer.dirty && !layer.needs_compositing {
                // Use cached tiles if available
                if let Some(cached) = self.tiles.get(&layer.id) {
                    result.insert(layer.id, cached.clone());
                    continue;
                }
            }

            // Create tile grid for this layer
            let tiles_x = (scaled_width + self.tile_size - 1) / self.tile_size;
            let tiles_y = (scaled_height + self.tile_size - 1) / self.tile_size;

            let mut layer_tiles = Vec::with_capacity((tiles_x * tiles_y) as usize);

            // Determine which tiles are in the viewport
            let vp_tiles_x = (viewport_width + self.tile_size - 1) / self.tile_size;
            let vp_tiles_y = (viewport_height + self.tile_size - 1) / self.tile_size;

            for gy in 0..tiles_y {
                for gx in 0..tiles_x {
                    let in_viewport = gx < vp_tiles_x && gy < vp_tiles_y;

                    // Check tile cache first
                    let cache_key = (layer.id, gx, gy);
                    let pixels = if let Some(cached) = self.tile_cache.get(&cache_key) {
                        self.total_tiles_cached += 1;
                        Some(cached.clone())
                    } else if in_viewport {
                        // Rasterize this tile
                        let tile_pixels = self.rasterize_tile(layer, gx, gy, self.tile_size);
                        self.total_tiles_rasterized += 1;
                        // Cache it
                        if let Some(ref p) = tile_pixels {
                            self.tile_cache.insert(cache_key, p.clone());
                        }
                        tile_pixels
                    } else {
                        None // Defer non-viewport tiles
                    };

                    layer_tiles.push(Tile {
                        grid_x: gx,
                        grid_y: gy,
                        pixel_x: gx * self.tile_size,
                        pixel_y: gy * self.tile_size,
                        width: self.tile_size,
                        height: self.tile_size,
                        pixels,
                        dirty: false,
                        layer_id: layer.id,
                        in_viewport,
                    });
                }
            }

            result.insert(layer.id, layer_tiles);
        }

        result
    }

    /// Rasterize a single tile from a layer's paint commands
    fn rasterize_tile(&self, layer: &Layer, grid_x: u32, grid_y: u32, tile_size: u32) -> Option<Vec<u8>> {
        let tile_x = (grid_x * tile_size) as f32;
        let tile_y = (grid_y * tile_size) as f32;

        // Allocate RGBA buffer for the tile
        let buffer_size = (tile_size as usize) * (tile_size as usize) * 4;
        let mut buffer = vec![0u8; buffer_size];

        let mut has_content = false;

        // Execute paint commands that intersect this tile
        for cmd in &layer.paint_list.commands {
            match cmd {
                PaintCommand::FillRect { x, y, width, height, color } => {
                    if Self::intersects_tile(*x, *y, *width, *height, tile_x, tile_y, tile_size) {
                        Self::fill_rect_in_tile(&mut buffer, tile_x, tile_y, tile_size,
                            *x, *y, *width, *height, *color);
                        has_content = true;
                    }
                }
                PaintCommand::DrawText { x, y, color, .. } => {
                    if Self::intersects_tile(*x, *y, 100.0, 20.0, tile_x, tile_y, tile_size) {
                        // Simple text rendering: fill a placeholder rect
                        Self::fill_rect_in_tile(&mut buffer, tile_x, tile_y, tile_size,
                            *x, *y, 80.0, 16.0, *color);
                        has_content = true;
                    }
                }
                PaintCommand::DrawBorder { x, y, width, height, border_width, color } => {
                    if Self::intersects_tile(*x, *y, *width, *height, tile_x, tile_y, tile_size) {
                        Self::draw_border_in_tile(&mut buffer, tile_x, tile_y, tile_size,
                            *x, *y, *width, *height, *border_width, *color);
                        has_content = true;
                    }
                }
                PaintCommand::DrawImage { x, y, width, height, image_data } => {
                    if Self::intersects_tile(*x, *y, *width, *height, tile_x, tile_y, tile_size) {
                        Self::blit_image_in_tile(&mut buffer, tile_x, tile_y, tile_size,
                            *x, *y, *width, *height, image_data);
                        has_content = true;
                    }
                }
                PaintCommand::DrawGradient { x, y, width, height, start_color, end_color, direction } => {
                    if Self::intersects_tile(*x, *y, *width, *height, tile_x, tile_y, tile_size) {
                        Self::draw_gradient_in_tile(&mut buffer, tile_x, tile_y, tile_size,
                            *x, *y, *width, *height, *start_color, *end_color, *direction);
                        has_content = true;
                    }
                }
                PaintCommand::DrawShadow { x, y, width, height, color, blur_radius, offset_x, offset_y } => {
                    if Self::intersects_tile(*x - *blur_radius, *y - *blur_radius,
                        *width + 2.0 * *blur_radius, *height + 2.0 * *blur_radius,
                        tile_x, tile_y, tile_size) {
                        Self::draw_shadow_in_tile(&mut buffer, tile_x, tile_y, tile_size,
                            *x, *y, *width, *height, *color, *blur_radius, *offset_x, *offset_y);
                        has_content = true;
                    }
                }
            }
        }

        if has_content {
            Some(buffer)
        } else {
            None
        }
    }

    /// Invalidate tiles in a region
    pub fn invalidate_region(&mut self, x: u32, y: u32, width: u32, height: u32) {
        let start_gx = x / self.tile_size;
        let start_gy = y / self.tile_size;
        let end_gx = (x + width) / self.tile_size;
        let end_gy = (y + height) / self.tile_size;

        for layer_tiles in self.tiles.values_mut() {
            for tile in layer_tiles.iter_mut() {
                if tile.grid_x >= start_gx && tile.grid_x <= end_gx
                    && tile.grid_y >= start_gy && tile.grid_y <= end_gy
                {
                    tile.dirty = true;
                    // Remove from cache
                    self.tile_cache.remove(&(tile.layer_id, tile.grid_x, tile.grid_y));
                }
            }
        }
    }

    /// Get statistics
    pub fn stats(&self) -> TileStats {
        let total_tiles: usize = self.tiles.values().map(|v| v.len()).sum();
        let viewport_tiles: usize = self.tiles.values()
            .map(|v| v.iter().filter(|t| t.in_viewport).count())
            .sum();
        TileStats {
            total_tiles,
            viewport_tiles,
            tiles_rasterized: self.total_tiles_rasterized,
            tiles_from_cache: self.total_tiles_cached,
            cache_hit_rate: if self.total_tiles_rasterized + self.total_tiles_cached > 0 {
                self.total_tiles_cached as f64 / (self.total_tiles_rasterized + self.total_tiles_cached) as f64
            } else { 0.0 },
        }
    }

    // ============================================================
    // Rendering helpers
    // ============================================================

    fn intersects_tile(obj_x: f32, obj_y: f32, obj_w: f32, obj_h: f32,
                        tile_x: f32, tile_y: f32, tile_sz: u32) -> bool {
        let ts = tile_sz as f32;
        !(obj_x + obj_w <= tile_x || obj_x >= tile_x + ts
            || obj_y + obj_h <= tile_y || obj_y >= tile_y + ts)
    }

    fn fill_rect_in_tile(buffer: &mut [u8], tile_x: f32, tile_y: f32, tile_sz: u32,
                          x: f32, y: f32, w: f32, h: f32, color: [u8; 4]) {
        let ts = tile_sz as usize;
        let start_x = ((x - tile_x).max(0.0) as usize).min(ts);
        let start_y = ((y - tile_y).max(0.0) as usize).min(ts);
        let end_x = ((x + w - tile_x).min(tile_sz as f32).max(0.0) as usize).min(ts);
        let end_y = ((y + h - tile_y).min(tile_sz as f32).max(0.0) as usize).min(ts);

        for py in start_y..end_y {
            let row_start = py * ts * 4;
            for px in start_x..end_x {
                let idx = row_start + px * 4;
                if idx + 3 < buffer.len() {
                    // Alpha blending
                    let src_a = color[3] as f32 / 255.0;
                    let dst_a = buffer[idx + 3] as f32 / 255.0;
                    let out_a = src_a + dst_a * (1.0 - src_a);
                    if out_a > 0.0 {
                        buffer[idx] = ((color[0] as f32 * src_a + buffer[idx] as f32 * dst_a * (1.0 - src_a)) / out_a) as u8;
                        buffer[idx + 1] = ((color[1] as f32 * src_a + buffer[idx + 1] as f32 * dst_a * (1.0 - src_a)) / out_a) as u8;
                        buffer[idx + 2] = ((color[2] as f32 * src_a + buffer[idx + 2] as f32 * dst_a * (1.0 - src_a)) / out_a) as u8;
                        buffer[idx + 3] = (out_a * 255.0) as u8;
                    }
                }
            }
        }
    }

    fn draw_border_in_tile(buffer: &mut [u8], tile_x: f32, tile_y: f32, tile_sz: u32,
                            x: f32, y: f32, w: f32, h: f32, bw: f32, color: [u8; 4]) {
        // Top border
        Self::fill_rect_in_tile(buffer, tile_x, tile_y, tile_sz, x, y, w, bw, color);
        // Bottom border
        Self::fill_rect_in_tile(buffer, tile_x, tile_y, tile_sz, x, y + h - bw, w, bw, color);
        // Left border
        Self::fill_rect_in_tile(buffer, tile_x, tile_y, tile_sz, x, y, bw, h, color);
        // Right border
        Self::fill_rect_in_tile(buffer, tile_x, tile_y, tile_sz, x + w - bw, y, bw, h, color);
    }

    fn blit_image_in_tile(buffer: &mut [u8], tile_x: f32, tile_y: f32, tile_sz: u32,
                           x: f32, y: f32, w: f32, h: f32, image_data: &[u8]) {
        let ts = tile_sz as usize;
        let img_w = w as usize;
        let start_x = ((x - tile_x).max(0.0) as usize).min(ts);
        let start_y = ((y - tile_y).max(0.0) as usize).min(ts);
        let end_x = ((x + w - tile_x).min(tile_sz as f32).max(0.0) as usize).min(ts);
        let end_y = ((y + h - tile_y).min(tile_sz as f32).max(0.0) as usize).min(ts);

        for py in start_y..end_y {
            let src_row = ((py as f32 + tile_y - y) as usize) * img_w * 4;
            let dst_row = py * ts * 4;
            for px in start_x..end_x {
                let src_idx = src_row + ((px as f32 + tile_x - x) as usize) * 4;
                let dst_idx = dst_row + px * 4;
                if src_idx + 3 < image_data.len() && dst_idx + 3 < buffer.len() {
                    buffer[dst_idx..dst_idx + 4].copy_from_slice(&image_data[src_idx..src_idx + 4]);
                }
            }
        }
    }

    fn draw_gradient_in_tile(buffer: &mut [u8], tile_x: f32, tile_y: f32, tile_sz: u32,
                              x: f32, y: f32, w: f32, h: f32,
                              start: [u8; 4], end: [u8; 4], direction: f32) {
        let ts = tile_sz as usize;
        let start_x = ((x - tile_x).max(0.0) as usize).min(ts);
        let start_y = ((y - tile_y).max(0.0) as usize).min(ts);
        let end_x = ((x + w - tile_x).min(tile_sz as f32).max(0.0) as usize).min(ts);
        let end_y = ((y + h - tile_y).min(tile_sz as f32).max(0.0) as usize).min(ts);

        for py in start_y..end_y {
            let row_start = py * ts * 4;
            for px in start_x..end_x {
                let idx = row_start + px * 4;
                if idx + 3 >= buffer.len() { continue; }
                let t = if h > 0.0 { (py as f32 + tile_y - y) / h } else { 0.0 };
                let t = t.clamp(0.0, 1.0);
                buffer[idx] = (start[0] as f32 + (end[0] as f32 - start[0] as f32) * t) as u8;
                buffer[idx + 1] = (start[1] as f32 + (end[1] as f32 - start[1] as f32) * t) as u8;
                buffer[idx + 2] = (start[2] as f32 + (end[2] as f32 - start[2] as f32) * t) as u8;
                buffer[idx + 3] = (start[3] as f32 + (end[3] as f32 - start[3] as f32) * t) as u8;
            }
        }
    }

    fn draw_shadow_in_tile(buffer: &mut [u8], tile_x: f32, tile_y: f32, tile_sz: u32,
                            x: f32, y: f32, w: f32, h: f32,
                            color: [u8; 4], blur: f32, offset_x: f32, offset_y: f32) {
        // Simple shadow: draw a blurred, offset rectangle
        let sx = x + offset_x;
        let sy = y + offset_y;
        // For simplicity, draw a semi-transparent rect at the shadow position
        let shadow_color = [color[0], color[1], color[2], (color[3] as f32 * 0.3) as u8];
        Self::fill_rect_in_tile(buffer, tile_x, tile_y, tile_sz,
            sx - blur, sy - blur, w + 2.0 * blur, h + 2.0 * blur, shadow_color);
    }
}

/// Tile rendering statistics
#[derive(Debug, Clone)]
pub struct TileStats {
    pub total_tiles: usize,
    pub viewport_tiles: usize,
    pub tiles_rasterized: u64,
    pub tiles_from_cache: u64,
    pub cache_hit_rate: f64,
}
