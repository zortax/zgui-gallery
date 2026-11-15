use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

/// The item's notes, in a box three lines tall. In edit mode a `Textarea` takes the same box.
#[component]
pub fn NotesField(vault: super::vault::Vault, index: usize) -> impl IntoView {
    let notes = move || vault.with_item(index, |item| item.notes.clone());
    let draft = Binding::controlled(
        Signal::derive_local(move || vault.draft.with(|d| d.notes.clone())),
        move |text: String| vault.edit_notes(text),
    );
    let empty = move || notes().is_empty().then(|| "true".to_owned());

    view! {
        column(class = "vault-notes") {
            text(class = "vault-field__label") {"Notes"}
            box(class = "vault-notes__slot") {
                box(class = "vault-notes__text", attr:data-empty = empty) {
                    text {{move || if notes().is_empty() { "No notes".to_owned() } else { notes() }}}
                }
                if move || vault.editing.get() {
                    Textarea(value = draft, label = "Notes", placeholder = "Add a note", class = "vault-input vault-input--notes")
                } else {}
            }
        }
    }
}
