use super::geometry::Rect;

/// A length as a style value.
pub fn px(v: f64) -> Option<String> {
    Some(format!("{v:.2}px"))
}

/// A box on screen in CSS pixels and the rotation it is drawn at, as style values.
#[derive(Copy, Clone, PartialEq, Debug, Default)]
pub struct Placed {
    pub rect: Rect,
    pub rotation: f64,
}

impl Placed {
    pub fn transform(self) -> Option<String> {
        (self.rotation != 0.0).then(|| format!("rotate({:.3}deg)", self.rotation))
    }
}
