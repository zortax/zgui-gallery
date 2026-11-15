//! The Keymap Editor block.

mod block;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use block::keymap_editor::KeymapEditorProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const FILES: &[SourceFile] = sources![
    "block/keymap_editor.rs",
    "block/keymap.rs",
    "block/edit.rs",
    "block/clash.rs",
    "block/navigate.rs",
    "block/lights.rs",
    "block/listing.rs",
    "block/title_bar.rs",
    "block/keyboard_pane.rs",
    "block/board.rs",
    "block/keycap.rs",
    "block/legend.rs",
    "block/inspector.rs",
    "block/inspector_item.rs",
    "block/toolbar.rs",
    "block/search_field.rs",
    "block/table.rs",
    "block/table_body.rs",
    "block/table_empty.rs",
    "block/table_head.rs",
    "block/table_keys.rs",
    "block/table_row.rs",
    "block/recorder.rs",
    "block/row_menu.rs",
    "block/message_line.rs",
    "block/chord_chips.rs",
    "block/highlighted.rs",
    "block/active_item.rs",
    "block/chord.rs",
    "block/layout.rs",
    "block/fuzzy.rs",
    "block/model.rs",
    "block/data.rs",
    "block/block.css",
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Keymap Editor",
            lead = "A code editor's keybindings above a drawn keyboard that lights up as you type. \
                    Search by name or keystroke, re-record a binding in place, reset or undo.",
            trail = vec!["Blocks", "System"],
            wide = true
        ) {
            Example(files = FILES, center = false, padded = false, height = "780px") {
                KeymapEditor()
            }
            Section(title = "Built with") {
                row(class = "doc-row") {
                    PageLink(to = "kbd") {"Kbd"}
                    PageLink(to = "toggle-group") {"Toggle Group"}
                    PageLink(to = "toggle") {"Toggle"}
                    PageLink(to = "switch") {"Switch"}
                    PageLink(to = "input-group") {"Input Group"}
                    PageLink(to = "context-menu") {"Context Menu"}
                    PageLink(to = "virtual-list") {"Virtual List"}
                    PageLink(to = "badge") {"Badge"}
                    PageLink(to = "tooltip") {"Tooltip"}
                    PageLink(to = "button") {"Button"}
                }
                Prose(text = "The block listens to `key_down` and `key_up` in the capture phase, \
                    so keys light up before the focused control handles them.")
            }
        }
    }
}
