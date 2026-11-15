use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::data::{CURRENT, DOCUMENTS};
use super::dialogs::Dialogs;
use super::document_list::DocumentListProps;
use super::document_text::DocumentTextProps;

/// The app the dialogs belong to: Inkwell, a writing app, with its open documents down the
/// side, the current one's text, and a status bar that reports what the last dialog did.
#[component]
pub fn Editor(dialogs: Dialogs) -> impl IntoView {
    let current = DOCUMENTS[CURRENT];
    let dirty = move || dialogs.dirty.with(|d| d[CURRENT]);

    view! {
        column(class = "sd-editor") {
            row(class = "sd-editor__bar", a11y:role = {Role::Toolbar}) {
                box(class = "sd-editor__tool") { Lucide(icon = lucide::PANEL_LEFT, size = IconSize::Sm) }
                box(class = "sd-editor__tool") { Lucide(icon = lucide::SQUARE_PEN, size = IconSize::Sm) }
                column(class = "sd-editor__title") {
                    row(class = "sd-editor__name") {
                        text {{current.name}}
                        box(class = "sd-editor__dirty", attr:data-on = move || Some(dirty().to_string()))
                    }
                    text(class = "sd-editor__folder") {{current.folder}}
                }
                box(class = "sd-editor__tool") { Lucide(icon = lucide::SEARCH, size = IconSize::Sm) }
                box(class = "sd-editor__tool") { Lucide(icon = lucide::MENU, size = IconSize::Sm) }
            }
            row(class = "sd-editor__body") {
                DocumentList(dialogs = dialogs)
                DocumentText()
            }
            row(class = "sd-editor__status") {
                text(class = "sd-editor__message") {{move || dialogs.status.get()}}
                text(class = "sd-editor__fact") {"Markdown"}
                text(class = "sd-editor__fact") {"Ln 5, Col 41"}
                text(class = "sd-editor__fact") {"1,286 words"}
            }
        }
    }
}
