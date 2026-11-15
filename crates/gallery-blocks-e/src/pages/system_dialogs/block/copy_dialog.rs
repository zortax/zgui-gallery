use zgui::prelude::*;
use zgui::{component, view};

use super::conflict_panel::ConflictPanelProps;
use super::copy_status::CopyStatusProps;
use super::dialogs::Dialogs;
use super::header_bar::{CloseButtonProps, WindowTitleProps};
use super::kind::{Kind, Place};

/// The copy's progress, as Files shows a long one: what is copying where, the count, the
/// rate and the time left, a bar, the file under way, and Pause and Cancel.
///
/// When the destination already has a file, the copy stops and the question takes the
/// dialog's body: both live in one cell of the dialog's fixed size and cross-fade.
#[component]
pub fn CopyDialog(dialogs: Dialogs, place: Place) -> impl IntoView {
    let backup = dialogs.backup;
    let asking = move || backup.conflict.get().is_some();

    view! {
        column(class = "sd-copy") {
            box(class = "sd-head") {
                row(class = "sd-head__start") {}
                WindowTitle(place = place, title = Kind::Copy.title())
                row(class = "sd-head__end") { CloseButton(dialogs = dialogs, kind = Kind::Copy) }
            }
            box(class = "sd-copy__stack sd-stack") {
                CopyStatus(dialogs = dialogs, shown = Signal::derive_local(move || !asking()))
                ConflictPanel(dialogs = dialogs, shown = Signal::derive_local(asking))
            }
        }
    }
}
