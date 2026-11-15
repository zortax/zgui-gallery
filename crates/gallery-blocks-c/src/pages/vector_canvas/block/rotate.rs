//! Turning the selection from the knob above it.

use super::shape::Shape;
use super::studio::Studio;
use super::targets::subject;
use super::tree;

pub struct Rotate {
    base: Vec<Shape>,
    roots: Vec<u32>,
    pivot: (f64, f64),
    from: f64,
    /// The rotation shown before the drag, which Shift rounds from.
    was: f64,
}

impl Rotate {
    pub fn begin(studio: Studio, world: (f64, f64)) -> Option<Self> {
        let (base, roots, start) = subject(studio)?;
        let pivot = start.centre();
        let was = match roots.as_slice() {
            [id] => tree::find(&base, *id).map_or(0.0, |s| s.rotation),
            _ => 0.0,
        };
        Some(Self {
            base,
            roots,
            pivot,
            from: angle(pivot, world),
            was,
        })
    }

    /// Turns by how far the pointer has swept around the centre; Shift turns in 15° steps.
    pub fn update(&self, studio: Studio, world: (f64, f64), steps: bool) {
        let mut by = angle(self.pivot, world) - self.from;
        if steps {
            by = ((self.was + by) / 15.0).round() * 15.0 - self.was;
        }
        studio.rotate_from(&self.base, &self.roots, self.pivot, by);
    }
}

fn angle(pivot: (f64, f64), at: (f64, f64)) -> f64 {
    (at.1 - pivot.1).atan2(at.0 - pivot.0).to_degrees()
}
