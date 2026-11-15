use zgui::prelude::*;
use zgui::{component, view};

use super::data::Entry;
use super::entry_details::EntryDetailsProps;
use super::files::Files;

/// What is selected, or the open folder when nothing is: a preview, its facts and actions.
#[component]
pub fn DetailsPanel(files: Files) -> impl IntoView {
    let subject = move || {
        let id = files.selected.get().unwrap_or_else(|| files.current.get());
        files.entry(id)
    };
    // Rebuilt only when the subject or its name changes, not on every unrelated edit.
    let shown = move || subject().into_iter().collect::<Vec<Entry>>();

    view! {
        column(class = "explorer-details", a11y:role = {Role::Region}, a11y:label = "Details") {
            for entry in move || shown(), key = |e: &Entry| (e.id, e.name.clone()) {
                EntryDetails(files = files, entry = entry)
            }
        }
    }
}
