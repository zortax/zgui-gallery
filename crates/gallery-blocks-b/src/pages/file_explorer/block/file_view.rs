use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::Entry;
use super::empty_folder::EmptyFolderProps;
use super::file_item::FileItemProps;
use super::files::{Files, Layout};

/// The narrowest a tile gets and the gap between tiles, as `block.css` lays out the grid.
const TILE: f32 = 112.0;
const GAP: f32 = 8.0;

/// How many tiles fit across the grid, for moving the selection up and down a row.
fn grid_columns(grid: NodeRef) -> isize {
    let width = grid.bounds().map_or(0.0, |b| b.size.width.0 / grid.scale());
    ((width + GAP) / (TILE + GAP)).floor().max(1.0) as isize
}

/// The open folder as a grid of tiles or a list of rows.
///
/// The keys work on the selection: arrows move it, Enter opens it, F2 renames it and Delete
/// removes it. Pressing the empty space clears it.
///
/// The list's column header belongs to the list: it sits at the top of the scrolled content
/// and sticks there, so switching layouts changes what the pane shows, never the pane.
#[component]
pub fn FileView(files: Files) -> impl IntoView {
    let grid = NodeRef::new();
    let shown = move || files.visible();
    let layout = move || match files.layout.get() {
        Layout::Grid => "grid",
        Layout::List => "list",
    };
    let on_key = move |ev: &mut EventCx<'_, events::KeyDown>| {
        if files.renaming.get_untracked().is_some() {
            return;
        }
        let items = files.visible();
        let at = files
            .selected
            .get_untracked()
            .and_then(|id| items.iter().position(|e| e.id == id));
        let step = |by: isize| {
            let next = at.map_or(0, |i| {
                i.saturating_add_signed(by)
                    .min(items.len().saturating_sub(1))
            });
            items.get(next).map(|e| e.id)
        };
        let columns = match files.layout.get_untracked() {
            Layout::Grid => grid_columns(grid),
            Layout::List => 1,
        };
        match &ev.key {
            Key::Named(NamedKey::ArrowRight) => files.selected.set(step(1)),
            Key::Named(NamedKey::ArrowLeft) => files.selected.set(step(-1)),
            Key::Named(NamedKey::ArrowDown) => files.selected.set(step(columns)),
            Key::Named(NamedKey::ArrowUp) => files.selected.set(step(-columns)),
            Key::Named(NamedKey::Enter) => {
                if let Some(id) = files.selected.get_untracked() {
                    files.activate(id);
                }
            }
            Key::Named(NamedKey::F2) => files.renaming.set(files.selected.get_untracked()),
            Key::Named(NamedKey::Delete) => {
                if let Some(id) = files.selected.get_untracked() {
                    files.delete(id);
                }
            }
            _ => return,
        }
        ev.prevent_default();
    };

    view! {
        column(
            class = "explorer-view",
            attr:data-layout = move || Some(layout().to_owned()),
            tabindex = Focus::Sequential,
            a11y:role = {Role::Group},
            a11y:label = "Files",
            on:key_down = on_key,
            on:click = move |_| files.selected.set(None)
        ) {
            ScrollArea(class = "explorer-view__scroll", label = "Folder contents") {
                column(class = "explorer-view__inner") {
                    if move || files.layout.get() == Layout::List {
                        row(class = "explorer-list-head") {
                            text {"Name"}
                            text {"Kind"}
                            text(class = "explorer-list-head__size") {"Size"}
                            text {"Modified"}
                        }
                    } else {}
                    box(node_ref = grid, class = "explorer-items") {
                        for entry in move || shown(), key = |e: &Entry| (e.id, e.name.clone()) {
                            FileItem(files = files, entry = entry)
                        }
                    }
                    if move || shown().is_empty() {
                        EmptyFolder(files = files)
                    } else {}
                }
            }
        }
    }
}
