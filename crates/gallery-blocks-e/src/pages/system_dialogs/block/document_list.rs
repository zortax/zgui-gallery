use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::data::{CURRENT, DOCUMENTS};
use super::dialogs::Dialogs;

/// The editor's open documents. A dot marks unsaved changes; it sits in a slot of its own,
/// so a document that is saved keeps its name where it was.
#[component]
pub fn DocumentList(dialogs: Dialogs) -> impl IntoView {
    view! {
        column(class = "sd-docs", a11y:role = {Role::List}, a11y:label = "Open documents") {
            text(class = "sd-docs__heading") {"Open documents"}
            for index in move || (0..DOCUMENTS.len()).collect::<Vec<_>>(), key = |i: &usize| *i {
                row(
                    class = "sd-docs__item",
                    attr:data-current = (index == CURRENT).then(|| "true".to_owned()),
                    a11y:role = {Role::ListItem}
                ) {
                    Lucide(icon = lucide::FILE_TEXT, size = IconSize::Sm)
                    column(class = "sd-docs__text") {
                        text(class = "sd-docs__name") {{DOCUMENTS[index].name}}
                        text(class = "sd-docs__folder") {{DOCUMENTS[index].folder}}
                    }
                    box(
                        class = "sd-docs__dirty",
                        attr:data-on = move || Some(dialogs.dirty.with(|d| d[index]).to_string())
                    )
                }
            }
        }
    }
}
