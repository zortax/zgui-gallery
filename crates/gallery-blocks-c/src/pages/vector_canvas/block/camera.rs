//! Where the page is seen from: a pan offset in screen pixels and a zoom. The world layer is
//! drawn with `transform: translate(x, y) scale(zoom)`, so panning and zooming never lay
//! anything out again.

use super::geometry::Rect;

#[derive(Copy, Clone, PartialEq, Debug)]
pub struct Camera {
    pub x: f64,
    pub y: f64,
    pub zoom: f64,
}

impl Camera {
    pub const MIN: f64 = 0.05;
    pub const MAX: f64 = 16.0;

    /// A point of the viewport, in CSS pixels from its corner, as a point of the page.
    pub fn to_world(self, (sx, sy): (f64, f64)) -> (f64, f64) {
        ((sx - self.x) / self.zoom, (sy - self.y) / self.zoom)
    }

    pub fn to_screen(self, (wx, wy): (f64, f64)) -> (f64, f64) {
        (wx * self.zoom + self.x, wy * self.zoom + self.y)
    }

    pub fn screen_rect(self, rect: Rect) -> Rect {
        let (x, y) = self.to_screen((rect.x, rect.y));
        Rect::new(x, y, rect.w * self.zoom, rect.h * self.zoom)
    }

    /// The same view at another zoom, keeping the page point under `anchor` where it is.
    pub fn zoom_at(self, zoom: f64, anchor: (f64, f64)) -> Self {
        let zoom = zoom.clamp(Self::MIN, Self::MAX);
        let world = self.to_world(anchor);
        Self {
            x: anchor.0 - world.0 * zoom,
            y: anchor.1 - world.1 * zoom,
            zoom,
        }
    }

    /// The view that shows all of `content` in a viewport of `size`, with a margin around it,
    /// never closer than `max_zoom`.
    pub fn fit(content: Rect, size: (f64, f64), max_zoom: f64) -> Self {
        const MARGIN: f64 = 40.0;
        let zoom = ((size.0 - 2.0 * MARGIN) / content.w.max(1.0))
            .min((size.1 - 2.0 * MARGIN) / content.h.max(1.0))
            .clamp(Self::MIN, max_zoom);
        let (cx, cy) = content.centre();
        Self {
            x: size.0 / 2.0 - cx * zoom,
            y: size.1 / 2.0 - cy * zoom,
            zoom,
        }
    }

    pub fn transform(self) -> String {
        format!(
            "translate({:.2}px, {:.2}px) scale({:.5})",
            self.x, self.y, self.zoom
        )
    }

    pub fn percent(self) -> String {
        format!("{:.0}%", self.zoom * 100.0)
    }
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            zoom: 1.0,
        }
    }
}
