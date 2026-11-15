//! Changing pixels: the pencil and eraser, lines, rectangles, the fill bucket and the
//! eyedropper. Every change goes to the active layer's cel in the current frame, and only
//! inside the selection while there is one.

use std::time::Duration;

use zgui::prelude::*;

use super::raster::{self, Px, PxRect};
use super::sprite::{LayerInfo, index};
use super::studio::{Pending, Studio};

/// Which shape a drag draws.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Shape {
    Line,
    Rectangle,
}

impl Studio {
    /// Why the active layer cannot take a stroke, if it cannot.
    pub fn blocked(self) -> Option<String> {
        let info = self.active_info_untracked()?;
        if !info.visible {
            Some(format!("“{}” is hidden", info.name))
        } else if info.locked {
            Some(format!("“{}” is locked", info.name))
        } else {
            None
        }
    }

    /// Says why a press did nothing, over the canvas, for a moment.
    pub fn notify(self, text: String) {
        Studio::put(self.notice, text);
        self.notice_shown.set(true);
        let Some(timers) = self.timers.with_value(Clone::clone) else {
            return;
        };
        let shown = self.notice_shown;
        let handle = timers.set_timeout(Duration::from_millis(1600), move || shown.set(false));
        self.notice_timer.set_value(Some(handle));
    }

    /// The colour a button paints with: the primary for the left, the secondary for the right.
    pub fn ink(self, secondary: bool) -> u8 {
        if secondary {
            self.secondary.get_untracked()
        } else {
            self.primary.get_untracked()
        }
    }

    /// Every pixel a brush pressed at `at` covers, mirrored too when mirroring is on.
    fn brush_pixels(self, at: Px, into: &mut Vec<Px>) {
        let size = self.brush.get_untracked();
        let mirror = self.mirror.get_untracked();
        for px in raster::footprint(at, size) {
            into.push(px);
            if mirror {
                into.push(raster::mirrored(px));
            }
        }
    }

    /// The cel indices a brush dragged along `path` covers, inside the selection.
    fn covered(self, path: &[Px]) -> Vec<usize> {
        let mut pixels = Vec::new();
        for &at in path {
            self.brush_pixels(at, &mut pixels);
        }
        let within = self.selection.get_untracked().unwrap_or_else(PxRect::whole);
        let mut out: Vec<usize> = pixels
            .into_iter()
            .filter(|&px| within.contains(px))
            .filter_map(|(x, y)| index(x, y))
            .collect();
        out.sort_unstable();
        out.dedup();
        out
    }

    /// Writes `ink` at `pixels` of the active cel. The sprite is only written when a pixel
    /// actually changes, so going over painted pixels wakes nothing.
    pub(super) fn write(self, pixels: &[usize], ink: u8) {
        let (Some(layer), frame) = (self.active_position(), self.frame.get_untracked()) else {
            return;
        };
        let changes = self.sprite.with_untracked(|s| {
            let cel = &s.layers[layer].cels[frame];
            pixels.iter().any(|&at| cel[at] != ink)
        });
        if changes {
            self.sprite.update(|s| {
                let cel = &mut s.layers[layer].cels[frame];
                for &at in pixels {
                    cel[at] = ink;
                }
            });
        }
    }

    /// Paints the brush at every point of `path`, with one write for the lot.
    pub fn stroke(self, path: &[Px], ink: u8) {
        let pixels = self.covered(path);
        self.write(&pixels, ink);
    }

    /// Shows the line or rectangle from `from` to `to` without painting it yet.
    pub fn preview_shape(self, shape: Shape, from: Px, to: Px, snap: bool, ink: u8) {
        let path = match shape {
            Shape::Line => raster::line(
                from,
                if snap {
                    raster::snap_line(from, to)
                } else {
                    to
                },
            ),
            Shape::Rectangle => raster::rectangle(
                from,
                if snap {
                    raster::snap_square(from, to)
                } else {
                    to
                },
            ),
        };
        let pending = Pending {
            pixels: self.covered(&path),
            ink,
        };
        Studio::put(self.pending, Some(pending));
    }

    /// Paints the shape being dragged out.
    pub fn place_pending(self) {
        if let Some(pending) = self.pending.get_untracked() {
            self.pending.set(None);
            self.write(&pending.pixels, pending.ink);
        }
    }

    /// Fills the area of one colour that touches `at`, through its four neighbours.
    pub fn fill(self, at: Px, ink: u8) {
        let (Some(layer), frame) = (self.active_position(), self.frame.get_untracked()) else {
            return;
        };
        let within = self.selection.get_untracked().unwrap_or_else(PxRect::whole);
        let area = self
            .sprite
            .with_untracked(|s| raster::flood(&s.layers[layer].cels[frame], at, within));
        self.write(&area, ink);
    }

    /// Makes the colour on top at `at` the primary or the secondary colour.
    pub fn pick(self, at: Px, secondary: bool) {
        let Some(i) = index(at.0, at.1) else { return };
        let frame = self.frame.get_untracked();
        if let Some(ink) = self.sprite.with_untracked(|s| s.ink_at(frame, i)) {
            Studio::put(
                if secondary {
                    self.secondary
                } else {
                    self.primary
                },
                ink,
            );
        }
    }

    pub(super) fn active_position(self) -> Option<usize> {
        let id = self.layer.get_untracked();
        self.sprite.with_untracked(|s| s.position(id))
    }

    pub(super) fn active_info_untracked(self) -> Option<LayerInfo> {
        let id = self.layer.get_untracked();
        self.layers
            .with_untracked(|l| l.iter().find(|l| l.id == id).cloned())
    }
}
