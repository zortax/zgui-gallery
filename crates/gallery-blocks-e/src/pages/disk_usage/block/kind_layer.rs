use zgui::prelude::*;
use zgui::{component, view};

use super::kind::Kind;
use super::paint::{Paint, grain};
use super::squarify::HEADER;
use super::usage::Usage;

/// How strongly a folder's name strip takes the colour of what fills it.
const STRIP: f64 = 0.36;

/// The files of one kind, and the name strips of the folders that kind fills most, as one
/// canvas coloured by the style sheet.
///
/// The canvas is built once and redraws from the frame signal, so a scan step, an eased
/// deletion or a new folder redraws it in place; it is never rebuilt. The type filter dims
/// the whole layer with `opacity`, which the style sheet transitions.
#[component]
pub fn KindLayer(usage: Usage, kind: Kind) -> impl IntoView {
    let canvas = zgui::elements::canvas()
        .class("dusage-layer__canvas")
        .draw(move |cx| {
            let frame = usage.frame.get();
            let mut paint = Paint::default();
            for drawn in frame.cells.iter().filter(|d| d.cell.kind == kind) {
                let (cell, presence) = (drawn.cell, drawn.presence);
                if cell.folder {
                    if cell.header {
                        let strip = cell.rect.inset(0.0, 0.0, 0.0, cell.rect.h - HEADER);
                        paint.add(strip.inset(1.0, 1.0, 1.0, 0.0), STRIP * presence, 2.0);
                    }
                } else {
                    let rect = cell.rect.inset(0.5, 0.5, 0.5, 0.5);
                    paint.add(rect, grain(cell.id) * presence, 2.0);
                }
            }
            paint.fill(cx.scene);
        });
    let dim = move || Usage::dims(&usage.filters(), kind).then(|| "true".to_owned());

    view! {
        box(class = "dusage-layer", attr:data-kind = kind.key(), attr:data-dim = dim) {
            {canvas.into_view()}
        }
    }
}
