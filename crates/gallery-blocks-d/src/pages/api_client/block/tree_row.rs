use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::{component, view};

use super::data::{FOLDERS, REQUESTS};
use super::method_chip::MethodChipProps;
use super::tree::{Node, TREE_ROW};
use super::workspace::Workspace;

/// One row of the collection, placed at its index with a transform so that it slides when a
/// folder above it opens or closes. A folder opens and closes on a press; a request opens in
/// its tab, or shows the tab it already has.
#[component]
pub fn TreeRow(
    ws: Workspace,
    node: Node,
    current: RwSignal<Option<NodeRef>, LocalStorage>,
) -> impl IntoView {
    let tree = ws.tree;
    let place = move || {
        let at = tree.position(node).unwrap_or(0);
        Some(format!("translateY({}px)", at as f32 * TREE_ROW))
    };
    let selected = move || tree.selected.get() == node;
    let on = |yes: bool| yes.then(|| "true".to_owned());

    let handle = NodeRef::new();
    let named = RenderEffect::new(move |_| {
        if selected() {
            current.set(Some(handle));
        }
    });
    on_cleanup_local(move || {
        drop(named);
        if current.get_untracked() == Some(handle) {
            current.set(None);
        }
    });

    let press = move || {
        tree.selected.set(node);
        match node {
            Node::Folder(f) => tree.toggle(f),
            Node::Request(id) => ws.open_tab(id),
        }
    };

    let (label, body, expandable) = match node {
        Node::Folder(f) => {
            let count = REQUESTS.iter().filter(|r| r.folder == f).count();
            let open = move || tree.is_open(f);
            let body = view! {
                box(class = "apic-node__chevron", attr:data-open = move || on(open())) {
                    Lucide(icon = lucide::CHEVRON_RIGHT, size = IconSize::Sm)
                }
                box(class = "apic-node__folder") {
                    Lucide(icon = lucide::FOLDER, size = IconSize::Sm)
                }
                text(class = "apic-node__label") {{FOLDERS[f]}}
                text(class = "apic-node__count") {{count.to_string()}}
            };
            let expandable = Attrs::new().a11y_from(A11yBinding::unspecified().expanded(open));
            (
                format!("{}, {count} requests", FOLDERS[f]),
                AnyView::new(body),
                expandable,
            )
        }
        Node::Request(id) => {
            let request = ws.request(id);
            let open_in_tab = move || ws.open.with(|o| o.contains(&id));
            let body = view! {
                MethodChip(method = request.method)
                text(class = "apic-node__label") {{request.name()}}
                box(class = "apic-node__open", attr:data-on = move || on(open_in_tab()))
            };
            let label = format!("{} {}", request.def().method.as_str(), request.name());
            (label, AnyView::new(body), Attrs::new())
        }
    };
    let depth = if matches!(node, Node::Folder(_)) {
        "0"
    } else {
        "1"
    };

    view! {
        row(
            node_ref = handle,
            class = "apic-node",
            attr:data-depth = depth,
            style:transform = place,
            attr:data-selected = move || on(selected()),
            a11y:role = {Role::TreeItem},
            a11y:label = label,
            a11y:selected = move || selected(),
            {..expandable},
            on:pointer_down = move |ev| {
                if ev.button == Some(PointerButton::Primary) {
                    press();
                }
            }
        ) {
            {body}
        }
    }
}
