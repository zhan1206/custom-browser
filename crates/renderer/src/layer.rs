// Layer Management - Composite layer system

use crate::paint::{PaintList, PaintCommand};

#[derive(Debug, Clone)]
pub struct Layer {
    pub id: u32,
    pub x: f32, pub y: f32,
    pub width: f32, pub height: f32,
    pub z_index: i32,
    pub opacity: f32,
    pub paint_list: PaintList,
    pub dirty: bool,
}

impl Layer {
    pub fn new(id: u32, width: f32, height: f32) -> Self {
        Layer { id, x: 0.0, y: 0.0, width, height, z_index: 0, opacity: 1.0, paint_list: PaintList::new(), dirty: true }
    }
}

pub struct LayerTree {
    pub layers: Vec<Layer>,
    next_id: u32,
}

impl LayerTree {
    pub fn new() -> Self {
        LayerTree { layers: vec![Layer::new(0, 1920.0, 1080.0)], next_id: 1 }
    }

    pub fn add_layer(&mut self, width: f32, height: f32) -> u32 {
        let id = self.next_id; self.next_id += 1;
        self.layers.push(Layer::new(id, width, height));
        id
    }

    pub fn get_layer_mut(&mut self, id: u32) -> Option<&mut Layer> {
        self.layers.iter_mut().find(|l| l.id == id)
    }

    pub fn get_layer(&self, id: u32) -> Option<&Layer> {
        self.layers.iter().find(|l| l.id == id)
    }

    pub fn build(&mut self) {
        for layer in self.layers.iter_mut() {
            if !layer.dirty { layer.dirty = false; }
        }
    }

    pub fn layer_count(&self) -> usize { self.layers.len() }
}

impl Default for LayerTree {
    fn default() -> Self { Self::new() }
}
