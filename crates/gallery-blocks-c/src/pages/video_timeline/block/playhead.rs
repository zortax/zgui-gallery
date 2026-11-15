use zgui::prelude::*;
use zgui::{component, view};

use super::editor::Editor;
use super::pointer::flag;

/// The playhead across the ruler and the lanes, and the snap line beside it. Both float over
/// the timeline and are moved by `transform` alone.
#[component]
pub fn Playhead(editor: Editor) -> impl IntoView {
    let at = move |frame: i64| {
        Some(format!(
            "translateX({}px)",
            editor.view.get().x(frame).round()
        ))
    };
    view! {
        box(
            class = "vt-snap",
            attr:data-shown = move || flag(editor.snap.get().is_some()),
            style:transform = move || editor.snap.get().and_then(at),
            a11y:hidden = true
        )
        box(
            class = "vt-playhead",
            style:transform = move || at(editor.playhead.get()),
            a11y:hidden = true
        ) {
            box(class = "vt-playhead__head")
            box(class = "vt-playhead__line")
        }
    }
}
