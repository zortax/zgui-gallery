use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::editor::Editor;

/// Every step is this tall, so a step's place is its index times this.
pub const STEP_ROW: f64 = 26.0;

/// One step of the undo history. A click goes back or forward to it.
#[component]
pub fn HistoryRow(editor: Editor, index: usize) -> impl IntoView {
    let label = move || {
        editor
            .history
            .with(|h| h.get(index).map(|s| s.label.clone()).unwrap_or_default())
    };
    let state = move || {
        let at = editor.at.get();
        Some(
            match index {
                i if i == at => "current",
                i if i > at => "undone",
                _ => "done",
            }
            .to_owned(),
        )
    };
    let flag = |on: bool| on.then(|| "true".to_owned());

    view! {
        control(
            class = "sv-step",
            // Ctrl+Z and Ctrl+Shift+Z walk the same steps from the keyboard.
            tabindex = Focus::Programmatic,
            attr:data-state = state,
            style:transform = {Some(format!("translateY({}px)", index as f64 * STEP_ROW))},
            a11y:role = {Role::ListItem},
            a11y:label = move || label(),
            a11y:selected = move || editor.at.get() == index,
            on:click = move |_| editor.restore(index, None)
        ) {
            text(class = "sv-step__index") {{format!("{:02}", index + 1)}}
            text(class = "sv-step__label") {{move || label()}}
            box(class = "sv-step__mark sv-alt", attr:data-shown = move || flag(editor.at.get() == index)) {
                Lucide(icon = lucide::CHECK, size = IconSize::Sm)
            }
        }
    }
}
