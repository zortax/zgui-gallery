use zgui::canvas::{Brush, ShapeBuilder};
use zgui::elements::kurbo::{BezPath, Rect, Shape};
use zgui::prelude::*;
use zgui::reactive::Memo;
use zgui::{component, view};

/// The pieces in one state, out of how many in all.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Cells {
    pub count: usize,
    pub cells: Vec<u16>,
}

/// One state of the pieces map, drawn on its own canvas in the colour the stylesheet gives it.
///
/// The canvas is built once and never rebuilt; its draw closure reads a memo, so it redraws
/// only when the pieces in its state change. The cells fill the canvas in rows, as many to a
/// row as keeps them square-ish, and every layer lays them out the same way, so the layers
/// stacked over one another make one map.
#[component]
pub fn PieceLayer(cells: Memo<Cells>, tone: &'static str) -> impl IntoView {
    let canvas = zgui::elements::canvas()
        .class("xfer-layer__canvas")
        .draw(move |cx| {
            let (width, height) = (f64::from(cx.size.width.0), f64::from(cx.size.height.0));
            cells.with(|layer| {
                let mut path = BezPath::new();
                if layer.count > 0 && width > 0.0 && height > 0.0 {
                    let cols = (layer.count as f64 * width / height).sqrt().ceil().max(1.0);
                    let rows = (layer.count as f64 / cols).ceil();
                    let (w, h) = (width / cols, height / rows);
                    let gap = if w > 4.0 { 1.0 } else { 0.0 };
                    for &cell in &layer.cells {
                        let (col, row) = (f64::from(cell) % cols, (f64::from(cell) / cols).floor());
                        let rect = Rect::new(
                            col * w,
                            row * h,
                            (col + 1.0) * w - gap,
                            (row + 1.0) * h - gap,
                        );
                        path.extend(rect.path_elements(0.1));
                    }
                }
                // `Brush::Inherited` paints in the element's `color`, which the stylesheet sets.
                cx.scene.push(
                    ShapeBuilder::new(path)
                        .fill(Brush::Inherited { alpha: 1.0 })
                        .build(),
                );
            });
        });

    view! {
        box(class = "xfer-layer", attr:data-tone = tone) {
            {canvas.into_view()}
        }
    }
}
