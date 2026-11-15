use zgui::prelude::*;
use zgui::{component, view};

use super::book::Book;
use super::glyph_cell::CELL;
use super::glyphing::COLUMNS;
use super::unicode::{block, code, glyph, name};

/// The card's size, in CSS pixels, as `block.css` sets it.
const CARD_W: f32 = 196.0;
const CARD_H: f32 = 176.0;
/// How far it keeps from the cell and from the grid's edges.
const GAP: f32 = 6.0;

/// The hover card: the glyph large, its code point, name and block, floating over the grid
/// beside the cell it describes.
///
/// It is placed from the cell's row and column and the grid's scroll position, which the
/// grid observes, so it follows the arrow keys as well as the pointer and stays with its
/// cell while the grid scrolls. It shows after a short rest, which is a `transition-delay`
/// in the style sheet, and it never takes the pointer from the cells under it.
#[component]
pub fn GlyphCard(book: Book, list: Memo<Vec<u32>>, port: NodeRef) -> impl IntoView {
    let scroll = port.observe_scroll();
    // The card keeps describing the last cell while it fades out.
    let last = StoredValue::new(0usize);
    let index = move || {
        if let Some(at) = book.peek.get() {
            last.set_value(at);
        }
        last.get_value()
    };
    let cp = move || list.with(|l| l.get(index()).copied()).unwrap_or(0x20);
    let transform = move || {
        let at = index();
        let (position, scale) = (scroll.get(), port.scale().max(0.1));
        let (width, height) = (
            position.scrollport.width.0 / scale,
            position.scrollport.height.0 / scale,
        );
        let cell_w = width / COLUMNS as f32;
        let left = (at % COLUMNS) as f32 * cell_w;
        let top = (at / COLUMNS) as f32 * CELL - position.offset.y.0 / scale;
        // Beside the cell, on the right where there is room and on the left otherwise, and
        // level with it as far as the grid's edges allow: never over the cell itself.
        let x = if left + cell_w + GAP + CARD_W <= width {
            left + cell_w + GAP
        } else {
            left - GAP - CARD_W
        };
        let y = (top + CELL / 2.0 - CARD_H / 2.0).clamp(GAP, (height - CARD_H - GAP).max(GAP));
        Some(format!("translate({x:.0}px, {y:.0}px)"))
    };

    view! {
        column(
            class = "fb-card",
            style:transform = transform,
            attr:data-shown = move || book.peek.get().is_some().then(|| "true".to_owned()),
            // What it says, each cell already says to a screen reader.
            a11y:hidden = true
        ) {
            box(class = "fb-card__glyph fb-face") {{move || glyph(cp())}}
            row(class = "fb-card__head") {
                text(class = "fb-card__code") {{move || code(cp())}}
                text(class = "fb-card__block") {{move || block(cp())}}
            }
            text(class = "fb-card__name") {{move || name(cp())}}
            text(class = "fb-card__hint") {"Click or press Enter to copy"}
        }
    }
}
