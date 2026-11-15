use zgui::prelude::*;
use zgui::vocab::NodeId;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::tree::{Shown, TREE_ROW};
use super::tree_menu::{TreeMenuProps, copy_name};
use super::tree_row::TreeRowProps;
use super::workbench::Workbench;

/// The tree itself, one tab stop: the arrows walk and open it, Enter types the selected name
/// into the console, Ctrl+C copies it.
///
/// Every row has a fixed height and is placed at `index × height` with a transform, keyed by
/// its node. Opening a node inserts rows, and the rows below slide down to make room rather
/// than jumping; the list keeps its scrollbar gutter, so its width never depends on its length.
#[component]
pub fn TreeList(bench: Workbench) -> impl IntoView {
    let tree = bench.tree;
    let toasts = use_toaster();
    let height = move || Some(format!("{}px", tree.rows.with(Vec::len) as f32 * TREE_ROW));
    let active = move || {
        let node = tree.current.get().and_then(|row| row.get());
        NodeId(node.map_or(0, |node| node.as_u64()))
    };

    view! {
        ContextMenu {
            ContextMenuTrigger(class = "sqlw-tree__area") {
                box(node_ref = tree.port, class = "sqlw-tree__port") {
                    box(
                        node_ref = tree.list,
                        class = "sqlw-tree",
                        tabindex = Focus::Sequential,
                        style:height = height,
                        a11y:role = {Role::Tree},
                        a11y:label = "Database objects",
                        a11y:active_descendant = active,
                        on:key_down = move |ev| {
                            let selected = tree.selected.get_untracked();
                            let handled = match &ev.key {
                                Key::Named(NamedKey::ArrowUp) => { tree.step(-1); true }
                                Key::Named(NamedKey::ArrowDown) => { tree.step(1); true }
                                Key::Named(NamedKey::ArrowLeft) => { tree.sideways(false); true }
                                Key::Named(NamedKey::ArrowRight) => { tree.sideways(true); true }
                                Key::Named(NamedKey::Home) => { tree.step(-10_000); true }
                                Key::Named(NamedKey::End) => { tree.step(10_000); true }
                                Key::Named(NamedKey::Enter) => match selected.map(|s| tree.entry(s)) {
                                    Some(entry) if entry.inserts() => { bench.insert(&entry.insert); true }
                                    Some(_) => { tree.toggle(selected.unwrap_or(0)); true }
                                    None => false,
                                },
                                key if ev.modifiers.control() && key.as_str().is_some_and(|k| k.eq_ignore_ascii_case("c")) => {
                                    selected.map(|s| copy_name(&tree.entry(s), toasts)).is_some()
                                }
                                _ => false,
                            };
                            if handled {
                                ev.prevent_default();
                                ev.stop_propagation();
                            }
                        }
                    ) {
                        for shown in move || tree.rows.get(), key = |s: &Shown| s.entry {
                            TreeRow(bench = bench, entry = shown.entry)
                        }
                    }
                }
            }
            ContextMenuContent(class = "sqlw-menu") {
                TreeMenu(bench = bench)
            }
        }
    }
}
