use zgui::geom::{DevicePx, Point};
use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui::vocab::NodeId;
use zgui::{component, view};

use super::data::PROCESSES;
use super::monitor::Monitor;
use super::process_menu::ProcessMenuProps;
use super::process_row::{ProcessRowProps, ROW_HEIGHT};
use super::table_header::{HEADER_HEIGHT, TableHeaderProps};

/// Every process, as rows of one fixed height placed by `transform`.
///
/// One row is mounted per process and stays mounted: reordering, filtering and ending only
/// change where a row is placed and whether it shows, so rows slide and fade instead of
/// being rebuilt in a new place.
#[component]
pub fn ProcessTable(monitor: Monitor) -> impl IntoView {
    let scroller = NodeRef::new();
    let nodes =
        StoredValue::new_local(PROCESSES.iter().map(|_| NodeRef::new()).collect::<Vec<_>>());
    let all = move || (0..PROCESSES.len()).collect::<Vec<_>>();
    let height = move || {
        Some(format!(
            "{}px",
            monitor.rows.with(Vec::len) as f32 * ROW_HEIGHT
        ))
    };
    let slot_of = move |pid: u32| {
        monitor
            .rows
            .with(|rows| rows.iter().position(|s| PROCESSES[s.index].pid == pid))
    };

    // Whether a row is wholly inside the scrollport, and scrolling the least that makes it so.
    let port = move || {
        let (scale, position) = (scroller.scale(), scroller.scroll_position());
        let top = position.offset.y.0 / scale;
        (top, position.scrollport.height.0 / scale - HEADER_HEIGHT)
    };
    let in_view = move |slot: usize| {
        let ((top, height), y) = (port(), slot as f32 * ROW_HEIGHT);
        y >= top - 1.0 && y + ROW_HEIGHT <= top + height + 1.0
    };
    let reveal = move |slot: usize| {
        let ((top, height), y) = (port(), slot as f32 * ROW_HEIGHT);
        if in_view(slot) {
            return;
        }
        let target = if y < top { y } else { y + ROW_HEIGHT - height };
        let offset = Point::new(DevicePx(0.0), DevicePx(target.max(0.0) * scroller.scale()));
        scroller.scroll_to(ScrollTarget::Offset(offset), ScrollBehavior::Smooth);
    };

    // When the rows reorder, a selected row that was in view stays in view. One the user has
    // scrolled away from is left where it is.
    let last_slot = StoredValue::new(None::<usize>);
    let follow = RenderEffect::new(move |_| {
        let slot = monitor.selected.get().and_then(slot_of);
        let before = last_slot.get_value();
        last_slot.set_value(slot);
        if let (Some(slot), Some(before)) = (slot, before)
            && in_view(before)
        {
            reveal(slot);
        }
    });
    on_cleanup_local(move || drop(follow));

    let on_key = move |ev: &mut EventCx<'_, events::KeyDown>| {
        let page = 10;
        let selected = monitor.selected.get_untracked();
        match &ev.key {
            Key::Named(NamedKey::ArrowDown) => monitor.step_selection(1),
            Key::Named(NamedKey::ArrowUp) => monitor.step_selection(-1),
            Key::Named(NamedKey::PageDown) => monitor.step_selection(page),
            Key::Named(NamedKey::PageUp) => monitor.step_selection(-page),
            Key::Named(NamedKey::Home) => monitor.step_selection(isize::MIN / 2),
            Key::Named(NamedKey::End) => monitor.step_selection(isize::MAX / 2),
            Key::Named(NamedKey::ArrowLeft) if monitor.tree.get_untracked() => match selected {
                Some(pid) => monitor.fold(pid, true),
                None => return,
            },
            Key::Named(NamedKey::ArrowRight) if monitor.tree.get_untracked() => match selected {
                Some(pid) => monitor.fold(pid, false),
                None => return,
            },
            Key::Named(NamedKey::Escape) => monitor.selected.set(None),
            Key::Named(NamedKey::Delete) => match selected {
                Some(pid) => monitor.ask_end(pid),
                None => return,
            },
            _ => return,
        }
        // A row the keys moved to is always brought into view.
        if let Some(slot) = monitor.selected.get_untracked().and_then(slot_of) {
            reveal(slot);
        }
        ev.prevent_default();
    };

    // The table keeps the focus while the arrows walk the rows, so the selected row is named to
    // a screen reader as the active descendant.
    let active = move || {
        let index = monitor.selected_index();
        let node = index.and_then(|i| nodes.with_value(|nodes| nodes[i].get()));
        NodeId(node.map_or(0, |node| node.as_u64()))
    };

    view! {
        box(
            class = "sysmon-table",
            attr:data-tree = move || Some(monitor.tree.get().to_string()),
            tabindex = Focus::Sequential,
            a11y:role = {Role::Grid},
            a11y:label = "Processes",
            a11y:active_descendant = active,
            on:key_down = on_key
        ) {
            // `overflow-y: scroll` keeps the scrollbar's gutter even when a filter leaves few
            // rows, so the columns never shift sideways. The header is sticky inside the same
            // scroller, so it shares that gutter and lines up with the rows.
            box(class = "sysmon-table__scroll", node_ref = scroller) {
                TableHeader(monitor = monitor)
                ProcessMenu(monitor = monitor) {
                    box(class = "sysmon-table__rows", style:height = height) {
                        for index in move || all(), key = |i: &usize| *i {
                            ProcessRow(monitor = monitor, index = index, node = nodes.with_value(|n| n[index]))
                        }
                    }
                }
            }
        }
    }
}
