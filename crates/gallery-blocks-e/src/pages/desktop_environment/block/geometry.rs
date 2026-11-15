//! Rectangles in the desktop's coordinates: resizing by an edge, and spreading windows into the
//! overview's grid.

/// A rectangle in CSS pixels, from the desktop area's top-left corner.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    /// The rectangle between two corners, in either order: a rubber band.
    pub fn spanning(a: (f32, f32), b: (f32, f32)) -> Self {
        Self::new(
            a.0.min(b.0),
            a.1.min(b.1),
            (a.0 - b.0).abs(),
            (a.1 - b.1).abs(),
        )
    }

    pub fn intersects(self, other: Rect) -> bool {
        self.x < other.x + other.w
            && other.x < self.x + self.w
            && self.y < other.y + other.h
            && other.y < self.y + self.h
    }
}

/// An edge or a corner a window is resized by.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Edge {
    N,
    S,
    E,
    W,
    NE,
    NW,
    SE,
    SW,
}

impl Edge {
    pub const ALL: [Edge; 8] = [
        Edge::N,
        Edge::S,
        Edge::E,
        Edge::W,
        Edge::NE,
        Edge::NW,
        Edge::SE,
        Edge::SW,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Edge::N => "n",
            Edge::S => "s",
            Edge::E => "e",
            Edge::W => "w",
            Edge::NE => "ne",
            Edge::NW => "nw",
            Edge::SE => "se",
            Edge::SW => "sw",
        }
    }

    fn moves(self) -> (bool, bool, bool, bool) {
        // (left, top, right, bottom)
        match self {
            Edge::N => (false, true, false, false),
            Edge::S => (false, false, false, true),
            Edge::E => (false, false, true, false),
            Edge::W => (true, false, false, false),
            Edge::NE => (false, true, true, false),
            Edge::NW => (true, true, false, false),
            Edge::SE => (false, false, true, true),
            Edge::SW => (true, false, false, true),
        }
    }
}

/// `start` with `edge` dragged by `(dx, dy)`, never smaller than `min` and never with its top
/// above the desktop, where the title bar could not be reached again.
pub fn resize(start: Rect, edge: Edge, dx: f32, dy: f32, min: (f32, f32)) -> Rect {
    let (left, top, right, bottom) = edge.moves();
    let mut r = start;
    if right {
        r.w = (start.w + dx).max(min.0);
    }
    if bottom {
        r.h = (start.h + dy).max(min.1);
    }
    if left {
        let w = (start.w - dx).max(min.0);
        r.x = start.x + start.w - w;
        r.w = w;
    }
    if top {
        let y = (start.y + dy).max(0.0);
        let h = (start.y + start.h - y).max(min.1);
        r.y = start.y + start.h - h;
        r.h = h;
    }
    r
}

/// Where a window goes in the overview: its top-left corner and its scale.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Slot {
    pub x: f32,
    pub y: f32,
    pub scale: f32,
}

/// Spreads windows of the given sizes over `area` in rows, as large as they can be without
/// overlapping and never larger than they are, each with `below` pixels kept under it for its
/// name. Each row is centred, and so is the grid.
pub fn spread(sizes: &[(f32, f32)], area: Rect, gap: f32, below: f32) -> Vec<Slot> {
    let n = sizes.len();
    if n == 0 {
        return Vec::new();
    }
    // Try every column count and keep the one whose smallest window is largest.
    let (mut best, mut best_cols) = (0.0f32, 1);
    for cols in 1..=n {
        let rows = n.div_ceil(cols);
        let cell_w = (area.w - gap * (cols - 1) as f32) / cols as f32;
        let cell_h = (area.h - gap * (rows - 1) as f32) / rows as f32 - below;
        let smallest = sizes
            .iter()
            .map(|&(w, h)| (cell_w / w).min(cell_h / h).min(1.0))
            .fold(f32::INFINITY, f32::min);
        if smallest > best {
            best = smallest;
            best_cols = cols;
        }
    }
    let cols = best_cols;
    let rows = n.div_ceil(cols);
    let cell_w = (area.w - gap * (cols - 1) as f32) / cols as f32;
    let cell_h = (area.h - gap * (rows - 1) as f32) / rows as f32 - below;
    let grid_h = rows as f32 * (cell_h + below) + gap * (rows - 1) as f32;
    let top = area.y + (area.h - grid_h) / 2.0;
    sizes
        .iter()
        .enumerate()
        .map(|(i, &(w, h))| {
            let (row, col) = (i / cols, i % cols);
            let in_row = (n - row * cols).min(cols);
            let row_w = in_row as f32 * cell_w + gap * (in_row - 1) as f32;
            let left = area.x + (area.w - row_w) / 2.0;
            let scale = (cell_w / w).min(cell_h / h).min(1.0);
            let cx = left + col as f32 * (cell_w + gap) + cell_w / 2.0;
            let cy = top + row as f32 * (cell_h + below + gap) + cell_h / 2.0;
            Slot {
                x: cx - w * scale / 2.0,
                y: cy - h * scale / 2.0,
                scale,
            }
        })
        .collect()
}
