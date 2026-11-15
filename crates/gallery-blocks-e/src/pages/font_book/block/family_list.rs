use gallery_kit::icons::{LucideProps, lucide};
use zgui::geom::{DevicePx, Point};
use zgui::prelude::*;
use zgui::vocab::NodeId;
use zgui::{component, view};

use super::book::Book;
use super::data::FAMILIES;
use super::family_row::{FamilyRowProps, ROW_HEIGHT};

/// The families the collection and the search admit, as rows of one height placed by
/// `transform`.
///
/// One row is mounted per family and stays mounted: narrowing the list only moves rows and
/// fades the ones that leave, so they slide instead of being rebuilt. The list is one tab
/// stop; the arrow keys move the selection and the selected row is its active descendant.
#[component]
pub fn FamilyList(book: Book) -> impl IntoView {
    let scroller = NodeRef::new();
    let nodes = StoredValue::new_local(FAMILIES.iter().map(|_| NodeRef::new()).collect::<Vec<_>>());
    let height = move || {
        Some(format!(
            "{}px",
            book.rows.with(Vec::len) as f32 * ROW_HEIGHT
        ))
    };
    let count = move || {
        let shown = book.rows.with(Vec::len);
        let all = book.count(book.collection.get());
        match (shown, all) {
            (1, 1) => "1 family".to_owned(),
            (s, a) if s == a => format!("{s} families"),
            (s, a) => format!("{s} of {a}"),
        }
    };
    let empty = move || book.rows.with(Vec::is_empty);
    let no_match = move || {
        let query = book.query.get();
        if query.trim().is_empty() {
            "No families here yet".to_owned()
        } else {
            format!("No families match “{}”", query.trim())
        }
    };

    // Scrolls the least that brings the selected row wholly into view.
    let reveal = move || {
        let index = book.selected.get_untracked();
        let Some(slot) = book
            .rows
            .with_untracked(|r| r.iter().position(|i| *i == index))
        else {
            return;
        };
        let (scale, position) = (scroller.scale(), scroller.scroll_position());
        let (top, port) = (
            position.offset.y.0 / scale,
            position.scrollport.height.0 / scale,
        );
        let y = slot as f32 * ROW_HEIGHT;
        let target = if y < top {
            y
        } else if y + ROW_HEIGHT > top + port {
            y + ROW_HEIGHT - port
        } else {
            return;
        };
        let offset = Point::new(DevicePx(0.0), DevicePx(target * scale));
        scroller.scroll_to(ScrollTarget::Offset(offset), ScrollBehavior::Smooth);
    };
    let on_key = move |ev: &mut EventCx<'_, events::KeyDown>| {
        match &ev.key {
            Key::Named(NamedKey::ArrowDown) => book.step(1),
            Key::Named(NamedKey::ArrowUp) => book.step(-1),
            Key::Named(NamedKey::PageDown) => book.step(6),
            Key::Named(NamedKey::PageUp) => book.step(-6),
            Key::Named(NamedKey::Home) => book.step(isize::MIN / 2),
            Key::Named(NamedKey::End) => book.step(isize::MAX / 2),
            _ => return,
        }
        reveal();
        ev.prevent_default();
    };
    let active = move || {
        let node = nodes.with_value(|nodes| nodes[book.selected.get()].get());
        NodeId(node.map_or(0, |node| node.as_u64()))
    };

    view! {
        column(class = "fb-list") {
            row(class = "fb-list__head") {
                text(class = "fb-list__title") {{move || book.collection.get().name()}}
                text(class = "fb-list__count", a11y:live = zgui::vocab::Live::Polite) {{move || count()}}
            }
            box(
                class = "fb-list__body",
                tabindex = Focus::Sequential,
                a11y:role = {Role::ListBox},
                a11y:label = "Families",
                a11y:active_descendant = active,
                on:key_down = on_key
            ) {
                // `overflow-y: scroll` keeps the gutter when a search leaves few rows, so the
                // rows never change width.
                box(class = "fb-list__scroll", node_ref = scroller) {
                    box(class = "fb-list__rows", style:height = height) {
                        for index in move || (0..FAMILIES.len()).collect::<Vec<_>>(), key = |i: &usize| *i {
                            FamilyRow(book = book, index = index, node = nodes.with_value(|n| n[index]))
                        }
                    }
                }
                // Floats over the empty list, so nothing moves when it appears.
                column(
                    class = "fb-list__empty",
                    attr:data-shown = move || empty().then(|| "true".to_owned())
                ) {
                    Lucide(icon = lucide::SEARCH_X)
                    text {{move || no_match()}}
                }
            }
        }
    }
}
