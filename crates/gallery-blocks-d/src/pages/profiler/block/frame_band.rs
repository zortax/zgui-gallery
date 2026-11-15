use zgui::canvas::{Brush, ShapeBuilder};
use zgui::elements::kurbo::BezPath;
use zgui::prelude::*;
use zgui::{component, view};

use super::capture::capture;
use super::data::BUDGET_60;
use super::format::duration;
use super::pointer::local;
use super::session::Session;

/// How wide a frame has to be for its number, and for its number and time.
const NUMBER_MIN: f64 = 36.0;
const TIME_MIN: f64 = 120.0;

/// One canvas of frame boxes: every other frame, or the frames over the 60 Hz budget.
fn boxes(session: Session, slow: bool) -> AnyView {
    let class = if slow {
        "prof-band__slow"
    } else {
        "prof-band__even"
    };
    AnyView::new(zgui::elements::canvas().class(class).draw(move |cx| {
        let (width, height) = (f64::from(cx.size.width.0), f64::from(cx.size.height.0));
        let view = session.view.get();
        let mut path = BezPath::new();
        let capture = capture();
        let first = capture.frame_at(view.start.max(0.0));
        for (index, frame) in capture.frames.iter().enumerate().skip(first) {
            if frame.start > view.end {
                break;
            }
            let keep = if slow {
                frame.time() > BUDGET_60
            } else {
                index % 2 == 0
            };
            if !keep {
                continue;
            }
            let (x0, x1) = (
                view.x(frame.start, width).max(-1.0),
                view.x(frame.end, width).min(width + 1.0),
            );
            path.move_to((x0, 0.0));
            path.line_to((x1, 0.0));
            path.line_to((x1, height));
            path.line_to((x0, height));
            path.close_path();
        }
        cx.scene.push(
            ShapeBuilder::new(path)
                .fill(Brush::Inherited { alpha: 1.0 })
                .build(),
        );
    }))
}

/// The frames along the timeline: alternating boxes, slow frames tinted, and a label on every
/// frame wide enough for one. Clicking a frame picks it.
#[component]
pub fn FrameBand(session: Session) -> impl IntoView {
    let band = NodeRef::new();
    let labels = Memo::new(move |_| {
        let (view, width) = (session.view.get(), session.width.get());
        let capture = capture();
        let first = capture.frame_at(view.start.max(0.0));
        capture.frames[first..]
            .iter()
            .enumerate()
            .take_while(|(_, f)| f.start < view.end)
            .filter(|(_, f)| {
                (f.end.min(view.end) - f.start.max(view.start)) / view.len() * width >= NUMBER_MIN
            })
            .map(|(offset, _)| first + offset)
            .collect::<Vec<_>>()
    });

    view! {
        stack(
            class = "prof-band",
            node_ref = band,
            on:click = move |ev| {
                if let Some(at) = local(band, ev.position.x.0, ev.position.y.0) {
                    let t = session.view.get_untracked().t(at.x, at.width);
                    let frame = capture().frame_at(t.max(0.0));
                    session.pick((frame, frame));
                }
            }
        ) {
            {boxes(session, false)}
            {boxes(session, true)}
            box(class = "prof-band__labels") {
                for index in move || labels.get(), key = |index: &usize| *index {
                    BandLabel(session = session, index = index)
                }
            }
        }
    }
}

#[component]
fn BandLabel(session: Session, index: usize) -> impl IntoView {
    let frame = capture().frames[index];
    let placed = move || {
        let (view, width) = (session.view.get(), session.width.get());
        let left = view.x(frame.start, width).max(0.0);
        let right = view.x(frame.end, width).min(width);
        (left, (right - left).max(0.0))
    };
    let text = move || {
        if placed().1 >= TIME_MIN {
            format!("Frame {index} · {}", duration(frame.time()))
        } else {
            index.to_string()
        }
    };

    view! {
        text(
            class = "prof-band__label",
            attr:data-slow = (frame.time() > BUDGET_60).then(|| "true".to_owned()),
            style:transform = move || Some(format!("translateX({:.1}px)", placed().0)),
            style:width = move || Some(format!("{:.1}px", placed().1))
        ) {{move || text()}}
    }
}
