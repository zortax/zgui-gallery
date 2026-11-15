use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::annotation::Mark;
use super::geometry::spot_to_slot;
use super::reader::{Reader, flag};

/// How large a pin is, in CSS pixels. Pins keep their size at every zoom, as a PDF reader's
/// note icons do, so they sit over the page rather than on the sheet.
const PIN: f32 = 22.0;

/// The note pins of one page, and the box over the open note's pin that its editor is anchored
/// to.
#[component]
pub fn NotePins(reader: Reader, page: usize) -> impl IntoView {
    let ids = move || {
        reader.annotations.with(|all| {
            all.iter()
                .filter(|a| a.page == page && a.is_note())
                .map(|a| a.id)
                .collect::<Vec<_>>()
        })
    };
    let open_here = move || {
        reader
            .editing
            .get()
            .and_then(|id| reader.annotation(id))
            .filter(|a| a.page == page)
            .map(|a| a.id)
    };
    let anchor = move || open_here().and_then(|id| place(reader, id));
    view! {
        for id in move || ids(), key = |id: &u32| *id {
            NotePin(reader = reader, id = id)
        }
        if move || open_here().is_some() {
            box(
                class = "reader-pin-anchor",
                node_ref = reader.note_anchor,
                style:left = move || anchor().map(|(x, _)| format!("{x}px")),
                style:top = move || anchor().map(|(_, y)| format!("{y}px"))
            )
        } else {}
    }
}

/// Where a note's pin goes in its page's slot: its top-left corner, in CSS pixels.
fn place(reader: Reader, id: u32) -> Option<(f32, f32)> {
    let Mark::Note { at, .. } = reader.annotation(id)?.mark else {
        return None;
    };
    let (x, y) = reader.layout.with(|l| spot_to_slot(l.turn, l.scale, at));
    Some((x - PIN / 2.0, y - PIN / 2.0))
}

#[component]
fn NotePin(reader: Reader, id: u32) -> impl IntoView {
    let author = move || reader.annotation(id).map(|a| a.author).unwrap_or_default();
    view! {
        control(
            class = "reader-pin",
            tabindex = Focus::Sequential,
            a11y:role = {Role::Button},
            a11y:label = move || format!("Note by {}", author()),
            attr:data-selected = move || flag(reader.selected.get() == Some(id)),
            attr:data-open = move || flag(reader.editing.get() == Some(id)),
            style:left = move || place(reader, id).map(|(x, _)| format!("{x}px")),
            style:top = move || place(reader, id).map(|(_, y)| format!("{y}px")),
            // A press on a pin is the pin's, not the start of a drag on the page beneath.
            on:pointer_down = move |ev| ev.stop_propagation(),
            on:click = move |_| {
                reader.selected.set(Some(id));
                reader.editing.set(Some(id));
            }
        ) {
            Lucide(icon = lucide::STICKY_NOTE, size = IconSize::Sm)
        }
    }
}
