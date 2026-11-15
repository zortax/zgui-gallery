use zgui::prelude::*;
use zgui::{component, view};

use super::dialog_layer::DialogLayerProps;
use super::dialogs::Dialogs;
use super::editor::EditorProps;
use super::kind::Kind;
use super::launcher_strip::LauncherStripProps;

/// A writing app with the system's dialogs: a file chooser to open and to save, a print
/// dialog, a backup's copy progress, the "Save changes?" alerts and an About box. The strip
/// under the editor opens each one, over the dimmed editor or in a window of its own.
#[component]
pub fn SystemDialogs() -> impl IntoView {
    install_stylesheet("block-system-dialogs", include_str!("block.css"));
    let dialogs = Dialogs::new();
    // A dialog in a window of its own belongs to this block, and goes with it.
    on_cleanup_local(move || {
        dialogs.window.try_with_value(|window| {
            if let Some(window) = window {
                window.close();
            }
        });
    });
    let dimmed = move || Kind::ALL.iter().any(|&kind| dialogs.in_page(kind));

    view! {
        box(class = "sd") {
            // While a dialog is up in the page, everything under it is out of reach of a
            // screen reader too, as it is of the pointer and of Tab.
            box(class = "sd__app", a11y:hidden = dimmed) {
                Editor(dialogs = dialogs)
                LauncherStrip(dialogs = dialogs)
            }
            for kind in move || Kind::ALL.to_vec(), key = |kind: &Kind| *kind {
                DialogLayer(dialogs = dialogs, kind = kind)
            }
        }
    }
}
