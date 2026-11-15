use zgui::prelude::*;
use zgui::{component, view};

use super::geometry::sheet_transform;
use super::note_pin::NotePinsProps;
use super::page_sheet::PageSheetProps;
use super::reader::{Reader, flag};

/// One page in the view: a slot as large as the page at the current zoom and rotation, the
/// sheet of paper scaled and turned into it by a transform, and the page's note pins over it.
///
/// Only the slot's size and the sheet's transform follow the zoom. The text on the sheet is laid
/// out once at 100%, so zooming draws the same lines larger and never re-breaks them.
#[component]
pub fn PageSlot(reader: Reader, page: usize) -> impl IntoView {
    let sheet = NodeRef::new();
    reader.register_sheet(page, sheet);
    let px = |v: f32| Some(format!("{v}px"));
    let current = move || flag(reader.page.get() == page);

    view! {
        box(
            class = "reader-slot",
            attr:data-current = current,
            style:width = move || px(reader.layout.with(|l| l.slot().0)),
            style:height = move || px(reader.layout.with(|l| l.slot().1)),
            a11y:role = {Role::Region},
            a11y:label = {format!("Page {}", page + 1)}
        ) {
            box(
                class = "reader-sheet",
                node_ref = sheet,
                style:transform = move || Some(reader.layout.with(|l| sheet_transform(l.turn, l.scale)))
            ) {
                PageSheet(reader = reader, page = page, live = true)
            }
            NotePins(reader = reader, page = page)
        }
    }
}
