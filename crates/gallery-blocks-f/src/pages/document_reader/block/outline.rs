use zgui::prelude::*;
use zgui::reactive::Memo;
use zgui::{component, view};

use super::model::Heading;
use super::reader::{Reader, flag};

/// The headings of the paper as a tree: sections, and their subsections indented under them.
/// The section being read is filled in as the pages scroll, and a press scrolls its heading to
/// the top of the view.
///
/// The outline is one stop for Tab: Up and Down walk the headings, Home and End go to the first
/// and the last, Enter goes to the one the keys are on.
#[component]
pub fn Outline(reader: Reader) -> impl IntoView {
    let headings = reader.doc.with_value(|d| d.headings.clone());
    let count = headings.len();
    // The heading the view is in: the last one above a line a little below the view's top.
    let reading = Memo::new(move |_| {
        let (page, (_, v)) = reader.layout.with(|l| {
            let y = reader.view.get().offset.y.0 / reader.port.scale();
            l.to_page((l.left(), y + 48.0))
        });
        reader.doc.with_value(|doc| {
            reader.rects.with(|rects| {
                doc.headings
                    .iter()
                    .rposition(|h| {
                        let y = rects.get(&h.id).map_or(0.0, |r| r.y);
                        (h.page, y) <= (page, v)
                    })
                    .unwrap_or(0)
            })
        })
    });
    let cursor = reader.outline_cursor;
    let open = move |index: usize| {
        cursor.set(index);
        if let Some(h) = reader.doc.with_value(|d| d.headings.get(index).copied()) {
            reader.jump_to_text(h.id);
        }
    };

    view! {
        scroll(
            class = "reader-outline",
            tabindex = Focus::Sequential,
            a11y:role = {Role::Tree},
            a11y:label = "Outline",
            a11y:active_descendant = move || reader.outline_item.id(),
            on:key_down = move |ev| {
                let at = cursor.get_untracked();
                match &ev.key {
                    Key::Named(NamedKey::ArrowUp) => cursor.set(at.saturating_sub(1)),
                    Key::Named(NamedKey::ArrowDown) => cursor.set((at + 1).min(count - 1)),
                    Key::Named(NamedKey::Home) => cursor.set(0),
                    Key::Named(NamedKey::End) => cursor.set(count - 1),
                    Key::Named(NamedKey::Enter | NamedKey::Space) => open(at),
                    _ => return,
                }
                ev.prevent_default();
                ev.stop_propagation();
            }
        ) {
            column(class = "reader-outline__list") {
                {{headings
                    .into_iter()
                    .enumerate()
                    .map(|(index, heading)| view! {
                        OutlineRow(
                            reader = reader,
                            index = index,
                            heading = heading,
                            reading = Signal::derive_local(move || reading.get() == index),
                            on_open = open
                        )
                    }.into_view())
                    .collect::<Vec<_>>()}}
            }
        }
    }
}

#[component]
fn OutlineRow<F: Fn(usize) + Copy + 'static>(
    reader: Reader,
    index: usize,
    heading: Heading,
    reading: Signal<bool, LocalStorage>,
    on_open: F,
) -> impl IntoView {
    let node = NodeRef::new();
    let cursor = move || reader.outline_cursor.get() == index;
    reader.outline_item.track(node, cursor);
    view! {
        control(
            class = "reader-outline__row",
            node_ref = node,
            // The outline is the tab stop; its rows are reached with the arrow keys.
            tabindex = Focus::Programmatic,
            a11y:role = {Role::TreeItem},
            a11y:label = {format!("{} {}", heading.number, heading.text).trim().to_owned()},
            a11y:level = {usize::from(heading.level)},
            attr:data-level = {Some(heading.level.to_string())},
            attr:data-reading = move || flag(reading.get()),
            attr:data-cursor = move || flag(cursor()),
            on:click = move |_| on_open(index)
        ) {
            text(class = "reader-outline__num") {{heading.number}}
            box(class = "reader-outline__title") {{heading.text}}
            text(class = "reader-outline__page") {{(heading.page + 1).to_string()}}
        }
    }
}
