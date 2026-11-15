use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::format::duration;
use super::session::Session;

/// The timeline's title line: the visible range and how far it is zoomed, in fixed slots, and
/// the gestures it takes.
#[component]
pub fn TimelineHead(session: Session) -> impl IntoView {
    let range = move || {
        let view = session.view.get();
        let start = view.start.max(0.0);
        format!(
            "{:.3} – {:.3} ms",
            start / 1_000.0,
            view.end.min(session.full().end) / 1_000.0
        )
    };
    let span = move || duration(session.view.get().len());
    let zoom = move || format!("×{:.1}", session.full().len() / session.view.get().len());

    view! {
        row(class = "prof-timeline__head") {
            text(class = "prof-timeline__title") {"Timeline"}
            text(class = "prof-timeline__range") {{move || range()}}
            text(class = "prof-timeline__span") {{move || span()}}
            text(class = "prof-timeline__zoom") {{move || zoom()}}
            spacer()
            row(class = "prof-timeline__hints") {
                Kbd {"Wheel"} text {"zoom"}
                Kbd {"Drag"} text {"pan"}
                Kbd {"Click"} text {"select"}
            }
        }
    }
}
