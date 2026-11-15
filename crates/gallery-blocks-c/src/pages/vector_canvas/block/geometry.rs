//! Rectangles and rotations in world units: the arithmetic behind selection, snapping and
//! resizing. World units are the document's own pixels, whatever the zoom.

/// An axis-aligned box in world units.
#[derive(Copy, Clone, PartialEq, Debug, Default)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl Rect {
    pub const fn new(x: f64, y: f64, w: f64, h: f64) -> Self {
        Self { x, y, w, h }
    }

    /// The box two corners span, in either order.
    pub fn spanning(a: (f64, f64), b: (f64, f64)) -> Self {
        Self {
            x: a.0.min(b.0),
            y: a.1.min(b.1),
            w: (a.0 - b.0).abs(),
            h: (a.1 - b.1).abs(),
        }
    }

    pub fn right(self) -> f64 {
        self.x + self.w
    }

    pub fn bottom(self) -> f64 {
        self.y + self.h
    }

    pub fn centre(self) -> (f64, f64) {
        (self.x + self.w / 2.0, self.y + self.h / 2.0)
    }

    /// The left edge, the centre and the right edge.
    pub fn xs(self) -> [f64; 3] {
        [self.x, self.x + self.w / 2.0, self.right()]
    }

    /// The top edge, the middle and the bottom edge.
    pub fn ys(self) -> [f64; 3] {
        [self.y, self.y + self.h / 2.0, self.bottom()]
    }

    pub fn offset(self, dx: f64, dy: f64) -> Self {
        Self {
            x: self.x + dx,
            y: self.y + dy,
            ..self
        }
    }

    pub fn union(self, other: Self) -> Self {
        let x = self.x.min(other.x);
        let y = self.y.min(other.y);
        Self {
            x,
            y,
            w: self.right().max(other.right()) - x,
            h: self.bottom().max(other.bottom()) - y,
        }
    }

    pub fn intersects(self, other: Self) -> bool {
        self.x < other.right()
            && other.x < self.right()
            && self.y < other.bottom()
            && other.y < self.bottom()
    }

    /// The bounding box of the rectangle turned by `degrees` about its centre.
    pub fn rotated_bounds(self, degrees: f64) -> Self {
        if degrees.rem_euclid(360.0).abs() < 1e-6 {
            return self;
        }
        let (sin, cos) = degrees.to_radians().sin_cos();
        let w = self.w * cos.abs() + self.h * sin.abs();
        let h = self.w * sin.abs() + self.h * cos.abs();
        let (cx, cy) = self.centre();
        Self::new(cx - w / 2.0, cy - h / 2.0, w, h)
    }

    /// Where a point of `from` lands when `from` is stretched onto `to`.
    pub fn map_point(from: Self, to: Self, (px, py): (f64, f64)) -> (f64, f64) {
        let sx = if from.w.abs() < 1e-9 {
            1.0
        } else {
            to.w / from.w
        };
        let sy = if from.h.abs() < 1e-9 {
            1.0
        } else {
            to.h / from.h
        };
        (to.x + (px - from.x) * sx, to.y + (py - from.y) * sy)
    }

    /// This rectangle carried along when `from` is stretched onto `to`.
    pub fn mapped(self, from: Self, to: Self) -> Self {
        let a = Self::map_point(from, to, (self.x, self.y));
        let b = Self::map_point(from, to, (self.right(), self.bottom()));
        Self::spanning(a, b)
    }

    pub fn contains(self, (px, py): (f64, f64)) -> bool {
        px >= self.x && px <= self.right() && py >= self.y && py <= self.bottom()
    }
}

/// `point` turned by `degrees` about `pivot`.
pub fn rotate_about((px, py): (f64, f64), (cx, cy): (f64, f64), degrees: f64) -> (f64, f64) {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let (dx, dy) = (px - cx, py - cy);
    (cx + dx * cos - dy * sin, cy + dx * sin + dy * cos)
}

/// An angle in `-180..180`, the way an inspector shows one.
pub fn normalise_degrees(degrees: f64) -> f64 {
    let d = (degrees + 180.0).rem_euclid(360.0) - 180.0;
    if (d + 180.0).abs() < 1e-9 { 180.0 } else { d }
}
