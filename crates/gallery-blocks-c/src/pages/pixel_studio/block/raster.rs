//! Pixel geometry: lines, brush footprints, rectangles and flood fill.

use super::sprite::{Cel, SIZE, index};

pub type Px = (i32, i32);

/// A rectangle of whole pixels.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct PxRect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl PxRect {
    /// The rectangle with `a` and `b` as opposite corners, both inside it.
    pub fn spanning(a: Px, b: Px) -> Self {
        let (x0, x1) = (a.0.min(b.0), a.0.max(b.0));
        let (y0, y1) = (a.1.min(b.1), a.1.max(b.1));
        Self {
            x: x0,
            y: y0,
            w: x1 - x0 + 1,
            h: y1 - y0 + 1,
        }
    }

    pub fn whole() -> Self {
        Self {
            x: 0,
            y: 0,
            w: SIZE as i32,
            h: SIZE as i32,
        }
    }

    pub fn contains(self, (x, y): Px) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }

    pub fn moved(self, dx: i32, dy: i32) -> Self {
        Self {
            x: self.x + dx,
            y: self.y + dy,
            ..self
        }
    }

    /// The part of it on the canvas.
    pub fn clipped(self) -> Option<Self> {
        let x0 = self.x.max(0);
        let y0 = self.y.max(0);
        let x1 = (self.x + self.w).min(SIZE as i32);
        let y1 = (self.y + self.h).min(SIZE as i32);
        (x1 > x0 && y1 > y0).then_some(Self {
            x: x0,
            y: y0,
            w: x1 - x0,
            h: y1 - y0,
        })
    }

    pub fn pixels(self) -> impl Iterator<Item = Px> {
        (self.y..self.y + self.h).flat_map(move |y| (self.x..self.x + self.w).map(move |x| (x, y)))
    }
}

/// Bresenham's line from `a` to `b`, both ends included: every step moves one pixel, so a
/// stroke drawn through it has no gaps however fast the pointer went.
pub fn line(a: Px, b: Px) -> Vec<Px> {
    let (dx, dy) = ((b.0 - a.0).abs(), -(b.1 - a.1).abs());
    let (sx, sy) = ((b.0 - a.0).signum(), (b.1 - a.1).signum());
    let (mut x, mut y) = a;
    let mut err = dx + dy;
    let mut out = Vec::with_capacity((dx - dy + 1) as usize);
    loop {
        out.push((x, y));
        if (x, y) == b {
            return out;
        }
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x += sx;
        }
        if e2 <= dx {
            err += dx;
            y += sy;
        }
    }
}

/// The outline of the rectangle with `a` and `b` as corners.
pub fn rectangle(a: Px, b: Px) -> Vec<Px> {
    let r = PxRect::spanning(a, b);
    r.pixels()
        .filter(|&(x, y)| x == r.x || y == r.y || x == r.x + r.w - 1 || y == r.y + r.h - 1)
        .collect()
}

/// `b` moved so the line from `a` runs level, upright or at 45°, for Shift.
pub fn snap_line(a: Px, b: Px) -> Px {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let (ax, ay) = (dx.abs(), dy.abs());
    if ax > 2 * ay {
        (b.0, a.1)
    } else if ay > 2 * ax {
        (a.0, b.1)
    } else {
        let d = ax.max(ay);
        (a.0 + d * dx.signum(), a.1 + d * dy.signum())
    }
}

/// `b` moved so the rectangle from `a` is square, for Shift.
pub fn snap_square(a: Px, b: Px) -> Px {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let d = dx.abs().max(dy.abs());
    (a.0 + d * dx.signum(), a.1 + d * dy.signum())
}

/// The square a brush of `size` covers when centred on `at`. Even sizes lean right and down.
pub fn footprint(at: Px, size: u8) -> impl Iterator<Item = Px> {
    let size = i32::from(size.max(1));
    let from = -(size - 1) / 2;
    (from..from + size)
        .flat_map(move |dy| (from..from + size).map(move |dx| (at.0 + dx, at.1 + dy)))
}

/// The pixel across the canvas's vertical centre line.
pub fn mirrored((x, y): Px) -> Px {
    (SIZE as i32 - 1 - x, y)
}

/// Every pixel joined to `start` through its four neighbours by the same palette index,
/// staying inside `within`.
pub fn flood(cel: &Cel, start: Px, within: PxRect) -> Vec<usize> {
    let Some(first) = index(start.0, start.1).filter(|_| within.contains(start)) else {
        return Vec::new();
    };
    let target = cel[first];
    let mut seen = vec![false; cel.len()];
    let mut stack = vec![start];
    let mut out = Vec::new();
    seen[first] = true;
    while let Some((x, y)) = stack.pop() {
        out.push(y as usize * SIZE + x as usize);
        for next in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
            if let Some(at) = index(next.0, next.1)
                && within.contains(next)
                && !seen[at]
                && cel[at] == target
            {
                seen[at] = true;
                stack.push(next);
            }
        }
    }
    out
}
