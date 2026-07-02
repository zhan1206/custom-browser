// ============================================================
// Layer Management - Composite Layer System
//
// Layers are created for:
// - 3D transforms (translateZ, rotate3d)
// - CSS animations on transform/opacity
// - Video/Canvas elements
// - will-change: transform/opacity
// - Overflow scroll elements
// ============================================================

use crate::paint::{PaintList, PaintCommand};
use std::collections::HashMap;

/// Reason a layer was promoted to composite
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayerPromotionReason {
    /// 3D CSS transform
    ThreeDTransform,
    /// CSS animation on transform/opacity
    Animation,
    /// Video or Canvas element
    VideoOrCanvas,
    /// will-change hint
    WillChange,
    /// Overflow scroll
    Scrollable,
    /// Explicit promotion request
    Explicit,
}

/// A composite layer - independent rendering surface
#[derive(Debug, Clone)]
pub struct Layer {
    pub id: u32,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    /// Z-ordering index
    pub z_index: i32,
    /// Opacity (0.0 - 1.0)
    pub opacity: f32,
    /// CSS transform matrix (4x4, column-major)
    pub transform: [f32; 16],
    /// Whether this layer was promoted for GPU acceleration
    pub is_composited: bool,
    /// Reason for layer promotion
    pub promotion_reason: Option<LayerPromotionReason>,
    /// Paint commands for this layer
    pub paint_list: PaintList,
    /// Child layers
    pub children: Vec<Layer>,
    /// Whether this layer needs re-rasterization
    pub dirty: bool,
    /// Whether the layer contents have changed
    pub needs_compositing: bool,
    /// Associated DOM element ID
    pub element_id: Option<u64>,
    /// Backing store (rasterized pixel data)
    pub backing_store: Option<Vec<u8>>,
}

impl Layer {
    pub fn new(id: u32, width: f32, height: f32) -> Self {
        Layer {
            id,
            x: 0.0,
            y: 0.0,
            width,
            height,
            z_index: 0,
            opacity: 1.0,
            transform: [
                1.0, 0.0, 0.0, 0.0,
                0.0, 1.0, 0.0, 0.0,
                0.0, 0.0, 1.0, 0.0,
                0.0, 0.0, 0.0, 1.0,
            ],
            is_composited: false,
            promotion_reason: None,
            paint_list: PaintList::new(),
            children: Vec::new(),
            dirty: true,
            needs_compositing: true,
            element_id: None,
            backing_store: None,
        }
    }

    /// Check if this layer should be composited
    pub fn should_composite(&self) -> bool {
        self.is_composited || matches!(
            self.promotion_reason,
            Some(LayerPromotionReason::ThreeDTransform)
            | Some(LayerPromotionReason::Animation)
            | Some(LayerPromotionReason::VideoOrCanvas)
        )
    }

    /// Get total layer count including children
    pub fn total_layer_count(&self) -> usize {
        1 + self.children.iter().map(|c| c.total_layer_count()).sum::<usize>()
    }

    /// Estimate memory usage of this layer
    pub fn memory_estimate(&self) -> usize {
        let base = (self.width as usize) * (self.height as usize) * 4;
        let backing = self.backing_store.as_ref().map(|b| b.len()).unwrap_or(0);
        let children: usize = self.children.iter().map(|c| c.memory_estimate()).sum();
        base + backing + children
    }
}

/// Layer tree - manages all composite layers
pub struct LayerTree {
    pub layers: Vec<Layer>,
    pub root_layer_id: u32,
    next_layer_id: u32,
    /// Element ID -> Layer ID mapping
    element_layer_map: HashMap<u64, u32>,
    /// Total layer count (for memory monitoring)
    total_layers_ever_created: u64,
}

impl LayerTree {
    pub fn new() -> Self {
        let root = Layer::new(0, 1920.0, 1080.0);
        LayerTree {
            layers: vec![root],
            root_layer_id: 0,
            next_layer_id: 1,
            element_layer_map: HashMap::new(),
            total_layers_ever_created: 1,
        }
    }

    /// Build the layer tree from the layout tree
    /// This analyzes the render tree and decides which elements
    /// should be promoted to their own composite layers.
    pub fn build(&mut self) {
        // Reset dirty flags
        for layer in self.layers.iter_mut() {
            if !layer.dirty {
                layer.needs_compositing = false;
            }
        }
    }

    /// Promote an element to its own composite layer
    pub fn promote_element(&mut self, element_id: u64, reason: LayerPromotionReason) -> u32 {
        // Check if already promoted
        if let Some(&layer_id) = self.element_layer_map.get(&element_id) {
            if let Some(layer) = self.layers.iter_mut().find(|l| l.id == layer_id) {
                layer.promotion_reason = Some(reason);
                layer.is_composited = true;
                layer.dirty = true;
                return layer_id;
            }
        }

        // Create new composite layer
        let layer_id = self.next_layer_id;
        self.next_layer_id += 1;
        self.total_layers_ever_created += 1;

        let mut layer = Layer::new(layer_id, 0.0, 0.0);
        layer.element_id = Some(element_id);
        layer.promotion_reason = Some(reason);
        layer.is_composited = true;
        layer.dirty = true;

        self.element_layer_map.insert(element_id, layer_id);
        self.layers.push(layer);
        layer_id
    }

    /// Demote a layer (merge back into parent)
    pub fn demote_layer(&mut self, layer_id: u32) {
        if let Some(pos) = self.layers.iter().position(|l| l.id == layer_id) {
            if let Some(element_id) = self.layers[pos].element_id {
                self.element_layer_map.remove(&element_id);
            }
            self.layers.remove(pos);
        }
    }

    /// Get a layer by ID
    pub fn get_layer(&self, layer_id: u32) -> Option<&Layer> {
        self.layers.iter().find(|l| l.id == layer_id)
    }

    /// Get a mutable reference to a layer
    pub fn get_layer_mut(&mut self, layer_id: u32) -> Option<&mut Layer> {
        self.layers.iter_mut().find(|l| l.id == layer_id)
    }

    /// Get all layers sorted by z-index for compositing
    pub fn get_sorted_layers(&self) -> Vec<&Layer> {
        let mut sorted: Vec<&Layer> = self.layers.iter().collect();
        sorted.sort_by_key(|l| l.z_index);
        sorted
    }

    /// Get the total number of layers
    pub fn layer_count(&self) -> usize {
        self.layers.len()
    }

    /// Get total memory estimate for all layers
    pub fn total_memory_estimate(&self) -> usize {
        self.layers.iter().map(|l| l.memory_estimate()).sum()
    }

    /// Get layer statistics for DevTools
    pub fn layer_stats(&self) -> LayerStats {
        let composited = self.layers.iter().filter(|l| l.is_composited).count();
        LayerStats {
            total_layers: self.layers.len(),
            composited_layers: composited,
            non_composited_layers: self.layers.len() - composited,
            total_memory: self.total_memory_estimate(),
            layers_ever_created: self.total_layers_ever_created,
        }
    }
}

/// Layer statistics for DevTools
#[derive(Debug, Clone)]
pub struct LayerStats {
    pub total_layers: usize,
    pub composited_layers: usize,
    pub non_composited_layers: usize,
    pub total_memory: usize,
    pub layers_ever_created: u64,
}

impl Default for LayerTree {
    fn default() -> Self {
        Self::new()
    }
}
