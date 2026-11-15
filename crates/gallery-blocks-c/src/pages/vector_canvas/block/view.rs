//! Panning and zooming.

use zgui::prelude::*;

use super::camera::Camera;
use super::studio::Studio;

/// The zoom steps Ctrl+= and Ctrl+− walk through.
const STEPS: [f64; 14] = [
    0.1, 0.125, 0.25, 0.333, 0.5, 0.75, 1.0, 1.5, 2.0, 3.0, 4.0, 6.0, 8.0, 16.0,
];

impl Studio {
    fn centre(self) -> (f64, f64) {
        let (w, h) = self.viewport.get_untracked();
        (w / 2.0, h / 2.0)
    }

    /// Zooms to `zoom`, keeping the point under `anchor` (the viewport's centre if `None`) still.
    pub fn zoom_to(self, zoom: f64, anchor: Option<(f64, f64)>) {
        let anchor = anchor.unwrap_or_else(|| self.centre());
        self.camera.update(|c| *c = c.zoom_at(zoom, anchor));
    }

    /// The next step in or out from the current zoom.
    pub fn zoom_step(self, inward: bool) {
        let now = self.camera.get_untracked().zoom;
        let next = if inward {
            STEPS.into_iter().find(|&s| s > now * 1.001)
        } else {
            STEPS.into_iter().rev().find(|&s| s < now / 1.001)
        };
        if let Some(zoom) = next {
            self.zoom_to(zoom, None);
        }
    }

    pub fn pan_by(self, dx: f64, dy: f64) {
        self.camera.update(|c| {
            c.x += dx;
            c.y += dy;
        });
    }

    /// Shows the whole page.
    pub fn zoom_to_fit(self) {
        let size = self.viewport.get_untracked();
        if let Some(content) = self.content_bounds()
            && size.0 > 1.0
        {
            self.camera.set(Camera::fit(content, size, 1.0));
        }
    }

    /// Shows the selection, or the whole page when nothing is selected.
    pub fn zoom_to_selection(self) {
        let size = self.viewport.get_untracked();
        match self.selection_bounds_untracked() {
            Some(bounds) if size.0 > 1.0 => self.camera.set(Camera::fit(bounds, size, 4.0)),
            _ => self.zoom_to_fit(),
        }
    }

    /// Fits the page the first time the canvas has a size.
    pub fn fit_once(self) {
        if !self.fitted.get_value() && self.viewport.get_untracked().0 > 1.0 {
            self.fitted.set_value(true);
            self.zoom_to_fit();
        }
    }
}
