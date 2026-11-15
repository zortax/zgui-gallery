use zgui::prelude::*;
use zgui::{component, view};

use super::clip::Track;
use super::editor::Editor;
use super::pointer::flag;

/// Where the razor would cut, on the clip under the pointer and its partner: a line on each
/// track it would cut through.
#[component]
pub fn RazorLine(editor: Editor) -> impl IntoView {
    let place = move || {
        let (frame, _) = editor.razor.get()?;
        Some(format!(
            "translateX({}px)",
            (frame as f64 * editor.ppf.get()).round()
        ))
    };
    Track::ALL
        .map(|track| {
            let shown = move || {
                editor
                    .razor
                    .with(|r| r.is_some_and(|(_, on)| on[track.index()]))
            };
            view! {
                box(
                    class = "vt-razor",
                    attr:data-track = track.code(),
                    attr:data-shown = move || flag(shown()),
                    style:transform = place,
                    a11y:hidden = true
                )
            }
            .into_view()
        })
        .into_iter()
        .collect::<Vec<_>>()
}
