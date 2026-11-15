use zgui::prelude::*;
use zgui::{component, view};

use super::book::Book;
use super::unicode::{code, glyph, name};

/// Every cell's height, in CSS pixels, as `block.css` sets it. The grid is virtualised by
/// rows of this height.
pub const CELL: f32 = 56.0;

/// One cell of the glyph grid: the glyph set in the family, and its code point under it.
/// Pointing at it brings up the hover card; clicking it picks and copies it.
///
/// Cells past the end of the repertoire stay in the last row, empty, so it keeps its shape.
#[component]
pub fn GlyphCell(
    book: Book,
    list: Memo<Vec<u32>>,
    index: usize,
    node: NodeRef,
    /// The grid, which keeps the focus when a cell is clicked.
    port: NodeRef,
) -> impl IntoView {
    let cp = move || list.with(|l| l.get(index).copied());
    let picked = move || cp().is_some() && book.glyph.get() == cp();
    let peeked = move || cp().is_some() && book.peek.get() == Some(index);
    let flag = |on: bool| on.then(|| "true".to_owned());
    let label = move || {
        cp().map_or_else(String::new, |cp| {
            format!("{}, {}, {}", glyph(cp), code(cp), name(cp))
        })
    };

    view! {
        box(
            class = "fb-cell",
            node_ref = node,
            attr:data-empty = move || flag(cp().is_none()),
            attr:data-picked = move || flag(picked()),
            attr:data-peeked = move || flag(peeked()),
            a11y:role = {Role::GridCell},
            a11y:label = label,
            a11y:selected = move || picked(),
            on:pointer_enter = move |_| {
                if cp().is_some() {
                    book.peek.set(Some(index));
                }
            },
            on:click = move |_| {
                if let Some(cp) = cp() {
                    book.copy_glyph(cp);
                    port.focus();
                }
            }
        ) {
            box(class = "fb-cell__glyph fb-face") {{move || cp().map(glyph).unwrap_or_default()}}
            text(class = "fb-cell__code") {{move || cp().map(|cp| format!("{cp:04X}")).unwrap_or_default()}}
        }
    }
}
