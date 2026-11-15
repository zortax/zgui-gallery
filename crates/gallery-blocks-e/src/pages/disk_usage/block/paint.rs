use std::collections::BTreeMap;

use zgui::canvas::{Brush, CanvasScene, ShapeBuilder};
use zgui::elements::kurbo::{self, BezPath, Shape as _};

use super::rect::Rect;
use super::tree::Id;

/// Rectangles gathered into one path per strength, so a canvas pushes a handful of shapes
/// however many cells it draws. Every shape is painted with the canvas's own `color`
/// (`Brush::Inherited`), so the style sheet, and with it the theme, decides the colours.
#[derive(Default)]
pub struct Paint {
    paths: BTreeMap<u8, BezPath>,
}

impl Paint {
    /// Adds a rectangle at `alpha`, rounded by `radius` when it is big enough to show it.
    pub fn add(&mut self, rect: Rect, alpha: f64, radius: f64) {
        if rect.w < 0.5 || rect.h < 0.5 || alpha <= 0.01 {
            return;
        }
        // Twenty steps of strength are more than the eye tells apart.
        let step = (alpha.clamp(0.0, 1.0) * 20.0).round() as u8;
        let path = self.paths.entry(step).or_default();
        let r = kurbo::Rect::new(rect.x, rect.y, rect.x + rect.w, rect.y + rect.h);
        if radius > 0.0 && rect.w > radius * 3.0 && rect.h > radius * 3.0 {
            path.extend(r.to_rounded_rect(radius).path_elements(0.1));
        } else {
            path.extend(r.path_elements(0.1));
        }
    }

    pub fn fill(self, scene: &mut CanvasScene) {
        for (step, path) in self.paths {
            let alpha = f32::from(step) / 20.0;
            scene.push(
                ShapeBuilder::new(path)
                    .fill(Brush::Inherited { alpha })
                    .build(),
            );
        }
    }

    pub fn stroke(self, scene: &mut CanvasScene, width: f64) {
        for (step, path) in self.paths {
            let alpha = f32::from(step) / 20.0;
            scene.push(
                ShapeBuilder::new(path)
                    .stroke(Brush::Inherited { alpha }, width)
                    .build(),
            );
        }
    }
}

/// A steady strength for each file between 0.86 and 1, so neighbours of one colour stay
/// apart and the map has some grain to it.
pub fn grain(id: Id) -> f64 {
    let mut z = u64::from(id).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    z ^= z >> 29;
    0.86 + (z % 1000) as f64 / 1000.0 * 0.14
}
