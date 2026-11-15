use zgui::prelude::*;

/// A pointer position inside an element, and the element's width, all in CSS pixels.
#[derive(Clone, Copy, Debug)]
pub struct Local {
    pub x: f64,
    pub y: f64,
    pub width: f64,
}

/// Where a pointer at window position `x, y` is inside `node`.
///
/// Pointer positions are CSS pixels from the window corner and element boxes are device pixels
/// from the last completed frame, so the box is scaled before the two are compared.
pub fn local(node: NodeRef, x: f32, y: f32) -> Option<Local> {
    let bounds = node.window_bounds()?;
    let scale = f64::from(node.scale().max(0.01));
    Some(Local {
        x: f64::from(x) - f64::from(bounds.origin.x.0) / scale,
        y: f64::from(y) - f64::from(bounds.origin.y.0) / scale,
        width: f64::from(bounds.size.width.0) / scale,
    })
}
