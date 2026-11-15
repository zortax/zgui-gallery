use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::apps::App;
use super::desktop::Desktop;
use super::format::word_count;

/// A note: a text area and a status line with the word and character counts. The counts are
/// tabular figures in slots of fixed width, so typing never moves them.
#[component]
pub fn NotesApp(desktop: Desktop) -> impl IntoView {
    let window = desktop.window(App::Notes);
    let field = NodeRef::new();
    window.take_keyboard(move || field.focus());
    let note = desktop.note;
    let counts = Memo::new(move |_| note.with(|text| word_count(text)));
    window.title.set("Release checklist".to_owned());

    view! {
        column(class = "de-notes") {
            Textarea(
                value = note,
                node_ref = field,
                class = "de-notes__text",
                label = "Note"
            )
            row(class = "de-notes__status") {
                Lucide(icon = lucide::CHECK, size = IconSize::Sm)
                text(class = "de-notes__saved") {"Saved"}
                box(class = "de-notes__spacer")
                text(class = "de-notes__count de-notes__count--words") {{move || counts.get().0}}
                text(class = "de-notes__count de-notes__count--chars") {{move || counts.get().1}}
            }
        }
    }
}
