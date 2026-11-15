use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::dialogs::Dialogs;
use super::fs::name_of;

/// The question saving over a file asks first: an `AlertDialog`, modal over the chooser. A
/// press outside it does not count as an answer; Escape and Cancel go back to the chooser,
/// with the focus on Save again.
#[component]
pub fn OverwriteAlert(dialogs: Dialogs) -> impl IntoView {
    let chooser = dialogs.chooser;
    let open = Binding::controlled(
        Signal::derive_local(move || chooser.confirm.get()),
        move |open: bool| chooser.confirm.set(open),
    );
    let name = move || chooser.name.get().trim().to_owned();
    let folder = move || name_of(chooser.place.get());

    view! {
        AlertDialog(open = open) {
            AlertDialogContent(class = "sd-overwrite") {
                AlertDialogHeader {
                    AlertDialogMedia { Lucide(icon = lucide::TRIANGLE_ALERT) }
                    AlertDialogTitle {{move || format!("Replace “{}”?", name())}}
                    AlertDialogDescription {
                        {move || format!(
                            "A file with this name already exists in “{}”. Replacing it overwrites \
                             what it holds.",
                            folder()
                        )}
                    }
                }
                AlertDialogFooter {
                    AlertDialogCancel(class = "sd-overwrite__cancel") {"Cancel"}
                    AlertDialogAction(variant = ButtonVariant::Destructive, class = "sd-overwrite__replace", on:click = move |_| dialogs.replace()) {
                        "Replace"
                    }
                }
            }
        }
    }
}
