use gallery_kit::icons::{LucideProps, lucide};
use zgui::prelude::*;
use zgui::vocab::NodeId;
use zgui::{component, view};

use super::dialogs::Dialogs;
use super::file_row::{FileRowProps, ROW_HEIGHT};
use super::files::ENTRIES;
use super::fs::{entries_in, parent_of};
use super::list_header::ListHeaderProps;

/// The folder's files, in columns, as rows of one height placed by `transform`.
///
/// Every entry of the folder is mounted once: sorting only moves the rows, so they slide to
/// their new places, and the filter fades a row out where it is. The list is one tab stop;
/// the arrows, Home, End and the page keys move the selection, Enter opens it, Backspace
/// goes up a folder, and typing a name selects the first file that starts with it.
#[component]
pub fn FileList(dialogs: Dialogs) -> impl IntoView {
    let chooser = dialogs.chooser;
    let order = Memo::new(move |_| chooser.visible());
    let height = move || Some(format!("{}px", order.with(Vec::len) as f32 * ROW_HEIGHT));
    let empty = move || order.with(Vec::is_empty);
    let entries = move || entries_in(chooser.place.get());

    // A space only counts once a search has begun, so it can be part of a name.
    let types = move |text: &str| {
        !text.chars().any(char::is_control)
            && (!text.trim().is_empty() || !chooser.typed.with_untracked(String::is_empty))
    };
    let nodes = StoredValue::new_local(ENTRIES.iter().map(|_| NodeRef::new()).collect::<Vec<_>>());

    let on_key = move |ev: &mut EventCx<'_, events::KeyDown>| {
        if ev.modifiers.control() || ev.modifiers.alt() {
            return;
        }
        match &ev.key {
            Key::Named(NamedKey::ArrowDown) => dialogs.step(1),
            Key::Named(NamedKey::ArrowUp) => dialogs.step(-1),
            Key::Named(NamedKey::PageDown) => dialogs.step(10),
            Key::Named(NamedKey::PageUp) => dialogs.step(-10),
            Key::Named(NamedKey::Home) => dialogs.select_end(false),
            Key::Named(NamedKey::End) => dialogs.select_end(true),
            Key::Named(NamedKey::Enter) => match chooser.selected.get_untracked() {
                Some(entry) => dialogs.activate(entry),
                None => return,
            },
            Key::Named(NamedKey::Backspace) => match parent_of(chooser.place.get_untracked()) {
                Some(parent) => chooser.go(parent),
                None => return,
            },
            _ => match ev.key.inserted_text().filter(|text| types(text)) {
                Some(text) => dialogs.type_ahead(text),
                None => return,
            },
        }
        ev.prevent_default();
        ev.stop_propagation();
    };

    // The list keeps the focus while the keys walk it, so the selected row is named to a
    // screen reader as the active descendant.
    let active = move || {
        let node = chooser
            .selected
            .get()
            .and_then(|entry| nodes.with_value(|n| n[entry].get()));
        NodeId(node.map_or(0, |node| node.as_u64()))
    };

    view! {
        control(
            class = "sd-list",
            node_ref = chooser.list,
            tabindex = Focus::Sequential,
            a11y:role = {Role::Grid},
            a11y:label = "Files",
            a11y:active_descendant = active,
            on:key_down = on_key
        ) {
            // `overflow-y: scroll` keeps the scrollbar's gutter in a short folder too, so the
            // columns never move sideways. The header is sticky in the same scroller, so it
            // shares that gutter and lines up with the rows.
            box(class = "sd-list__scroll", node_ref = chooser.scroller) {
                ListHeader(dialogs = dialogs)
                box(class = "sd-list__rows", style:height = height) {
                    for entry in move || entries(), key = |e: &usize| *e {
                        FileRow(dialogs = dialogs, entry = entry, order = order, node = nodes.with_value(|n| n[entry]))
                    }
                }
            }
            if move || empty() {
                column(class = "sd-list__empty") {
                    Lucide(icon = lucide::FOLDER_SEARCH)
                    text {"No files of this type here"}
                }
            } else {}
            if move || !chooser.typed.with(String::is_empty) {
                row(class = "sd-list__find", a11y:live = zgui::vocab::Live::Polite) {
                    Lucide(icon = lucide::SEARCH)
                    text {{move || chooser.typed.get()}}
                }
            } else {}
        }
    }
}
