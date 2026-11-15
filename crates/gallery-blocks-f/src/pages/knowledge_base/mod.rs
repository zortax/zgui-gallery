//! The Knowledge Base block.

mod block;

use gallery_kit::prelude::*;
use zgui::prelude::*;
use zgui::{component, view};

use block::knowledge_base::KnowledgeBaseProps;

/// Builds the page.
pub(crate) fn render() -> AnyView {
    AnyView::new(view! { Page() })
}

const FILES: &[SourceFile] = sources![
    "block/knowledge_base.rs",
    "block/kb.rs",
    "block/nav.rs",
    "block/vault.rs",
    "block/index.rs",
    "block/keys.rs",
    "block/active_item.rs",
    "block/vault_pane.rs",
    "block/vault_tree.rs",
    "block/tree_row.rs",
    "block/tree_menu.rs",
    "block/rename_field.rs",
    "block/tool_button.rs",
    "block/tab_strip.rs",
    "block/note_tab.rs",
    "block/editor_pane.rs",
    "block/note_editor.rs",
    "block/preview.rs",
    "block/properties.rs",
    "block/preview_block.rs",
    "block/task_list.rs",
    "block/inlines.rs",
    "block/graph_pane.rs",
    "block/graph_node.rs",
    "block/graph_edge.rs",
    "block/side_pane.rs",
    "block/outline.rs",
    "block/backlinks.rs",
    "block/tag_list.rs",
    "block/switcher.rs",
    "block/switcher_row.rs",
    "block/status_bar.rs",
    "block/markdown.rs",
    "block/inline.rs",
    "block/scan.rs",
    "block/fuzzy.rs",
    "block/data.rs",
    "block/block.css",
];

#[component]
fn Page() -> impl IntoView {
    view! {
        DocPage(
            title = "Knowledge Base",
            lead = "Linked Markdown notes with a file tree, tabs, a quick switcher, a live preview, \
                    backlinks and a graph view.",
            trail = vec!["Blocks", "Productivity"],
            wide = true
        ) {
            Example(files = FILES, center = false, padded = false, height = "760px") {
                KnowledgeBase()
            }
            Section(title = "Built with") {
                row(class = "doc-row") {
                    PageLink(to = "ecosystem/editor") {"Editor"}
                    PageLink(to = "ecosystem/flow") {"Flow"}
                    PageLink(to = "resizable") {"Resizable"}
                    PageLink(to = "dialog") {"Dialog"}
                    PageLink(to = "tabs") {"Tabs"}
                    PageLink(to = "context-menu") {"Context Menu"}
                    PageLink(to = "toggle") {"Toggle"}
                    PageLink(to = "checkbox") {"Checkbox"}
                    PageLink(to = "input") {"Input"}
                    PageLink(to = "tooltip") {"Tooltip"}
                    PageLink(to = "kbd") {"Kbd"}
                    PageLink(to = "button") {"Button"}
                }
                Prose(text = "The editor is zgui-editor and the graph is zgui-flow. The preview \
                    is a small Markdown renderer that builds zgui elements; ticking a task edits \
                    the note's text.")
            }
        }
    }
}
