use zgui::canvas::{Brush, ShapeBuilder};
use zgui::component;
use zgui::elements::kurbo::BezPath;
use zgui::prelude::*;

use super::capture::capture;
use super::data::THREADS;
use super::geometry::{LANE, lane_top};
use super::session::Session;

/// An outline around every visible span of the focused function, so a click on one `layout`
/// shows every other `layout` in the capture.
#[component]
pub fn FocusLayer(session: Session) -> impl IntoView {
    zgui::elements::canvas()
        .class("prof-layer prof-focus")
        .draw(move |cx| {
            let width = f64::from(cx.size.width.0);
            let Some(func) = session.focus.get() else {
                return;
            };
            if width <= 0.0 {
                return;
            }
            let view = session.view.get();
            let capture = capture();
            let mut path = BezPath::new();
            for (thread, info) in THREADS.iter().enumerate() {
                for depth in 0..info.depth {
                    let (y0, y1) = (
                        lane_top(thread, depth) + 0.75,
                        lane_top(thread, depth) + LANE - 0.75,
                    );
                    let mut last_right = f64::NEG_INFINITY;
                    for &id in capture.visible(thread, depth, view.start, view.end) {
                        let span = capture.span(id);
                        if span.func != func {
                            continue;
                        }
                        let x0 = view.x(span.start, width).max(-2.0) + 0.25;
                        let x1 = view.x(span.end, width).min(width + 2.0).max(x0 + 2.0);
                        // At a distance many calls share a pixel; one outline covers them.
                        if x1 <= last_right + 1.0 {
                            continue;
                        }
                        last_right = x1;
                        path.move_to((x0, y0));
                        path.line_to((x1, y0));
                        path.line_to((x1, y1));
                        path.line_to((x0, y1));
                        path.close_path();
                    }
                }
            }
            cx.scene.push(
                ShapeBuilder::new(path)
                    .stroke(Brush::Inherited { alpha: 1.0 }, 1.5)
                    .build(),
            );
        })
}
