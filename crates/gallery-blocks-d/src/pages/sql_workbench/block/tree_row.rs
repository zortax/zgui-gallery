use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};

use super::tree::TREE_ROW;
use super::tree_icon::TreeIconProps;
use super::workbench::Workbench;

/// One node of the explorer, placed at its row with a transform so that it slides when rows
/// open or close above it. A double-click on an object types its name into the console; on a
/// schema or a folder it opens or closes it.
#[component]
pub fn TreeRow(bench: Workbench, entry: usize) -> impl IntoView {
    let tree = bench.tree;
    let node_entry = tree.entry(entry);
    let place = move || {
        let at = tree.position(entry).unwrap_or(0);
        Some(format!("translateY({}px)", at as f32 * TREE_ROW))
    };
    let open = move || {
        tree.rows
            .with(|r| r.iter().any(|s| s.entry == entry && s.open))
    };
    let selected = move || tree.selected.get() == Some(entry);
    let on = |yes: bool| yes.then(|| "true".to_owned());

    let node = NodeRef::new();
    let named = RenderEffect::new(move |_| tree.mark_row(node, selected()));
    on_cleanup_local(move || {
        drop(named);
        tree.mark_row(node, false);
    });

    let inserts = node_entry.inserts();
    let insert = node_entry.insert.clone();
    let has_children = node_entry.has_children;
    // Only a node that has children is announced as expanded or collapsed.
    let expandable = if has_children {
        Attrs::new().a11y_from(A11yBinding::unspecified().expanded(open))
    } else {
        Attrs::new()
    };

    view! {
        row(
            node_ref = node,
            class = "sqlw-node",
            var:--sqlw-depth = {node_entry.depth.to_string()},
            style:transform = place,
            attr:data-selected = move || on(selected()),
            attr:data-open = move || on(open()),
            attr:data-parent = {on(has_children)},
            a11y:role = {Role::TreeItem},
            a11y:label = {format!("{} {}", node_entry.label, node_entry.detail)},
            a11y:selected = move || selected(),
            {..expandable},
            on:pointer_down = move |ev| {
                // A secondary press selects too, so the context menu acts on what it points at.
                if ev.primary || ev.button == Some(PointerButton::Secondary) {
                    tree.selected.set(Some(entry));
                }
            },
            on:double_click = move |_| {
                if inserts {
                    bench.insert(&insert);
                } else {
                    tree.toggle(entry);
                }
            }
        ) {
            box(
                class = "sqlw-node__chevron",
                on:click = move |ev| {
                    tree.toggle(entry);
                    ev.stop_propagation();
                }
            ) {
                Lucide(icon = lucide::CHEVRON_RIGHT, size = IconSize::Sm)
            }
            TreeIcon(kind = node_entry.kind)
            text(class = "sqlw-node__label") {{node_entry.label.clone()}}
            text(class = "sqlw-node__detail") {{node_entry.detail.clone()}}
        }
    }
}
