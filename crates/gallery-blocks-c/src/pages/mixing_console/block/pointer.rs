use zgui::prelude::*;

/// Where a pointer falls along an element's height, from 0 at the bottom to 1 at the top,
/// clamped. Pointer positions are CSS pixels from the window corner and element boxes are
/// device pixels, so the position is scaled before it is compared.
pub fn height_fraction(node: NodeRef, y: f32) -> Option<f64> {
    let bounds = node.window_bounds()?;
    let height = bounds.size.height.0;
    if height <= 0.0 {
        return None;
    }
    let from_top = (y * node.scale() - bounds.origin.y.0) / height;
    Some(f64::from(1.0 - from_top.clamp(0.0, 1.0)))
}

/// An element's height in CSS pixels.
pub fn css_height(node: NodeRef) -> f64 {
    node.window_bounds().map_or(1.0, |bounds| {
        f64::from(bounds.size.height.0 / node.scale().max(0.01))
    })
}

/// How many steps one wheel turn moves a control: one a notch, up to raise, and a tenth of
/// that with Shift. A trackpad's pixels count as a notch every 40 pixels.
pub fn wheel_steps(delta: ScrollDelta, modifiers: Modifiers) -> f64 {
    let notches = match delta {
        ScrollDelta::Lines { y, .. } => f64::from(-y),
        ScrollDelta::Pixels(size) => f64::from(-size.height.0) / 40.0,
        _ => 0.0,
    };
    if modifiers.shift() {
        notches / 10.0
    } else {
        notches
    }
}

/// How many steps a key moves a vertical control: the arrows one (a tenth with Shift), the page
/// keys six. `None` for keys it does not use.
pub fn key_steps(key: &Key, modifiers: Modifiers) -> Option<f64> {
    let fine = if modifiers.shift() { 0.1 } else { 1.0 };
    match key {
        Key::Named(NamedKey::ArrowUp | NamedKey::ArrowRight) => Some(fine),
        Key::Named(NamedKey::ArrowDown | NamedKey::ArrowLeft) => Some(-fine),
        Key::Named(NamedKey::PageUp) => Some(6.0),
        Key::Named(NamedKey::PageDown) => Some(-6.0),
        _ => None,
    }
}
