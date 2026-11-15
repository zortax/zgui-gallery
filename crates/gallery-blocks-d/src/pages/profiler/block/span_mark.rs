use zgui::prelude::*;
use zgui::{component, view};

use super::capture::capture;
use super::geometry::{LANE, place};
use super::session::Session;

/// A ring around one span: the hovered one or the selected one. It is an element placed over
/// the canvases, so hovering moves one box and redraws nothing.
#[component]
pub fn SpanMark(
    session: Session,
    span: Signal<Option<u32>, LocalStorage>,
    class: &'static str,
) -> impl IntoView {
    let placed = move || {
        let span = capture().span(span.get()?);
        let at = place(
            session.view.get(),
            session.width.get(),
            (span.start, span.end),
            usize::from(span.thread),
            usize::from(span.depth),
        )?;
        // A span narrower than its ring still gets a ring that can be seen.
        let width = (at.right - at.left).max(3.0);
        Some((at.left, at.top, width))
    };

    view! {
        box(
            class = class,
            attr:data-on = move || placed().map(|_| "true".to_owned()),
            style:transform = move || placed().map(|(x, y, _)| format!("translate({x:.1}px, {y:.0}px)")),
            style:width = move || placed().map(|(_, _, w)| format!("{w:.1}px")),
            style:height = format!("{LANE}px")
        )
    }
}
