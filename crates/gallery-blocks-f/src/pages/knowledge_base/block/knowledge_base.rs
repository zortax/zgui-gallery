use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::editor_pane::EditorPaneProps;
use super::graph_pane::GraphPaneProps;
use super::kb::{Kb, Place};
use super::keys::on_key;
use super::side_pane::SidePaneProps;
use super::status_bar::StatusBarProps;
use super::switcher::QuickSwitcherProps;
use super::tab_strip::TabStripProps;
use super::vault_pane::VaultPaneProps;

/// A notes app in the manner of Obsidian: a vault of linked Markdown notes in a tree, tabs, an
/// editor with a live preview beside it, the outline, backlinks and tags of the open note, a
/// quick switcher and a graph of every link.
#[component]
pub fn KnowledgeBase() -> impl IntoView {
    install_stylesheet("block-knowledge-base", include_str!("block.css"));
    let kb = Kb::new();

    // Ctrl+P and the other shortcuts work from anywhere in the block, also before anything in
    // the window has focus: a window shortcut routes unfocused keys to the root. The guard is
    // renewed whenever the root is bound, and dropped with the component.
    let root = NodeRef::new();
    let shortcut = StoredValue::new_local(None::<WindowShortcut>);
    let register = RenderEffect::new(move |_| {
        if root.get().is_some() {
            shortcut.set_value(root.window_shortcut());
        }
    });
    on_cleanup_local(move || drop(register));
    let editing = move || matches!(kb.place.get(), Place::Note(_));

    view! {
        column(class = "kb", node_ref = root, on:key_down = move |ev| on_key(kb, ev)) {
            // The sidebars are as wide as the person drags them. Only the dividers change a
            // pane's width; nothing inside a pane ever does.
            ResizablePanelGroup(label = "Workspace", class = "kb-body") {
                ResizablePanel(default_size = 21.0, max_size = 34.0, min_pixels = 168.0, label = "Vault") {
                    VaultPane(kb = kb)
                }
                ResizableHandle(label = "Resize the vault")
                ResizablePanel(default_size = 55.0, min_pixels = 420.0, label = "Note") {
                    column(class = "kb-main") {
                        TabStrip(kb = kb)
                        // The graph and the editor share one cell and cross-fade, so switching
                        // between them moves nothing around them.
                        stack(class = "kb-stage") {
                            GraphPane(kb = kb, active = Signal::derive_local(move || !editing()))
                            EditorPane(kb = kb, active = Signal::derive_local(editing))
                        }
                    }
                }
                ResizableHandle(label = "Resize the note details")
                ResizablePanel(default_size = 24.0, max_size = 38.0, min_pixels = 180.0, label = "Note details") {
                    SidePane(kb = kb)
                }
            }
            StatusBar(kb = kb)
        }
        QuickSwitcher(kb = kb)
    }
}
