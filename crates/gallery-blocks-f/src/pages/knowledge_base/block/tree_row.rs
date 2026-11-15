use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::kb::{Entry, Kb, Place};
use super::rename_field::RenameFieldProps;
use super::tree_menu::TreeMenuProps;
use super::vault::{ROW, Row};

/// One row of the tree: a folder with its chevron and the number of notes in it, or a note.
/// A press puts the tree's cursor on it, a click opens it (with Ctrl, in a new tab), and a
/// secondary press opens its menu.
#[component]
pub fn TreeRow(kb: Kb, row: Row) -> impl IntoView {
    let entry = row.entry;
    let top = move || {
        kb.row_index(entry)
            .map(|at| format!("translateY({}px)", at as f32 * ROW))
    };
    let name = move || match entry {
        Entry::Folder(id) => kb.folder_name(id),
        Entry::Note(id) => kb.title(id),
    };
    let cursor = move || kb.cursor.get() == Some(entry);
    let open_note = move || match entry {
        Entry::Note(id) => kb.place.get() == Place::Note(id),
        Entry::Folder(_) => false,
    };
    let unfolded = move || match entry {
        Entry::Folder(id) => kb.is_open(id),
        Entry::Note(_) => false,
    };
    let count = move || match entry {
        Entry::Folder(id) => kb
            .notes
            .with(|notes| notes.iter().filter(|n| n.folder == Some(id)).count())
            .to_string(),
        Entry::Note(_) => String::new(),
    };
    let renaming = move || kb.renaming.get() == Some(entry);
    let flag = |on: bool| on.then(|| "true".to_owned());
    let node = NodeRef::new();
    kb.tree_item.track(node, cursor);
    // A note's name lines up with its folder's: the folder's chevron takes the room the note's
    // indent does.
    let indent = format!("{}px", 6 + row.depth * 18);

    view! {
        TreeMenu(kb = kb, entry = entry, class = "kb-row-slot", style:transform = top) {
            row(
                node_ref = node,
                class = "kb-row",
                attr:data-kind = {Some(if matches!(entry, Entry::Folder(_)) { "folder" } else { "note" }.to_owned())},
                attr:data-cursor = move || flag(cursor()),
                attr:data-open = move || flag(open_note()),
                attr:data-unfolded = move || flag(unfolded()),
                style:padding-left = Some(indent),
                a11y:role = {Role::TreeItem},
                a11y:label = name,
                a11y:selected = open_note,
                a11y:expanded = unfolded,
                on:pointer_down = move |ev| {
                    // A secondary press puts the cursor here too, so the menu acts on what it
                    // points at.
                    if ev.button == Some(PointerButton::Secondary) {
                        kb.cursor.set(Some(entry));
                    }
                    if ev.button == Some(PointerButton::Primary) && !renaming() {
                        // The tree keeps the focus, so its keys go on working from here.
                        ev.prevent_default();
                        kb.cursor.set(Some(entry));
                        kb.tree.focus();
                    }
                },
                on:click = move |ev| {
                    if !renaming() {
                        kb.activate(entry, ev.modifiers.primary());
                    }
                }
            ) {
                box(class = "kb-row__twisty") {
                    Lucide(icon = lucide::CHEVRON_RIGHT, size = IconSize::Sm)
                }
                if move || renaming() {
                    RenameField(kb = kb, entry = entry, name = name())
                } else {
                    text(class = "kb-row__name") {{name}}
                }
                text(class = "kb-row__count") {{count}}
            }
        }
    }
}
