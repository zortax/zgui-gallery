use zgui::prelude::*;
use zgui::vocab::NodeId;
use zgui::{component, view};

use super::tree::{Node, TREE_ROW};
use super::tree_row::TreeRowProps;
use super::workspace::Workspace;

/// The requests of the collection in their folders, one tab stop: the arrows walk it and open
/// and close folders, Enter opens a request in its tab.
///
/// Every row has a fixed height and is placed at `index × height` with a transform, keyed by
/// its node. Opening a folder inserts rows, and the rows below slide down to make room rather
/// than jumping; the port keeps its scrollbar gutter, so its width never depends on its length.
#[component]
pub fn CollectionTree(ws: Workspace) -> impl IntoView {
    let tree = ws.tree;
    let height = move || Some(format!("{}px", tree.rows.with(Vec::len) as f32 * TREE_ROW));
    // Each row reports its node handle when it is the selected one, for `active_descendant`.
    let current = RwSignal::new_local(None::<NodeRef>);
    let active = move || {
        let node = current.get().and_then(|row| row.get());
        NodeId(node.map_or(0, |node| node.as_u64()))
    };
    let enter = move || match tree.selected.get_untracked() {
        Node::Folder(f) => tree.toggle(f),
        Node::Request(id) => ws.open_tab(id),
    };

    view! {
        box(node_ref = tree.port, class = "apic-tree__port") {
            box(
                node_ref = tree.list,
                class = "apic-tree",
                tabindex = Focus::Sequential,
                style:height = height,
                a11y:role = {Role::Tree},
                a11y:label = "Requests of the collection",
                a11y:active_descendant = active,
                on:key_down = move |ev| {
                    if ev.modifiers.control() {
                        return;
                    }
                    let handled = match &ev.key {
                        Key::Named(NamedKey::ArrowUp) => { tree.step(-1); true }
                        Key::Named(NamedKey::ArrowDown) => { tree.step(1); true }
                        Key::Named(NamedKey::ArrowLeft) => { tree.sideways(false); true }
                        Key::Named(NamedKey::ArrowRight) => { tree.sideways(true); true }
                        Key::Named(NamedKey::Home) => { tree.step(-1000); true }
                        Key::Named(NamedKey::End) => { tree.step(1000); true }
                        Key::Named(NamedKey::Enter | NamedKey::Space) => { enter(); true }
                        _ => false,
                    };
                    if handled {
                        ev.prevent_default();
                        ev.stop_propagation();
                    }
                }
            ) {
                for node in move || tree.rows.get(), key = |n: &Node| *n {
                    TreeRow(ws = ws, node = node, current = current)
                }
            }
        }
    }
}
