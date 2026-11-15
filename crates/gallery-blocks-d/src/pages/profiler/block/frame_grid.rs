use zgui::canvas::{Brush, ShapeBuilder};
use zgui::elements::kurbo::BezPath;
use zgui::prelude::*;
use zgui::{component, view};

use super::capture::capture;
use super::data::THREADS;
use super::geometry::{HEAD, track_height, track_top};
use super::session::Session;

/// How far apart frame marks have to be before the grid draws them.
const MIN_PITCH: f64 = 14.0;

/// A line at every frame mark down the lanes of every track, and a wash over the picked frames.
#[component]
pub fn FrameGrid(session: Session) -> impl IntoView {
    let lines = zgui::elements::canvas()
        .class("prof-layer prof-grid")
        .draw(move |cx| {
            let width = f64::from(cx.size.width.0);
            let view = session.view.get();
            let capture = capture();
            let mean = capture.duration / capture.frames.len() as f64;
            if width <= 0.0 || view.x(mean, width) - view.x(0.0, width) < MIN_PITCH {
                return;
            }
            let mut path = BezPath::new();
            let first = capture.frame_at(view.start.max(0.0));
            for frame in capture.frames[first..]
                .iter()
                .take_while(|f| f.start <= view.end)
            {
                let x = view.x(frame.start, width).round() + 0.5;
                for thread in 0..THREADS.len() {
                    let top = track_top(thread);
                    path.move_to((x, top + HEAD));
                    path.line_to((x, top + track_height(thread)));
                }
            }
            cx.scene.push(
                ShapeBuilder::new(path)
                    .stroke(Brush::Inherited { alpha: 1.0 }, 1.0)
                    .build(),
            );
        })
        .into_view();
    let wash = move || {
        let (first, last) = session.frames.get()?;
        let (view, width) = (session.view.get(), session.width.get());
        let frames = &capture().frames;
        let left = view.x(frames[first].start, width).max(-1.0);
        let right = view.x(frames[last].end, width).min(width + 1.0);
        (right > left).then_some((left, right - left))
    };

    view! {
        box(class = "prof-layer prof-grid__wrap") {
            {lines}
            box(
                class = "prof-grid__wash",
                attr:data-on = move || wash().map(|_| "true".to_owned()),
                style:transform = move || wash().map(|(x, _)| format!("translateX({x:.1}px)")),
                style:width = move || wash().map(|(_, w)| format!("{w:.1}px"))
            )
        }
    }
}
