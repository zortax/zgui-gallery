//! Zoom and rotation. Each sets the mode or the turn, and the reader's zoom-following effect
//! keeps the anchored point of the view where it was.

use zgui::prelude::*;

use super::geometry::{MAX_ZOOM, MIN_ZOOM, Zoom, scale_of, step};
use super::reader::Reader;

impl Reader {
    /// The scale the pages are drawn at, tracked.
    pub fn scale(self) -> f32 {
        self.layout.with(|l| l.scale)
    }

    /// The zoom as the toolbar says it: "125%".
    pub fn percent(self) -> String {
        format!("{:.0}%", self.scale() * 100.0)
    }

    /// Changes the zoom, keeping still the point `at` of the view (in CSS pixels from its
    /// top-left corner), or its middle.
    pub fn set_zoom(self, zoom: Zoom, at: Option<(f32, f32)>) {
        let zoom = match zoom {
            Zoom::Scale(s) => Zoom::Scale(s.clamp(MIN_ZOOM, MAX_ZOOM)),
            fit => fit,
        };
        // The anchor is for the change this causes; a zoom that changes nothing leaves none behind.
        let now = self.layout.get_untracked();
        if (scale_of(zoom, now.turn, now.port) - now.scale).abs() > 1e-4 {
            self.anchor.set_value(at.or_else(|| Some(self.middle())));
        }
        self.zoom.set(zoom);
    }

    /// The middle of the view, which the buttons and the keys zoom about.
    fn middle(self) -> (f32, f32) {
        let (w, h) = self.layout.get_untracked().port;
        (w / 2.0, h / 2.0)
    }

    pub fn zoom_step(self, up: bool) {
        let scale = self.layout.get_untracked().scale;
        self.set_zoom(Zoom::Scale(step(scale, up)), None);
    }

    /// Ctrl and the wheel: a smooth zoom about the pointer, `dy` CSS pixels of wheel at a time.
    pub fn zoom_wheel(self, dy: f32, pointer: (f32, f32)) {
        let Some(port) = self.port.window_bounds() else {
            return;
        };
        let px = self.port.scale();
        let at = (
            pointer.0 - port.origin.x.0 / px,
            pointer.1 - port.origin.y.0 / px,
        );
        let scale = self.layout.get_untracked().scale * (-dy / 300.0).exp();
        self.set_zoom(Zoom::Scale(scale), Some(at));
        self.zoom_flash.update(|n| *n += 1);
    }

    pub fn can_zoom(self, up: bool) -> bool {
        let scale = self.scale();
        if up {
            scale < MAX_ZOOM - 0.001
        } else {
            scale > MIN_ZOOM + 0.001
        }
    }

    /// Turns every page a quarter turn, clockwise or back.
    pub fn rotate(self, clockwise: bool) {
        self.anchor.set_value(Some(self.middle()));
        self.turn.update(|t| {
            *t = if clockwise {
                (*t + 1) % 4
            } else {
                (*t + 3) % 4
            }
        });
    }
}
