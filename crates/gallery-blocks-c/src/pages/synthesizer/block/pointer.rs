use zgui::prelude::*;

/// Where a pointer falls inside an element, as fractions of its width and height from the
/// top-left corner, clamped to `0..=1`. Pointer positions are CSS pixels from the window corner
/// and element boxes are device pixels, so the position is scaled before it is compared.
pub fn fraction(node: NodeRef, x: f32, y: f32) -> Option<(f64, f64)> {
    let bounds = node.window_bounds()?;
    let scale = node.scale();
    let along = |at: f32, origin: f32, length: f32| {
        if length <= 0.0 {
            return 0.0;
        }
        f64::from(((at * scale - origin) / length).clamp(0.0, 1.0))
    };
    Some((
        along(x, bounds.origin.x.0, bounds.size.width.0),
        along(y, bounds.origin.y.0, bounds.size.height.0),
    ))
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

/// How many steps a key moves a knob: the arrows one (a tenth with Shift), the page keys ten.
/// `None` for keys it does not use.
pub fn key_steps(key: &Key, modifiers: Modifiers) -> Option<f64> {
    let fine = if modifiers.shift() { 0.1 } else { 1.0 };
    match key {
        Key::Named(NamedKey::ArrowUp | NamedKey::ArrowRight) => Some(fine),
        Key::Named(NamedKey::ArrowDown | NamedKey::ArrowLeft) => Some(-fine),
        Key::Named(NamedKey::PageUp) => Some(10.0),
        Key::Named(NamedKey::PageDown) => Some(-10.0),
        _ => None,
    }
}

/// `"true"` while a condition holds, for a `data-*` attribute a style sheet selects on.
pub fn flag(on: bool) -> Option<String> {
    on.then(|| "true".to_owned())
}
