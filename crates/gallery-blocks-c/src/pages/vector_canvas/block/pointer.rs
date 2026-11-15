use zgui::geom::{Css, CssPx, Point};
use zgui::prelude::*;

/// Where a pointer is inside an element, in CSS pixels from its corner. Pointer positions are
/// CSS pixels from the window corner and element boxes are device pixels, so the box is
/// scaled before it is compared.
pub fn local(node: NodeRef, position: Point<CssPx, Css>) -> Option<(f64, f64)> {
    let bounds = node.window_bounds()?;
    let scale = node.scale().max(0.01);
    Some((
        f64::from(position.x.0 - bounds.origin.x.0 / scale),
        f64::from(position.y.0 - bounds.origin.y.0 / scale),
    ))
}

/// A wheel turn as CSS pixels, a notch counting as forty.
pub fn wheel_pixels(delta: ScrollDelta) -> (f64, f64) {
    match delta {
        ScrollDelta::Lines { x, y } => (f64::from(x) * 40.0, f64::from(y) * 40.0),
        ScrollDelta::Pixels(size) => (f64::from(size.width.0), f64::from(size.height.0)),
        _ => (0.0, 0.0),
    }
}
