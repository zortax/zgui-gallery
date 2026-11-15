use zgui::canvas::{Brush, ShapeBuilder};
use zgui::elements::kurbo::BezPath;
use zgui::prelude::*;
use zgui::{component, view};

use super::format::instant;
use super::session::Session;
use super::ticks::{Tick, step, ticks};

/// The time ruler. The ticks are drawn on a canvas; the canvas has no text, so the labels are
/// elements laid over it, one per labelled tick and keyed by the tick, so panning moves the
/// labels that stay on screen instead of rebuilding them.
#[component]
pub fn Ruler(session: Session) -> impl IntoView {
    let lines = zgui::elements::canvas()
        .class("prof-ruler__ticks")
        .draw(move |cx| {
            let (width, height) = (f64::from(cx.size.width.0), f64::from(cx.size.height.0));
            if width <= 0.0 {
                return;
            }
            let view = session.view.get();
            let major = step(view, width);
            let minor = major / 5.0;
            let mut path = BezPath::new();
            let first = (view.start / minor).ceil() as i64;
            let last = (view.end / minor).floor() as i64;
            for n in first.max(0)..=last {
                let x = view.x(n as f64 * minor, width).round() + 0.5;
                let tall = if n % 5 == 0 { height } else { 5.0 };
                path.move_to((x, height - tall));
                path.line_to((x, height));
            }
            cx.scene.push(
                ShapeBuilder::new(path)
                    .stroke(Brush::Inherited { alpha: 1.0 }, 1.0)
                    .build(),
            );
        })
        .into_view();
    let labels = Memo::new(move |_| {
        let (view, width) = (session.view.get(), session.width.get());
        let step = step(view, width);
        ticks(view, step)
            .into_iter()
            .map(|tick| (step.to_bits(), tick))
            .collect::<Vec<_>>()
    });

    view! {
        stack(class = "prof-ruler") {
            {lines}
            box(class = "prof-ruler__labels") {
                for label in move || labels.get(), key = |label: &(u64, Tick)| (label.0, label.1.index) {
                    RulerLabel(session = session, step = f64::from_bits(label.0), tick = label.1)
                }
            }
        }
    }
}

#[component]
fn RulerLabel(session: Session, step: f64, tick: Tick) -> impl IntoView {
    let x = move || session.view.get().x(tick.at, session.width.get());
    view! {
        text(
            class = "prof-ruler__label",
            style:transform = move || Some(format!("translateX({:.1}px)", x() + 4.0))
        ) {{instant(tick.at, step)}}
    }
}
