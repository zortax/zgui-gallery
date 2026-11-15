use std::collections::HashSet;

use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::geometry::px;

/// The height of one row.
const ROW: f32 = 24.0;

/// One row of a tree, listed after its parent and before its parent's next sibling.
#[derive(Clone, PartialEq, Debug)]
pub struct TreeItem {
    pub id: u32,
    pub parent: Option<u32>,
    pub label: &'static str,
    pub icon: &'static str,
    pub note: Option<&'static str>,
}

/// Where each row goes: its slot among the rows that show, and whether it shows. A row inside a
/// closed folder takes the slot of the nearest row above it that shows, so closing a folder
/// slides its rows up under it as they fade, and opening it slides them back out.
fn arrange(items: &[TreeItem], open: &HashSet<u32>) -> Vec<(usize, bool)> {
    let mut out: Vec<(usize, bool)> = Vec::with_capacity(items.len());
    let mut next = 0;
    for item in items {
        let parent = item
            .parent
            .and_then(|p| items.iter().position(|i| i.id == p));
        let shows = parent.is_none_or(|p| out[p].1 && open.contains(&items[p].id));
        if shows {
            out.push((next, true));
            next += 1;
        } else {
            let slot = parent.map_or(0, |p| out[p].0);
            out.push((slot, false));
        }
    }
    out
}

/// A tree of fixed-height rows, all mounted, each placed with `translateY`. Opening and closing
/// slide the rows below, and nothing is added to or taken from the document. It is one tab stop:
/// the arrow keys move the selection, open and close, and Enter opens the selected row.
#[component]
pub fn TreeList(
    items: Vec<TreeItem>,
    open: RwSignal<HashSet<u32>, LocalStorage>,
    selected: Signal<u32, LocalStorage>,
    on_select: UnsyncCallback<u32>,
    on_activate: UnsyncCallback<u32>,
    label: &'static str,
    #[prop(into, default = Signal::stored_local(Vec::new()))] muted: Signal<Vec<u32>, LocalStorage>,
) -> impl IntoView {
    let slots = {
        let items = items.clone();
        Memo::new(move |_| open.with(|open| arrange(&items, open)))
    };
    let parents: Vec<Option<u32>> = items.iter().map(|i| i.parent).collect();
    let folders: Vec<bool> = items.iter().map(|i| parents_of(&items, i.id)).collect();
    let shown = move || slots.with(|s| s.iter().filter(|(_, on)| *on).count());
    let nodes: Vec<NodeRef> = items.iter().map(|_| NodeRef::new()).collect();
    let rows: Vec<AnyView> = items
        .iter()
        .enumerate()
        .map(|(index, item)| {
            let depth = depth(&parents, &items, index);
            let item = item.clone();
            let id = item.id;
            let folder = folders[index];
            let node = nodes[index];
            let slot = move || slots.with(|s| s[index]);
            let on = |yes: bool| yes.then(|| "true".to_owned());
            AnyView::new(view! {
                row(
                    node_ref = node,
                    class = "dockw-tree__row",
                    style:transform = move || Some(format!("translateY({})", px(slot().0 as f32 * ROW))),
                    style:padding-left = px(6.0 + depth as f32 * 14.0),
                    attr:data-shown = move || on(slot().1),
                    attr:data-selected = move || on(selected.get() == id),
                    attr:data-muted = move || on(muted.with(|m| m.contains(&id))),
                    on:pointer_down = move |ev| {
                        if ev.button == Some(PointerButton::Primary) {
                            on_select.run(id);
                        }
                    },
                    on:double_click = move |_| on_activate.run(id)
                ) {
                    box(
                        class = "dockw-tree__chevron",
                        attr:data-folder = on(folder),
                        attr:data-open = move || on(open.with(|o| o.contains(&id))),
                        on:pointer_down = move |ev| {
                            if folder {
                                ev.stop_propagation();
                                toggle(open, id);
                            }
                        }
                    ) {
                        Lucide(icon = lucide::CHEVRON_RIGHT, size = IconSize::Sm)
                    }
                    Lucide(icon = item.icon, size = IconSize::Sm, class = "dockw-tree__icon")
                    text(class = "dockw-tree__label") {{item.label}}
                    {item.note.map(|note| view! { text(class = "dockw-tree__note") {{note}} }.into_view())}
                }
            })
        })
        .collect();

    let key_items = items.clone();
    let on_key = move |ev: &mut EventCx<'_, events::KeyDown>| {
        let at = key_items
            .iter()
            .position(|i| i.id == selected.get_untracked())
            .unwrap_or(0);
        let visible: Vec<usize> =
            slots.with_untracked(|s| (0..s.len()).filter(|i| s[*i].1).collect());
        let here = visible.iter().position(|i| *i == at).unwrap_or(0);
        let id = key_items[at].id;
        let folder = parents_of(&key_items, id);
        let is_open = open.with_untracked(|o| o.contains(&id));
        let target = match &ev.key {
            Key::Named(NamedKey::ArrowUp) => here.checked_sub(1).map(|i| visible[i]),
            Key::Named(NamedKey::ArrowDown) => visible.get(here + 1).copied(),
            Key::Named(NamedKey::ArrowLeft) if folder && is_open => {
                toggle(open, id);
                None
            }
            Key::Named(NamedKey::ArrowLeft) => key_items[at]
                .parent
                .and_then(|p| key_items.iter().position(|i| i.id == p)),
            Key::Named(NamedKey::ArrowRight) if folder && !is_open => {
                toggle(open, id);
                None
            }
            Key::Named(NamedKey::ArrowRight) => visible.get(here + 1).copied().filter(|_| folder),
            Key::Named(NamedKey::Enter) => {
                on_activate.run(id);
                None
            }
            _ => return,
        };
        ev.prevent_default();
        ev.stop_propagation();
        if let Some(index) = target {
            on_select.run(key_items[index].id);
            nodes[index].scroll_to(ScrollTarget::IntoView, ScrollBehavior::Smooth);
        }
    };

    view! {
        box(class = "dockw-tree", tabindex = Focus::Sequential, a11y:role = {Role::Tree}, a11y:label = label, on:key_down = on_key) {
            box(class = "dockw-tree__rows", style:height = move || Some(px(shown() as f32 * ROW + 6.0))) {
                {rows}
            }
        }
    }
}

fn toggle(open: RwSignal<HashSet<u32>, LocalStorage>, id: u32) {
    open.update(|o| {
        if !o.remove(&id) {
            o.insert(id);
        }
    });
}

fn parents_of(items: &[TreeItem], id: u32) -> bool {
    items.iter().any(|i| i.parent == Some(id))
}

fn depth(parents: &[Option<u32>], items: &[TreeItem], index: usize) -> usize {
    let mut depth = 0;
    let mut up = parents[index];
    while let Some(p) = up {
        depth += 1;
        up = items
            .iter()
            .position(|i| i.id == p)
            .and_then(|i| parents[i]);
    }
    depth
}
