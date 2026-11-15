use zgui::prelude::*;

/// Where a pointer falls inside an element, as fractions of its width and height clamped to
/// `0..=1`. Pointer positions are CSS pixels from the window corner and element boxes are device
/// pixels, so the position is scaled before it is compared.
pub fn fraction(node: NodeRef, position: (f32, f32)) -> Option<(f64, f64)> {
    let bounds = node.window_bounds()?;
    let scale = node.scale();
    let along = |at: f32, origin: f32, length: f32| {
        if length <= 0.0 {
            return 0.0;
        }
        f64::from(((at * scale - origin) / length).clamp(0.0, 1.0))
    };
    Some((
        along(position.0, bounds.origin.x.0, bounds.size.width.0),
        along(position.1, bounds.origin.y.0, bounds.size.height.0),
    ))
}

/// How far one arrow press moves a value: Shift moves ten times as far.
pub fn arrow_step(key: &Key, modifiers: Modifiers) -> Option<(f64, f64)> {
    let by = if modifiers.shift() { 10.0 } else { 1.0 };
    match key {
        Key::Named(NamedKey::ArrowLeft) => Some((-by, 0.0)),
        Key::Named(NamedKey::ArrowRight) => Some((by, 0.0)),
        Key::Named(NamedKey::ArrowUp) => Some((0.0, by)),
        Key::Named(NamedKey::ArrowDown) => Some((0.0, -by)),
        _ => None,
    }
}
