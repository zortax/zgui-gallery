use std::collections::HashMap;

use zgui::geom::{DevicePx, Point};
use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::vocab::NodeId;
use zgui::{component, view};

use super::client::Client;
use super::list_head::ListHeadProps;
use super::transfer_menu::TransferMenuProps;
use super::transfer_row::{ROW_H, TransferRowProps};

/// The header's height, in CSS pixels, as `block.css` sets it.
const HEAD_H: f32 = 32.0;

/// Every transfer, as rows of one fixed height placed by `transform`.
///
/// One row is mounted per transfer and stays mounted: sorting, filtering and removing only
/// change where a row is placed and whether it shows, so rows slide and fade instead of being
/// rebuilt in a new place.
#[component]
pub fn TransferList(client: Client) -> impl IntoView {
    let port = client.port;
    let nodes = StoredValue::new_local(HashMap::<u32, NodeRef>::new());
    let node_of = move |id: u32| nodes.with_value(|n| n.get(&id).copied());
    let node_for = move |id: u32| {
        node_of(id).unwrap_or_else(|| {
            let node = NodeRef::new();
            nodes.update_value(|n| {
                n.insert(id, node);
            });
            node
        })
    };
    let height = move || Some(format!("{}px", client.rows.with(Vec::len) as f32 * ROW_H));
    // The ruler is as wide as every column needs at the list's type size. When the list is
    // narrower than that (large type, a narrow window), the peers and ratio columns step aside
    // instead of the names being crushed or the list scrolling sideways. Both are in the
    // detail pane too; the queue position stays, since the list opens sorted by it.
    let ruler = NodeRef::new();
    let need = ruler.observe_border_size();
    let have = port.observe_border_size();
    let compact = move || match (need.get(), have.get()) {
        (Some(need), Some(have)) => (need.width.0 > have.width.0).then(|| "true".to_owned()),
        _ => None,
    };
    let empty = move || client.rows.with(Vec::is_empty);

    // What the port shows now, in CSS pixels: how far down it is scrolled, and the room under
    // the header.
    let window = move || {
        let (scale, position) = (port.scale(), port.scroll_position());
        let top = position.offset.y.0 / scale;
        (top, position.scrollport.height.0 / scale - HEAD_H)
    };
    let in_view = move |slot: usize| {
        let (top, room) = window();
        let y = slot as f32 * ROW_H;
        y >= top && y + ROW_H <= top + room
    };
    // Scrolls the least that brings the selected row wholly into view.
    let reveal = move || {
        let Some(slot) = client
            .selected
            .get_untracked()
            .and_then(|id| client.slot_of(id))
            .filter(|slot| !in_view(*slot))
        else {
            return;
        };
        let (top, room) = window();
        let y = slot as f32 * ROW_H;
        let target = if y < top { y } else { y + ROW_H - room };
        let offset = Point::new(DevicePx(0.0), DevicePx(target.max(0.0) * port.scale()));
        port.scroll_to(ScrollTarget::Offset(offset), ScrollBehavior::Smooth);
    };
    // A new selection is brought into view: one made by Add, by Remove or from the keys. A
    // live sort that moves the selected row carries the list with it, when the row was in
    // view, so the selection never slides out of sight; one out of view is left there.
    let follow = RenderEffect::new(move |was: Option<Option<(u32, usize)>>| {
        let now = client
            .selected
            .get()
            .and_then(|id| client.slot_of(id).map(|slot| (id, slot)));
        match (was, now) {
            (Some(Some((id, from))), Some((same, to))) if id == same => {
                if from != to && in_view(from) {
                    reveal();
                }
            }
            (Some(_), Some(_)) => reveal(),
            _ => {}
        }
        now
    });
    on_cleanup_local(move || drop(follow));

    let on_key = move |ev: &mut EventCx<'_, events::KeyDown>| {
        let selected = client.selected.get_untracked();
        match &ev.key {
            Key::Named(NamedKey::ArrowDown) => client.step_selection(1),
            Key::Named(NamedKey::ArrowUp) => client.step_selection(-1),
            Key::Named(NamedKey::PageDown) => client.step_selection(8),
            Key::Named(NamedKey::PageUp) => client.step_selection(-8),
            Key::Named(NamedKey::Home) => client.step_selection(isize::MIN / 2),
            Key::Named(NamedKey::End) => client.step_selection(isize::MAX / 2),
            Key::Named(NamedKey::Space) => match selected {
                Some(id) => client.toggle(id),
                None => return,
            },
            Key::Named(NamedKey::Delete) => match selected {
                Some(id) => client.ask_remove(id),
                None => return,
            },
            Key::Named(NamedKey::Escape) => client.selected.set(None),
            _ => return,
        }
        ev.prevent_default();
    };

    // The list keeps the focus while the arrows walk the rows, so the selected row is named to
    // a screen reader as the active descendant.
    let active = move || {
        let node = client
            .selected
            .get()
            .and_then(node_of)
            .and_then(|n| n.get());
        NodeId(node.map_or(0, |node| node.as_u64()))
    };

    view! {
        box(
            class = "xfer-list",
            tabindex = Focus::Sequential,
            a11y:role = {Role::Grid},
            a11y:label = "Transfers",
            a11y:active_descendant = active,
            attr:data-compact = compact,
            on:key_down = on_key
        ) {
            box(class = "xfer-list__ruler", node_ref = ruler) {}
            // `overflow-y: scroll` keeps the scrollbar's gutter even when a filter leaves a
            // few rows, so the columns never shift sideways.
            box(class = "xfer-list__scroll", node_ref = port) {
                ListHead(client = client)
                TransferMenu(client = client) {
                    box(class = "xfer-list__rows", style:height = height) {
                        for id in move || client.ids.get(), key = |id: &u32| *id {
                            TransferRow(client = client, id = id, node = node_for(id))
                        }
                    }
                }
            }
            // Floats over the rows, so the list keeps its frame when nothing matches.
            column(class = "xfer-list__empty", attr:data-shown = move || empty().then(|| "true".to_owned())) {
                text(class = "xfer-list__empty-title") {"No transfers match"}
                text(class = "xfer-list__empty-hint") {"Choose another status, category or tracker, or clear the filter."}
            }
        }
    }
}
