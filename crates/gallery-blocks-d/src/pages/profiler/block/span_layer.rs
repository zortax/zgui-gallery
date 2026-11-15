use zgui::canvas::{Brush, ShapeBuilder};
use zgui::component;
use zgui::elements::kurbo::BezPath;
use zgui::prelude::*;

use super::capture::capture;
use super::data::{Stage, THREADS};
use super::geometry::{LANE, lane_top};
use super::session::Session;

/// How strongly a span the find field does not match is drawn.
const DIMMED: f32 = 0.16;

/// Rectangles of one lane, with spans narrower than a pixel merged into runs, the way a
/// profiler shows a burst of tiny calls at a distance.
struct Lane<'a> {
    path: &'a mut BezPath,
    top: f64,
    run: Option<(f64, f64)>,
}

impl Lane<'_> {
    fn add(&mut self, x0: f64, x1: f64) {
        if x1 - x0 >= 2.0 {
            self.flush();
            // A pixel of gap between neighbours keeps back-to-back calls apart.
            let right = if x1 - x0 > 4.0 { x1 - 1.0 } else { x1 };
            rect(self.path, x0, right, self.top);
            return;
        }
        match &mut self.run {
            Some((_, end)) if x0 <= *end + 1.0 => *end = end.max(x1),
            _ => {
                self.flush();
                self.run = Some((x0, x1));
            }
        }
    }

    fn flush(&mut self) {
        if let Some((x0, x1)) = self.run.take() {
            rect(self.path, x0, x1.max(x0 + 1.0), self.top);
        }
    }
}

fn rect(path: &mut BezPath, x0: f64, x1: f64, top: f64) {
    let (y0, y1) = (top + 1.0, top + LANE - 1.0);
    path.move_to((x0, y0));
    path.line_to((x1, y0));
    path.line_to((x1, y1));
    path.line_to((x0, y1));
    path.close_path();
}

/// Every visible span of one stage, on every track, as one canvas.
///
/// The canvas fills with its own `color` through `Brush::Inherited`, so the style sheet colours
/// each stage, and a theme change recolours the flame chart without drawing it again. The
/// closure reads the view, the width and the find matches, so a zoom, a pan or a search
/// redraws it. The capture keeps each lane split by stage and culling is a binary search, so a
/// redraw visits only this stage's spans that are on screen.
#[component]
pub fn SpanLayer(session: Session, stage: Stage) -> impl IntoView {
    zgui::elements::canvas()
        .class(format!("prof-layer prof-spans prof-stage-{}", stage.key()))
        .draw(move |cx| {
            let width = f64::from(cx.size.width.0);
            if width <= 0.0 {
                return;
            }
            let view = session.view.get();
            let matches = session.matches.get();
            let capture = capture();
            let (mut lit, mut dim) = (BezPath::new(), BezPath::new());
            for (thread, info) in THREADS.iter().enumerate() {
                for depth in 0..info.depth {
                    let top = lane_top(thread, depth);
                    let mut bright = Lane {
                        path: &mut lit,
                        top,
                        run: None,
                    };
                    let mut faint = Lane {
                        path: &mut dim,
                        top,
                        run: None,
                    };
                    for &id in capture.visible_of(stage, (thread, depth), view.start, view.end) {
                        let span = capture.span(id);
                        let func = usize::from(span.func);
                        let x0 = view.x(span.start, width).max(-2.0);
                        let x1 = view.x(span.end, width).min(width + 2.0);
                        match &matches {
                            Some(hit) if !hit[func] => faint.add(x0, x1),
                            _ => bright.add(x0, x1),
                        }
                    }
                    bright.flush();
                    faint.flush();
                }
            }
            for (path, alpha) in [(lit, 1.0), (dim, DIMMED)] {
                cx.scene.push(
                    ShapeBuilder::new(path)
                        .fill(Brush::Inherited { alpha })
                        .build(),
                );
            }
        })
}
