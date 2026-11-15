//! Where the sprite is seen from: an offset in screen pixels and a whole-number zoom. The
//! canvas is drawn at its zoomed size and placed with `transform: translate()`, so panning lays
//! nothing out and every sprite pixel lands on whole screen pixels.

use super::raster::Px;
use super::sprite::SIZE;

/// The zooms the wheel and the zoom buttons step through.
pub const ZOOMS: [u32; 9] = [4, 5, 6, 8, 10, 12, 16, 20, 24];

#[derive(Copy, Clone, PartialEq, Debug)]
pub struct Camera {
    pub x: f64,
    pub y: f64,
    pub zoom: u32,
}

impl Camera {
    /// The sprite pixel under a point of the stage, which may be off the canvas.
    pub fn to_pixel(self, (sx, sy): (f64, f64)) -> Px {
        let z = f64::from(self.zoom);
        (
            ((sx - self.x) / z).floor() as i32,
            ((sy - self.y) / z).floor() as i32,
        )
    }

    /// The same view at another zoom, keeping the sprite point under `anchor` where it is.
    pub fn zoom_at(self, zoom: u32, anchor: (f64, f64)) -> Self {
        let ratio = f64::from(zoom) / f64::from(self.zoom);
        Self {
            x: (anchor.0 - (anchor.0 - self.x) * ratio).round(),
            y: (anchor.1 - (anchor.1 - self.y) * ratio).round(),
            zoom,
        }
    }

    /// The largest zoom that shows the whole sprite with a margin, centred in `size`.
    pub fn fit(size: (f64, f64)) -> Self {
        let room = (size.0.min(size.1) - 64.0).max(0.0);
        let zoom = ZOOMS
            .into_iter()
            .rev()
            .find(|&z| f64::from(z) * SIZE as f64 <= room)
            .unwrap_or(ZOOMS[0]);
        let side = f64::from(zoom) * SIZE as f64;
        Self {
            x: ((size.0 - side) / 2.0).round(),
            y: ((size.1 - side) / 2.0).round(),
            zoom,
        }
    }

    /// The next zoom step in or out, if there is one.
    pub fn step(self, inward: bool) -> Option<u32> {
        if inward {
            ZOOMS.into_iter().find(|&z| z > self.zoom)
        } else {
            ZOOMS.into_iter().rev().find(|&z| z < self.zoom)
        }
    }

    pub fn side(self) -> f64 {
        f64::from(self.zoom) * SIZE as f64
    }

    pub fn percent(self) -> String {
        format!("{}%", self.zoom * 100)
    }
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            zoom: 12,
        }
    }
}
