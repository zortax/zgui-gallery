use zgui::prelude::*;
use zgui::{component, view};

use super::about_dialog::AboutDialogProps;
use super::copy_dialog::CopyDialogProps;
use super::dialogs::Dialogs;
use super::file_chooser::FileChooserProps;
use super::kind::{Kind, Place};
use super::print_dialog::PrintDialogProps;
use super::unsaved_alert::UnsavedAlertProps;

/// The dialog itself, wherever it is shown: the page's layer and its own window both build
/// this, so the two are the same dialog on the same state.
#[component]
pub fn DialogBody(dialogs: Dialogs, kind: Kind, place: Place) -> impl IntoView {
    match kind {
        Kind::Open | Kind::Save => {
            AnyView::new(view! { FileChooser(dialogs = dialogs, kind = kind, place = place) })
        }
        Kind::Print => AnyView::new(view! { PrintDialog(dialogs = dialogs, place = place) }),
        Kind::Copy => AnyView::new(view! { CopyDialog(dialogs = dialogs, place = place) }),
        Kind::Close | Kind::Quit => {
            AnyView::new(view! { UnsavedAlert(dialogs = dialogs, kind = kind, place = place) })
        }
        Kind::About => AnyView::new(view! { AboutDialog(dialogs = dialogs, place = place) }),
    }
}
