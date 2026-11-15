use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::{CURRENT, DOCUMENTS};
use super::dialogs::Dialogs;
use super::header_bar::DragRegionProps;
use super::kind::{Kind, Place};
use super::unsaved::asked_about;
use super::unsaved_row::UnsavedRowProps;

/// "Save changes?" as a desktop asks it when a document closes, or, when the app quits, for
/// every document with changes, each with a tick to save it or not.
///
/// Cancel comes first among the answers, so a press on the first button loses nothing. Save
/// stays in its place, disabled, when no document is ticked.
#[component]
pub fn UnsavedAlert(dialogs: Dialogs, kind: Kind, place: Place) -> impl IntoView {
    let asked = asked_about(kind);
    let current = DOCUMENTS[CURRENT];
    let (title, body) = match kind {
        Kind::Close => (
            format!("Save changes to “{}” before closing?", current.name),
            format!(
                "Changes from the last {} minutes will be lost if you close without saving.",
                current.unsaved_for.unwrap_or(0)
            ),
        ),
        _ => (
            format!("Save changes to {} documents before quitting?", asked.len()),
            "Tick the documents to save. Changes to the others will be lost.".to_owned(),
        ),
    };
    let nothing_ticked = Signal::derive_local(move || dialogs.to_save(kind).is_empty());
    let list = (kind == Kind::Quit).then(|| {
        view! {
            column(class = "sd-alert__list", a11y:role = {Role::List}, a11y:label = "Documents with changes") {
                for document in move || asked_about(kind), key = |i: &usize| *i {
                    UnsavedRow(dialogs = dialogs, document = document)
                }
            }
        }
        .into_view()
    });

    view! {
        column(class = "sd-alert") {
            DragRegion(place = place, class = "sd-alert__top") {
                box(class = "sd-alert__badge") { Lucide(icon = lucide::FILE_PEN_LINE) }
                text(class = "sd-alert__title", a11y:role = {Role::Heading}) {{title}}
                text(class = "sd-alert__body") {{body}}
            }
            {list}
            box(class = "sd-alert__actions") {
                Button(variant = ButtonVariant::Outline, class = "sd-alert__cancel", on:click = move |_| dialogs.cancel(kind)) {
                    "Cancel"
                }
                Button(variant = ButtonVariant::Outline, class = "sd-alert__discard", on:click = move |_| dialogs.discard(kind)) {
                    "Don’t Save"
                }
                Button(class = "sd-alert__save", disabled = nothing_ticked, on:click = move |_| dialogs.save_and_close(kind)) {
                    "Save"
                }
            }
        }
    }
}
