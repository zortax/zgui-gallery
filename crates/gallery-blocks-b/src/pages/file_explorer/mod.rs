//! The File Explorer block.

mod block;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use block::explorer::ExplorerProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const FILES: &[SourceFile] = sources![
    "block/explorer.rs",
    "block/files.rs",
    "block/toolbar.rs",
    "block/path_breadcrumb.rs",
    "block/path_step.rs",
    "block/folder_tree.rs",
    "block/folder_node.rs",
    "block/file_view.rs",
    "block/file_item.rs",
    "block/file_icon.rs",
    "block/file_name.rs",
    "block/rename_field.rs",
    "block/item_menu.rs",
    "block/empty_folder.rs",
    "block/details_panel.rs",
    "block/entry_details.rs",
    "block/status_bar.rs",
    "block/data.rs",
    "block/block.css",
];

const KEYS: &[KeyDoc] = &[
    KeyDoc {
        keys: &["←", "→", "↑", "↓"],
        action: "Moves the selection through the open folder.",
    },
    KeyDoc {
        keys: &["Enter"],
        action: "Opens the selected folder.",
    },
    KeyDoc {
        keys: &["F2"],
        action: "Renames the selection. Enter keeps the name, Escape cancels.",
    },
    KeyDoc {
        keys: &["Delete"],
        action: "Deletes the selection.",
    },
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "File Explorer",
            lead = "A folder tree, a breadcrumb, a grid or list view, a context menu per item and \
                a details panel.",
            trail = vec!["Blocks", "Application"],
            wide = true
        ) {
            Example(files = FILES, center = false, padded = false, height = "720px") {
                Explorer()
            }
            Section(title = "Keyboard") {
                KeyboardTable(keys = KEYS)
            }
            Section(title = "Built with") {
                row(class = "doc-row") {
                    PageLink(to = "collapsible") {"Collapsible"}
                    PageLink(to = "breadcrumb") {"Breadcrumb"}
                    PageLink(to = "toggle-group") {"Toggle Group"}
                    PageLink(to = "context-menu") {"Context Menu"}
                    PageLink(to = "empty") {"Empty"}
                    PageLink(to = "progress") {"Progress"}
                }
                Prose(text = "The tree is a `FolderNode` that renders itself for each subfolder \
                    inside a `CollapsibleContent`. It returns `AnyView` to give the recursion a \
                    concrete type.")
            }
        }
    }
}
