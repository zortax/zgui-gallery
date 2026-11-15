use zgui::canvas::zgui_color::Color;
use zgui::canvas::{Brush, ShapeBuilder};
use zgui::component;
use zgui::elements::kurbo::BezPath;
use zgui::prelude::*;

use super::sprite::SIZE;

/// A hairline between every pixel and a stronger one every eight, from 800% up. It is its own
/// canvas over the sprite, drawn in screen pixels so the lines stay one pixel wide at any zoom.
/// It reads only its own size, so it redraws when the zoom changes and never while painting.
#[component]
pub fn PixelGrid() -> impl IntoView {
    zgui::elements::canvas()
        .class("ps-grid")
        .draw(|cx| {
            let side = f64::from(cx.size.width.0);
            let cell = side / SIZE as f64;
            if cell < 8.0 {
                return;
            }
            let mut minor = BezPath::new();
            let mut major = BezPath::new();
            for i in 1..SIZE {
                let at = (i as f64 * cell).round() + 0.5;
                let path = if i % 8 == 0 { &mut major } else { &mut minor };
                path.move_to((at, 0.0));
                path.line_to((at, side));
                path.move_to((0.0, at));
                path.line_to((side, at));
            }
            for (path, alpha) in [(minor, 0.16), (major, 0.34)] {
                let ink = Brush::Solid(Color::srgb(0.08, 0.08, 0.15, alpha));
                cx.scene
                    .push(ShapeBuilder::new(path).stroke(ink, 1.0).build());
            }
        })
        .into_view()
}
