use zgui::prelude::*;
use zgui::{component, view};

use super::editor::Editor;
use super::pointer::flag;

/// The stretch between the in and out marks, tinted across every lane.
#[component]
pub fn LaneMarks(editor: Editor) -> impl IntoView {
    let span = move || {
        let m = editor.marks.get();
        Some((m.mark_in?, m.mark_out?))
    };
    view! {
        box(
            class = "vt-lane-marks",
            attr:data-shown = move || flag(span().is_some()),
            style:transform = move || {
                span().map(|(a, _)| format!("translateX({}px)", (a as f64 * editor.ppf.get()).round()))
            },
            style:width = move || {
                span().map(|(a, b)| format!("{}px", ((b - a) as f64 * editor.ppf.get()).round()))
            },
            a11y:hidden = true
        )
    }
}
