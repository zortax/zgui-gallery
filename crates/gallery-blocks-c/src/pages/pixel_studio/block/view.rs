//! Panning and zooming.

use zgui::prelude::*;

use super::camera::Camera;
use super::studio::Studio;

impl Studio {
    fn centre(self) -> (f64, f64) {
        let (w, h) = self.viewport.get_untracked();
        (w / 2.0, h / 2.0)
    }

    /// Zooms one step in or out, keeping the sprite point under `anchor` (the canvas area's
    /// centre if `None`) where it is.
    pub fn zoom_step(self, inward: bool, anchor: Option<(f64, f64)>) {
        let camera = self.camera.get_untracked();
        if let Some(zoom) = camera.step(inward) {
            let anchor = anchor.unwrap_or_else(|| self.centre());
            self.camera.set(camera.zoom_at(zoom, anchor));
        }
    }

    pub fn can_zoom(self, inward: bool) -> bool {
        self.camera.get().step(inward).is_some()
    }

    /// The largest zoom that shows the whole sprite, centred.
    pub fn zoom_to_fit(self) {
        let size = self.viewport.get_untracked();
        if size.0 > 1.0 {
            Studio::put(self.camera, Camera::fit(size));
        }
    }

    /// Fits the sprite the first time the canvas area has a size.
    pub fn fit_once(self) {
        if !self.fitted.get_value() && self.viewport.get_untracked().0 > 1.0 {
            self.fitted.set_value(true);
            self.zoom_to_fit();
        }
    }
}
