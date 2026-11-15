use zgui::prelude::*;
use zgui::{component, view};

use super::capture::capture;
use super::data::FUNCS;
use super::format::duration;
use super::geometry::place;
use super::session::Session;

/// One span's name and time, laid over its rectangle and clipped to the timeline, so a span that
/// starts off screen keeps its name at the left edge. The time gives way before the name does.
#[component]
pub fn SpanLabel(session: Session, id: u32) -> impl IntoView {
    let span = *capture().span(id);
    let placed = move || {
        place(
            session.view.get(),
            session.width.get(),
            (span.start, span.end),
            usize::from(span.thread),
            usize::from(span.depth),
        )
    };
    let dim = move || session.dimmed(span.func).then(|| "true".to_owned());

    view! {
        row(
            class = "prof-label",
            attr:data-dim = dim,
            style:transform = move || placed().map(|p| format!("translate({:.1}px, {:.0}px)", p.left, p.top)),
            style:width = move || placed().map(|p| format!("{:.1}px", p.right - p.left))
        ) {
            text(class = "prof-label__name") {{FUNCS[usize::from(span.func)].name}}
            text(class = "prof-label__time") {{duration(span.duration())}}
        }
    }
}
