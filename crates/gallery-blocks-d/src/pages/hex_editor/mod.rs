//! The Hex Editor block.

mod block;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use block::hex_editor::HexEditorProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const FILES: &[SourceFile] = sources![
    "block/hex_editor.rs",
    "block/doc.rs",
    "block/caret.rs",
    "block/editing.rs",
    "block/keys.rs",
    "block/toolbar.rs",
    "block/find_field.rs",
    "block/structure_tree.rs",
    "block/structure_chunk.rs",
    "block/structure_field.rs",
    "block/hex_grid.rs",
    "block/hex_row.rs",
    "block/line.rs",
    "block/hex_byte.rs",
    "block/text_byte.rs",
    "block/inspector.rs",
    "block/inspector_row.rs",
    "block/goto_dialog.rs",
    "block/status_bar.rs",
    "block/decode.rs",
    "block/data.rs",
    "block/png.rs",
    "block/template.rs",
    "block/block.css",
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Hex Editor",
            lead = "A hex editor open on a PNG file, with hex and text columns, a chunk structure \
                    tree, a data inspector, overwrite editing with undo, find and go-to.",
            trail = vec!["Blocks", "Developer"],
            wide = true
        ) {
            Example(files = FILES, center = false, padded = false, height = "760px") {
                HexEditor()
            }
            Section(title = "Built with") {
                row(class = "doc-row") {
                    PageLink(to = "virtual-list") {"Virtual List"}
                    PageLink(to = "collapsible") {"Collapsible"}
                    PageLink(to = "dialog") {"Dialog"}
                    PageLink(to = "input-group") {"Input Group"}
                    PageLink(to = "toggle-group") {"Toggle Group"}
                    PageLink(to = "switch") {"Switch"}
                    PageLink(to = "toggle") {"Toggle"}
                    PageLink(to = "tooltip") {"Tooltip"}
                    PageLink(to = "button-group") {"Button Group"}
                    PageLink(to = "kbd") {"Kbd"}
                }
                Prose(text = "The grid is a `VirtualList`. Each row reads the document through its own \
                    memos, so moving the caret restyles only the rows it touches.")
            }
        }
    }
}
