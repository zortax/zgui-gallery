use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::annotation_row::{AnnotationRowProps, ROW};
use super::reader::{Reader, flag};

/// Every highlight and note, by page and then down the page. A press goes to one; a note's
/// editor opens.
///
/// Rows have one height and are placed at their index by a transform, so a new annotation slides
/// the rows after it down and a deleted one lets them slide up. With none, an empty state takes
/// the list's place in the same box.
///
/// The list is one stop for Tab: Up and Down select, Enter goes to the selected one and Delete
/// removes it.
#[component]
pub fn AnnotationList(reader: Reader) -> impl IntoView {
    let order = move || reader.annotation_order();
    let empty = move || reader.annotations.with(Vec::is_empty);
    let step = move |by: i32| {
        let ids = reader.annotation_order();
        let at = reader
            .selected
            .get_untracked()
            .and_then(|id| ids.iter().position(|i| *i == id));
        let next = match at {
            None if by > 0 => 0,
            None => ids.len().saturating_sub(1) as i32,
            Some(i) => (i as i32 + by).clamp(0, ids.len() as i32 - 1),
        };
        if let Some(id) = ids.get(next as usize) {
            reader.selected.set(Some(*id));
        }
    };

    view! {
        // The empty state shares the list's cell and shows through it when there are no rows.
        stack(class = "reader-notes-pane") {
            column(
                class = "reader-annots__empty",
                attr:data-shown = move || flag(empty())
            ) {
                Lucide(icon = lucide::MESSAGE_SQUARE_TEXT, size = IconSize::Lg)
                box(class = "reader-annots__empty-title") {"No annotations"}
                box(class = "reader-annots__empty-text") {
                    "Highlight text or pin a note with the tools in the toolbar."
                }
            }
            scroll(
                class = "reader-annots",
                tabindex = Focus::Sequential,
                a11y:role = {Role::ListBox},
                a11y:label = "Annotations",
                a11y:active_descendant = move || reader.note_item.id(),
                on:key_down = move |ev| {
                    match &ev.key {
                        Key::Named(NamedKey::ArrowUp) => step(-1),
                        Key::Named(NamedKey::ArrowDown) => step(1),
                        Key::Named(NamedKey::Enter) => {
                            if let Some(id) = reader.selected.get_untracked() {
                                reader.jump_to_annotation(id);
                            }
                        }
                        Key::Named(NamedKey::Delete | NamedKey::Backspace) => {
                            if let Some(id) = reader.selected.get_untracked() {
                                reader.delete_annotation(id);
                            }
                        }
                        _ => return,
                    }
                    ev.prevent_default();
                    ev.stop_propagation();
                }
            ) {
                box(
                    class = "reader-annots__rows",
                    style:height = move || Some(format!("{}px", reader.annotations.with(Vec::len) as f32 * ROW))
                ) {
                    for id in move || order(), key = |id: &u32| *id {
                        AnnotationRow(
                            reader = reader,
                            id = id,
                            index = Signal::derive_local(move || {
                                order().iter().position(|i| *i == id).unwrap_or(0)
                            })
                        )
                    }
                }
            }
        }
    }
}
