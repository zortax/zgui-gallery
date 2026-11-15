use zgui::geom::{DevicePx, Point};
use zgui::prelude::*;
use zgui::vocab::NodeId;
use zgui::{component, view};
use zgui_ui::virtualize::Virtualize;

use super::book::Book;
use super::data::{FAMILIES, Spec};
use super::glyph_card::GlyphCardProps;
use super::glyph_cell::{CELL, GlyphCellProps};
use super::glyphing::COLUMNS;

/// Every glyph of the family in cells of one size, eight to a row. Only the rows in view
/// (and a couple either side) are built: `Virtualize` follows the scroll position and pads
/// the rest of the extent.
///
/// The grid is one tab stop. The arrow keys move the picked glyph, the hover card follows
/// it, and Enter copies it; the picked cell is the grid's active descendant.
#[component]
pub fn GlyphGrid(book: Book, list: Memo<Vec<u32>>) -> impl IntoView {
    let port = NodeRef::new();
    let rows = Signal::derive_local(move || list.with(|l| l.len().div_ceil(COLUMNS)));
    let seen = Virtualize::new(port, rows, CELL, 2);
    // One handle per cell of the largest repertoire, padded to whole rows.
    let most = FAMILIES.iter().map(Spec::glyph_count).max().unwrap_or(0);
    let cells = most.next_multiple_of(COLUMNS);
    let nodes = StoredValue::new_local((0..cells).map(|_| NodeRef::new()).collect::<Vec<_>>());

    // Scrolls the least that brings the cell's row wholly into view.
    let reveal = move |index: usize| {
        let (scale, position) = (port.scale(), port.scroll_position());
        let (top, height) = (
            position.offset.y.0 / scale,
            position.scrollport.height.0 / scale,
        );
        let y = (index / COLUMNS) as f32 * CELL;
        let target = if y < top {
            y
        } else if y + CELL > top + height {
            y + CELL - height
        } else {
            return;
        };
        let offset = Point::new(DevicePx(0.0), DevicePx(target * scale));
        port.scroll_to(ScrollTarget::Offset(offset), ScrollBehavior::Instant);
    };
    let on_key = move |ev: &mut EventCx<'_, events::KeyDown>| {
        let cols = COLUMNS as isize;
        let by = match &ev.key {
            Key::Named(NamedKey::ArrowRight) => 1,
            Key::Named(NamedKey::ArrowLeft) => -1,
            Key::Named(NamedKey::ArrowDown) => cols,
            Key::Named(NamedKey::ArrowUp) => -cols,
            Key::Named(NamedKey::PageDown) => cols * 4,
            Key::Named(NamedKey::PageUp) => -cols * 4,
            Key::Named(NamedKey::Home) => isize::MIN / 2,
            Key::Named(NamedKey::End) => isize::MAX / 2,
            Key::Named(NamedKey::Enter) => {
                if let Some(cp) = book.glyph.get_untracked() {
                    book.copy_glyph(cp);
                }
                ev.prevent_default();
                return;
            }
            Key::Named(NamedKey::Escape) => {
                book.peek.set(None);
                return;
            }
            _ => return,
        };
        if let Some(index) = list.with_untracked(|l| book.step_glyph(l, by)) {
            reveal(index);
        }
        ev.prevent_default();
    };
    let active = move || {
        let index = book
            .glyph
            .get()
            .and_then(|cp| list.with(|l| l.iter().position(|c| *c == cp)));
        let node = index.and_then(|i| nodes.with_value(|n| n.get(i).and_then(NodeRef::get)));
        NodeId(node.map_or(0, |node| node.as_u64()))
    };
    let cell = move |line: usize, col: usize| {
        let index = line * COLUMNS + col;
        let node = nodes.with_value(|n| n[index]);
        view! { GlyphCell(book = book, list = list, index = index, node = node, port = port) }
            .into_view()
    };

    view! {
        box(class = "fb-glyphs") {
            // `overflow-y: scroll`: a filter that leaves two rows keeps the cells' width.
            box(
                class = "fb-glyphs__port",
                node_ref = port,
                tabindex = Focus::Sequential,
                a11y:role = {Role::Grid},
                a11y:label = "Glyphs",
                a11y:active_descendant = active,
                on:key_down = on_key,
                on:pointer_leave = move |_| book.peek.set(None),
                on:focus_out = move |_| book.peek.set(None)
            ) {
                column(
                    class = "fb-glyphs__rows",
                    style:padding-top = move || Some(format!("{}px", seen.window().lead)),
                    style:padding-bottom = move || Some(format!("{}px", seen.window().trail))
                ) {
                    for line in move || seen.indices(), key = |line: &usize| *line {
                        row(class = "fb-glyphs__row", a11y:role = {Role::Row}) {
                            {(0..COLUMNS).map(|col| cell(line, col)).collect::<Vec<_>>()}
                        }
                    }
                }
            }
            GlyphCard(book = book, list = list, port = port)
        }
    }
}
