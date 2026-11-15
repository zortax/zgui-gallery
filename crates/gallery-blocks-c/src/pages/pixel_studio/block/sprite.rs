//! The document: a stack of layers, each holding one cel per frame, and the palette its pixels
//! index into.

use super::rgb::Rgb;

/// The canvas is this many pixels on a side.
pub const SIZE: usize = 32;
/// A pixel no palette colour covers.
pub const CLEAR: u8 = u8::MAX;

/// One layer's pixels in one frame, row by row, as palette indices.
pub type Cel = Vec<u8>;

pub fn empty_cel() -> Cel {
    vec![CLEAR; SIZE * SIZE]
}

/// The index of pixel `(x, y)` in a cel, if it is on the canvas.
pub fn index(x: i32, y: i32) -> Option<usize> {
    let inside = (0..SIZE as i32).contains(&x) && (0..SIZE as i32).contains(&y);
    inside.then(|| y as usize * SIZE + x as usize)
}

#[derive(Clone, PartialEq, Debug)]
pub struct Layer {
    pub id: u32,
    pub name: String,
    pub visible: bool,
    pub locked: bool,
    /// Percent, 0 to 100.
    pub opacity: u8,
    /// One cel per frame, in frame order.
    pub cels: Vec<Cel>,
}

impl Layer {
    pub fn new(id: u32, name: impl Into<String>, frames: usize) -> Self {
        Self {
            id,
            name: name.into(),
            visible: true,
            locked: false,
            opacity: 100,
            cels: vec![empty_cel(); frames],
        }
    }
}

/// What the layer rows show of a layer: everything but its pixels, so a stroke wakes no row.
#[derive(Clone, PartialEq, Debug)]
pub struct LayerInfo {
    pub id: u32,
    pub name: String,
    pub visible: bool,
    pub locked: bool,
    pub opacity: u8,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Sprite {
    /// Bottom of the stack first.
    pub layers: Vec<Layer>,
    /// Each frame's id, in playing order. Ids keep the timeline's columns apart.
    pub frames: Vec<u32>,
    pub palette: Vec<Rgb>,
}

impl Sprite {
    pub fn position(&self, layer: u32) -> Option<usize> {
        self.layers.iter().position(|l| l.id == layer)
    }

    pub fn info(&self) -> Vec<LayerInfo> {
        self.layers
            .iter()
            .map(|l| LayerInfo {
                id: l.id,
                name: l.name.clone(),
                visible: l.visible,
                locked: l.locked,
                opacity: l.opacity,
            })
            .collect()
    }

    /// The palette index on top at a pixel of a frame, through every visible layer.
    pub fn ink_at(&self, frame: usize, at: usize) -> Option<u8> {
        self.layers
            .iter()
            .rev()
            .filter(|l| l.visible && l.opacity > 0)
            .filter_map(|l| l.cels.get(frame).map(|cel| cel[at]))
            .find(|&ink| ink != CLEAR)
    }
}
