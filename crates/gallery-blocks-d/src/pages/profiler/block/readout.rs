use zgui::prelude::*;
use zgui::{component, view};

use super::capture::capture;
use super::data::{FUNCS, THREADS};
use super::format::{duration, percent};
use super::geometry::tracks_height;
use super::session::Session;

/// The readout's size. It is fixed, so the card never changes shape as the pointer moves from
/// span to span, and known here, so it can flip to the other side of the pointer near an edge.
const WIDTH: f64 = 300.0;
const HEIGHT: f64 = 108.0;
/// How far from the pointer the card sits.
const OFFSET: f64 = 14.0;

/// The hover readout: a card floating next to the pointer with the span's name, its time and
/// self time, its frame, and where in the source it was opened. It is an overlay, so it moves
/// nothing, and it keeps showing the last span while it fades out.
#[component]
pub fn Readout(session: Session) -> impl IntoView {
    let last = Memo::new(move |previous: Option<&Option<u32>>| {
        session
            .hover
            .get()
            .map(|h| h.span)
            .or(previous.copied().flatten())
    });
    let span = move || last.get().map(|id| *capture().span(id));
    let name = move || {
        span()
            .map(|s| FUNCS[usize::from(s.func)].name)
            .unwrap_or_default()
    };
    let stage = move || span().map(|s| FUNCS[usize::from(s.func)].stage.key().to_owned());
    let times = move || {
        span()
            .map(|s| {
                format!(
                    "{}  ·  self {} ({})",
                    duration(s.duration()),
                    duration(s.self_time),
                    percent(s.self_time, s.duration())
                )
            })
            .unwrap_or_default()
    };
    let place = move || {
        span()
            .map(|s| {
                let frame = capture().frames[usize::from(s.frame)];
                format!(
                    "{} · frame {} · {} of the frame",
                    THREADS[usize::from(s.thread)].name,
                    s.frame,
                    percent(s.duration(), frame.time())
                )
            })
            .unwrap_or_default()
    };
    let source = move || {
        span()
            .map(|s| FUNCS[usize::from(s.func)].source)
            .unwrap_or_default()
    };
    // Like the content, the position stays where it was while the card fades out.
    let at = Memo::new(move |previous: Option<&Option<String>>| {
        let Some(hover) = session.hover.get() else {
            return previous.cloned().flatten();
        };
        let width = session.width.get();
        let x = if hover.x + OFFSET + WIDTH > width {
            hover.x - OFFSET - WIDTH
        } else {
            hover.x + OFFSET
        };
        let y = if hover.y + OFFSET + HEIGHT > tracks_height() {
            hover.y - OFFSET - HEIGHT
        } else {
            hover.y + OFFSET
        };
        Some(format!(
            "translate({:.0}px, {:.0}px)",
            x.max(0.0),
            y.max(0.0)
        ))
    });

    view! {
        column(
            class = "prof-readout",
            a11y:role = {Role::Tooltip},
            attr:data-on = move || session.hover.get().map(|_| "true".to_owned()),
            style:transform = move || at.get(),
            style:width = format!("{WIDTH}px"),
            style:height = format!("{HEIGHT}px")
        ) {
            row(class = "prof-readout__title") {
                box(class = "prof-readout__swatch", attr:data-stage = stage)
                text(class = "prof-readout__name") {{move || name()}}
            }
            text(class = "prof-readout__line prof-readout__times") {{move || times()}}
            text(class = "prof-readout__line") {{move || place()}}
            text(class = "prof-readout__line prof-readout__source") {{move || source()}}
        }
    }
}
