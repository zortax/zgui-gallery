//! The arithmetic of dragging a resize handle. A handle's side is `(hx, hy)`, each of -1, 0
//! or 1: which edge it moves across and down, 0 for an axis it leaves alone.

use super::geometry::Rect;
use super::snap;

/// Moves the dragged edges of a point onto the nearest guide lines.
pub fn snap_point(p: &mut (f64, f64), (hx, hy): (f64, f64), targets: &[Rect], threshold: f64) {
    if hx != 0.0
        && let Some(d) = snap::nearest(&[p.0], &snap::lines(targets, true), threshold)
    {
        p.0 += d;
    }
    if hy != 0.0
        && let Some(d) = snap::nearest(&[p.1], &snap::lines(targets, false), threshold)
    {
        p.1 += d;
    }
}

/// The signed width and height from the fixed corner to the pointer, made proportional to
/// `size` when asked.
pub fn extents(e: (f64, f64), size: (f64, f64), (hx, hy): (f64, f64), keep: bool) -> (f64, f64) {
    if !keep {
        return e;
    }
    let scale = (e.0 * hx / size.0).max(e.1 * hy / size.1);
    (hx * scale * size.0, hy * scale * size.1)
}

/// One side of the box, from `start` to `end` before the drag: left alone by a handle that
/// does not move it, otherwise from the fixed edge to the pointer.
pub fn span(handle: f64, anchor: f64, extent: f64, (start, end): (f64, f64)) -> (f64, f64) {
    if handle == 0.0 {
        (start, end)
    } else {
        (anchor.min(anchor + extent), anchor.max(anchor + extent))
    }
}
