//! The squarified treemap (Bruls, Huizing and van Wijk): each folder's entries are laid in
//! rows along the shorter side of what is left, and a row grows only while that keeps its
//! rectangles closer to square.

use super::kind::Kind;
use super::rect::Rect;
use super::tree::{Id, Sizes, Tree};

/// How tall a folder's name strip is, in CSS pixels.
pub const HEADER: f64 = 20.0;
/// The frame a folder keeps around its contents.
const PAD: f64 = 2.0;
/// How many folder levels are nested inside the one shown.
const MAX_DEPTH: u8 = 9;

/// One rectangle of the map: a folder drawn as a frame around its contents, or a file (or a
/// folder too small to open up) drawn filled.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cell {
    pub id: Id,
    pub rect: Rect,
    /// How many folders down from the one shown.
    pub depth: u8,
    pub folder: bool,
    /// Whether the folder is big enough for a strip with its name.
    pub header: bool,
    pub kind: Kind,
}

/// The map of `folder` in a `width` × `height` box, parents before their contents.
pub fn layout(tree: &Tree, sizes: &Sizes, folder: Id, width: f64, height: f64) -> Vec<Cell> {
    let mut cells = Vec::new();
    if width > 1.0 && height > 1.0 {
        place(
            tree,
            sizes,
            folder,
            Rect::new(0.0, 0.0, width, height),
            0,
            &mut cells,
        );
    }
    cells
}

fn place(tree: &Tree, sizes: &Sizes, folder: Id, rect: Rect, depth: u8, out: &mut Vec<Cell>) {
    let mut entries: Vec<(Id, u64)> = tree
        .node(folder)
        .children
        .iter()
        .map(|&id| (id, sizes.bytes(id)))
        .filter(|(_, bytes)| *bytes > 0)
        .collect();
    entries.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let values: Vec<f64> = entries.iter().map(|(_, b)| *b as f64).collect();
    for ((id, _), r) in entries.iter().zip(squarify(&values, rect)) {
        if r.w < 0.5 || r.h < 0.5 {
            continue;
        }
        let node = tree.node(*id);
        let open = node.folder && depth < MAX_DEPTH && r.w >= 14.0 && r.h >= 14.0;
        let header = open && r.w >= 72.0 && r.h >= 44.0;
        out.push(Cell {
            id: *id,
            rect: r,
            depth,
            folder: open,
            header,
            kind: node.kind,
        });
        if open {
            let top = if header { HEADER } else { PAD };
            place(
                tree,
                sizes,
                *id,
                r.inset(PAD, top, PAD, PAD),
                depth + 1,
                out,
            );
        }
    }
}

/// Rectangles for `values` (largest first) that fill `rect` in proportion.
pub fn squarify(values: &[f64], rect: Rect) -> Vec<Rect> {
    let total: f64 = values.iter().sum();
    let mut out = Vec::with_capacity(values.len());
    if total <= 0.0 || rect.w <= 0.0 || rect.h <= 0.0 {
        return vec![Rect::default(); values.len()];
    }
    let scale = rect.w * rect.h / total;
    let areas: Vec<f64> = values.iter().map(|v| v * scale).collect();
    let mut left = rect;
    let mut i = 0;
    while i < areas.len() {
        let side = left.w.min(left.h);
        let mut end = i + 1;
        while end < areas.len() && worst(&areas[i..=end], side) <= worst(&areas[i..end], side) {
            end += 1;
        }
        let row = &areas[i..end];
        let sum: f64 = row.iter().sum();
        if left.w >= left.h {
            // A column down the left edge.
            let thick = if left.h > 0.0 { sum / left.h } else { 0.0 };
            let mut y = left.y;
            for a in row {
                let h = if thick > 0.0 { a / thick } else { 0.0 };
                out.push(Rect::new(left.x, y, thick, h));
                y += h;
            }
            left = left.inset(thick, 0.0, 0.0, 0.0);
        } else {
            // A row along the top edge.
            let thick = if left.w > 0.0 { sum / left.w } else { 0.0 };
            let mut x = left.x;
            for a in row {
                let w = if thick > 0.0 { a / thick } else { 0.0 };
                out.push(Rect::new(x, left.y, w, thick));
                x += w;
            }
            left = left.inset(0.0, thick, 0.0, 0.0);
        }
        i = end;
    }
    out
}

/// The most elongated rectangle a row of these areas would have along a side this long.
fn worst(row: &[f64], side: f64) -> f64 {
    let sum: f64 = row.iter().sum();
    let (max, min) = row
        .iter()
        .fold((0.0f64, f64::MAX), |(hi, lo), a| (hi.max(*a), lo.min(*a)));
    if sum <= 0.0 || min <= 0.0 {
        return f64::MAX;
    }
    let (s2, w2) = (sum * sum, side * side);
    (w2 * max / s2).max(s2 / (w2 * min))
}
