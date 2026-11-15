use zgui::prelude::*;
use zgui::{component, view};

use super::data::format_size;
use super::files::Files;

/// The line under the explorer: how many items, what is selected and how large it is. The
/// count has a fixed width in tabular figures and the selection has its place from the start
/// and only fades in, so nothing after them moves.
#[component]
pub fn StatusBar(files: Files) -> impl IntoView {
    let count = move || {
        let n = files.visible().len();
        if n == 1 {
            "1 item".to_owned()
        } else {
            format!("{n} items")
        }
    };
    let selection = move || {
        let id = files.selected.get()?;
        let entry = files.entry(id)?;
        Some(format!(
            "“{}” selected, {}",
            entry.name,
            format_size(files.size_of(id))
        ))
    };

    view! {
        row(class = "explorer-status", a11y:role = {Role::Status}) {
            text(class = "explorer-status__count") {{move || count()}}
            row(
                class = "explorer-status__selection",
                attr:data-shown = move || selection().is_some().then(|| "true".to_owned())
            ) {
                box(class = "explorer-status__dot")
                text(class = "explorer-status__selected") {{move || selection().unwrap_or_default()}}
            }
            spacer()
            text(class = "explorer-status__hint") {"Double-click to open · F2 to rename"}
        }
    }
}
