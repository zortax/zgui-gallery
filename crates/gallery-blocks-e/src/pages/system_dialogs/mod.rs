//! The System Dialogs block.

mod block;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use block::system_dialogs::SystemDialogsProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const FILES: &[SourceFile] = sources![
    "block/system_dialogs.rs",
    "block/dialogs.rs",
    "block/kind.rs",
    "block/dialog_layer.rs",
    "block/window.rs",
    "block/dialog_body.rs",
    "block/header_bar.rs",
    "block/launcher_strip.rs",
    "block/editor.rs",
    "block/document_list.rs",
    "block/document_text.rs",
    "block/file_chooser.rs",
    "block/chooser.rs",
    "block/choosing.rs",
    "block/chooser_toolbar.rs",
    "block/path_bar.rs",
    "block/places.rs",
    "block/file_list.rs",
    "block/list_header.rs",
    "block/file_row.rs",
    "block/file_icon.rs",
    "block/preview_pane.rs",
    "block/thumbnail.rs",
    "block/chooser_footer.rs",
    "block/overwrite_alert.rs",
    "block/fs.rs",
    "block/files.rs",
    "block/home_folder.rs",
    "block/print_dialog.rs",
    "block/print.rs",
    "block/printing.rs",
    "block/print_settings.rs",
    "block/layout_settings.rs",
    "block/print_preview.rs",
    "block/sheet_layout.rs",
    "block/mini_page.rs",
    "block/print_progress.rs",
    "block/copy_dialog.rs",
    "block/backup.rs",
    "block/copy_status.rs",
    "block/conflict_panel.rs",
    "block/unsaved_alert.rs",
    "block/unsaved.rs",
    "block/unsaved_row.rs",
    "block/about_dialog.rs",
    "block/about_panels.rs",
    "block/format.rs",
    "block/data.rs",
    "block/block.css",
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "System Dialogs",
            lead = "A file chooser, a print dialog with a live preview, copy progress, a \"Save \
                    changes?\" alert and an About box, shown in the page or in a separate \
                    window.",
            trail = vec!["Blocks", "Desktop"],
            wide = true
        ) {
            Example(files = FILES, center = false, padded = false, height = "760px") {
                SystemDialogs()
            }
            Section(title = "Built with") {
                row(class = "doc-row") {
                    PageLink(to = "alert-dialog") {"Alert Dialog"}
                    PageLink(to = "select") {"Select"}
                    PageLink(to = "tabs") {"Tabs"}
                    PageLink(to = "toggle-group") {"Toggle Group"}
                    PageLink(to = "radio-group") {"Radio Group"}
                    PageLink(to = "slider") {"Slider"}
                    PageLink(to = "checkbox") {"Checkbox"}
                    PageLink(to = "switch") {"Switch"}
                    PageLink(to = "progress") {"Progress"}
                    PageLink(to = "input") {"Input"}
                    PageLink(to = "button") {"Button"}
                }
                Prose(text = "With **Open as window** on, `use_windows().open(…)` shows the same \
                    dialog body in a separate window without decorations. The dialog's header \
                    calls `move_drag_handler`.")
            }
        }
    }
}
