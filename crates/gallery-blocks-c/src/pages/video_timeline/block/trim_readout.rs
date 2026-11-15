use zgui::prelude::*;
use zgui::{component, view};

use super::editor::Editor;
use super::pointer::flag;
use super::timecode;

/// The change and the new length while an edge is trimmed, floating beside the edge.
#[component]
pub fn TrimReadout(editor: Editor) -> impl IntoView {
    let place = move || {
        let t = editor.trim.get()?;
        Some(format!(
            "translateX({}px)",
            (t.edge as f64 * editor.ppf.get()).round() + 6.0
        ))
    };
    view! {
        row(
            class = "vt-trim",
            attr:data-shown = move || flag(editor.trim.with(Option::is_some)),
            attr:data-track = move || editor.trim.with(|t| t.map(|t| t.track.code().to_owned())),
            style:transform = place,
            a11y:hidden = true
        ) {
            text(class = "vt-trim__delta") {
                {move || editor.trim.with(|t| t.map(|t| timecode::delta(t.delta)))}
            }
            text(class = "vt-trim__len") {
                {move || editor.trim.with(|t| t.map(|t| timecode::span(t.len)))}
            }
        }
    }
}
