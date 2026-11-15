use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::DOCUMENTS;
use super::dialogs::Dialogs;

/// One document with unsaved changes, and the tick that saves it on the way out.
#[component]
pub fn UnsavedRow(dialogs: Dialogs, document: usize) -> impl IntoView {
    let unsaved = dialogs.unsaved;
    let doc = DOCUMENTS[document];
    let ticked = Binding::controlled(
        Signal::derive_local(move || {
            if unsaved.ticked.with(|t| t[document]) {
                Checked::Yes
            } else {
                Checked::No
            }
        }),
        move |_: Checked| unsaved.toggle(document),
    );
    let minutes = doc.unsaved_for.unwrap_or(0);

    view! {
        row(class = "sd-alert__doc", a11y:role = {Role::ListItem}) {
            Checkbox(checked = ticked, a11y:label = format!("Save {}", doc.name), class = "sd-alert__tick")
            column(class = "sd-alert__doc-text") {
                text(class = "sd-alert__doc-name") {{doc.name}}
                text(class = "sd-alert__doc-meta") {{format!("{} · edited {minutes} min ago", doc.folder)}}
            }
        }
    }
}
