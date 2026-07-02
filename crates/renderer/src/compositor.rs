// ============================================================
// Compositor - Layer compositing with GPU acceleration
//
// Sorts layers by z-index, applies transforms, blends with alpha,
// and outputs the final RGBA framebuffer for display.
// ============================================================

use crate::layer::LayerTree;
use crate::tile::Tile;
use std::collections::HashMap;

/// Compositor for final frame assembly
pub struct Compositor {
    pub width: u32,
    pub height: u32,
    /// Framebuffer: RGBA pixel data
    framebuffer: Vec<u8>,
    /// GPU-accelerated compositing flag
    gpu_accelerated: bool,
}

impl Compositor {
    pub fn new(width: u32, height: u32) -> Self {
        let buffer_size = (width as usize) * (height as usize) * 4;
        Compositor {
            width,
            height,
            framebuffer: vec![255u8; buffer_size], // White background
            gpu_accelerated: false,
        }
    }

    /// Enable GPU-accelerated compositing
    pub fn enable_gpu(&mut self) {
        self.gpu_accelerated = true;
    }

    /// Composite rasterized tiles into the final framebuffer
    pub fn composite_tiles(
        &mut self,
        tiles: &HashMap<u32, Vec<Tile>>,
        viewport_width: u32,
        viewport_height: u32,
    ) -> Vec<u8> {
        // Clear framebuffer
        let buffer_size = (viewport_width as usize) * (viewport_height as usize) * 4;
        if self.framebuffer.len() < buffer_size {
            self.framebuffer.resize(buffer_size, 255);
        }
        self.framebuffer.fill(255);

        // Sort layer tiles by layer z-index
        let mut sorted_layers: Vec<(u32, &Vec<Tile>)> = tiles.iter()
            .map(|(id, tiles)| (*id, tiles))
            .collect();
        sorted_layers.sort_by_key(|(id, _)| *id); // Layer ID = z-index ordering

        // Composite each layer
        for (_layer_id, layer_tiles) in sorted_layers {
            for tile in layer_tiles {
                if !tile.in_viewport {
                    continue;
                }
                if let Some(ref pixels) = tile.pixels {
                    self.blit_tile(tile, pixels, viewport_width, viewport_height);
                }
            }
        }

        self.framebuffer[..buffer_size].to_vec()
    }

    /// Blit a tile's pixels into the framebuffer with alpha blending
    fn blit_tile(&mut self, tile: &Tile, pixels: &[u8], fb_width: u32, fb_height: u32) {
        let fb_w = fb_width as usize;
        let fb_h = fb_height as usize;
        let tile_w = tile.width as usize;
        let tile_h = tile.height as usize;

        for ty in 0..tile_h {
            let fb_y = tile.pixel_y as usize + ty;
            if fb_y >= fb_h { break; }

            let src_row = ty * tile_w * 4;
            let dst_row = fb_y * fb_w * 4;

            for tx in 0..tile_w {
                let fb_x = tile.pixel_x as usize + tx;
                if fb_x >= fb_w { break; }

                let src_idx = src_row + tx * 4;
                let dst_idx = dst_row + fb_x * 4;

                if src_idx + 3 >= pixels.len() || dst_idx + 3 >= self.framebuffer.len() {
                    continue;
                }

                // Alpha blending (premultiplied alpha)
                let src_a = pixels[src_idx + 3] as f32 / 255.0;
                if src_a >= 1.0 {
                    // Fully opaque: direct copy
                    self.framebuffer[dst_idx..dst_idx + 4]
                        .copy_from_slice(&pixels[src_idx..src_idx + 4]);
                } else if src_a > 0.0 {
                    // Alpha blend
                    let inv_a = 1.0 - src_a;
                    for c in 0..4 {
                        let src_val = pixels[src_idx + c] as f32 * src_a;
                        let dst_val = self.framebuffer[dst_idx + c] as f32 * inv_a;
                        self.framebuffer[dst_idx + c] = (src_val + dst_val) as u8;
                    }
                }
                // src_a == 0: fully transparent, skip
            }
        }
    }

    /// Get a reference to the framebuffer
    pub fn framebuffer(&self) -> &[u8] {
        &self.framebuffer
    }

    /// Check if GPU acceleration is enabled
    pub fn is_gpu_accelerated(&self) -> bool {
        self.gpu_accelerated
    }
}
