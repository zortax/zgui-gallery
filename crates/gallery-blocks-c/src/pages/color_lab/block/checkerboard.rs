use zgui::canvas::zgui_color::Color;
use zgui::canvas::{Brush, ShapeBuilder};
use zgui::component;
use zgui::elements::kurbo;
use zgui::elements::kurbo::Shape as _;
use zgui::prelude::*;

/// How big one square is, in CSS pixels.
const CELL: f64 = 6.0;

/// The grey checks a translucent colour is shown over. Style sheets cannot tile a pattern, so
/// a canvas draws it: one light rectangle and one path of dark squares, redrawn whenever the
/// element changes size.
#[component]
pub fn Checkerboard() -> impl IntoView {
    let canvas = zgui::elements::canvas().class("lab-checker").draw(|cx| {
        let (width, height) = (f64::from(cx.size.width.0), f64::from(cx.size.height.0));
        if width <= 0.0 || height <= 0.0 {
            return;
        }
        let whole = kurbo::Rect::new(0.0, 0.0, width, height);
        cx.scene.push(
            ShapeBuilder::new(whole.to_path(0.1))
                .fill(Brush::Solid(Color::srgb(0.97, 0.97, 0.97, 1.0)))
                .build(),
        );
        let mut dark = kurbo::BezPath::new();
        let (columns, rows) = (
            (width / CELL).ceil() as usize,
            (height / CELL).ceil() as usize,
        );
        for row in 0..rows {
            for column in (row % 2..columns).step_by(2) {
                let (x, y) = (column as f64 * CELL, row as f64 * CELL);
                let cell = kurbo::Rect::new(x, y, (x + CELL).min(width), (y + CELL).min(height));
                dark.extend(cell.path_elements(0.1));
            }
        }
        cx.scene.push(
            ShapeBuilder::new(dark)
                .fill(Brush::Solid(Color::srgb(0.80, 0.80, 0.82, 1.0)))
                .build(),
        );
    });
    canvas.into_view()
}
