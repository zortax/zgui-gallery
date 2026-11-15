use zgui::prelude::*;
use zgui::{component, view};

use super::annotation::{Mark, highlight_rects};
use super::geometry::Rect;
use super::reader::{Reader, flag};

/// The highlights of one page, under its text: one box per highlighted line, in points on the
/// sheet, so they scale and turn with it. The highlight being drawn shows here too.
///
/// The layer is the sheet's first child and the text comes after it, so the letters are drawn
/// over the ink rather than under it, as on paper.
#[component]
pub fn HighlightLayer(reader: Reader, page: usize) -> impl IntoView {
    let ids = move || {
        reader.annotations.with(|all| {
            all.iter()
                .filter(|a| a.page == page && !a.is_note())
                .map(|a| a.id)
                .collect::<Vec<_>>()
        })
    };
    let drawing = move || {
        let doc = reader.doc();
        reader
            .live
            .get()
            .filter(|(p, ..)| *p == page)
            .map(|(_, from, to)| reader.rects.with(|r| highlight_rects(&doc, r, from, to)))
            .unwrap_or_default()
    };
    view! {
        box(class = "reader-hl-layer") {
            for id in move || ids(), key = |id: &u32| *id {
                HighlightMark(reader = reader, id = id)
            }
            box(class = "reader-hl", attr:data-ink = move || Some(reader.ink.get().key().to_owned())) {
                {move || lines(drawing())}
            }
        }
    }
}

#[component]
fn HighlightMark(reader: Reader, id: u32) -> impl IntoView {
    let rects = move || {
        let doc = reader.doc();
        match reader.annotation(id).map(|a| a.mark) {
            Some(Mark::Highlight { from, to, .. }) => {
                reader.rects.with(|r| highlight_rects(&doc, r, from, to))
            }
            _ => Vec::new(),
        }
    };
    let ink = move || match reader.annotation(id).map(|a| a.mark) {
        Some(Mark::Highlight { ink, .. }) => Some(ink.key().to_owned()),
        _ => None,
    };
    view! {
        box(
            class = "reader-hl",
            attr:data-ink = ink,
            attr:data-selected = move || flag(reader.selected.get() == Some(id))
        ) {
            {move || lines(rects())}
        }
    }
}

fn lines(rects: Vec<Rect>) -> Vec<AnyView> {
    rects
        .into_iter()
        .map(|r| {
            AnyView::new(view! {
                box(
                    class = "reader-hl__line",
                    style:left = {Some(format!("{}px", r.x))},
                    style:top = {Some(format!("{}px", r.y))},
                    style:width = {Some(format!("{}px", r.w))},
                    style:height = {Some(format!("{}px", r.h))}
                )
            })
        })
        .collect()
}
