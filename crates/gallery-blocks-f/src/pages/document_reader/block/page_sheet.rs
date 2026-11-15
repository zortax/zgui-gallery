use zgui::prelude::*;
use zgui::{component, view};

use super::data::{RUNNING_AUTHORS, RUNNING_TITLE};
use super::highlight_layer::HighlightLayerProps;
use super::marked::{MarkedProps, text_node};
use super::model::{Block, Region, Txt};
use super::page_block::PageBlockProps;
use super::reader::Reader;

/// One sheet of paper at 100%: the running head, the page's bands of text, the notes at the
/// foot of its columns and the page number. The view, the thumbnails and the presentation all
/// draw a page with this and scale it from outside, so its text is laid out once and never
/// reflows, whatever the zoom.
///
/// `live` is for the copy in the view: its runs are recorded with the reader and show the
/// search's matches.
#[component]
pub fn PageSheet(reader: Reader, page: usize, live: bool) -> impl IntoView {
    let data = reader.doc.with_value(|doc| doc.pages[page].clone());
    let last_columns = data
        .regions
        .iter()
        .rposition(|r| matches!(r, Region::Columns(..)));
    let notes = data.footnotes;
    let regions = data
        .regions
        .into_iter()
        .enumerate()
        .map(|(i, region)| match region {
            Region::Full(blocks) => AnyView::new(view! {
                column(class = "reader-band") { Blocks(reader = reader, blocks = blocks, live = live) }
            }),
            Region::Columns(left, right) => {
                // The notes go at the foot of the column they were written in, in the page's
                // last band of columns.
                let foot = |column: usize| {
                    notes
                        .iter()
                        .filter(|n| Some(i) == last_columns && n.0 == column)
                        .map(|n| (n.1, n.2))
                        .collect::<Vec<_>>()
                };
                let (left_notes, right_notes) = (foot(0), foot(1));
                AnyView::new(view! {
                    row(class = "reader-band reader-band--cols") {
                        column(class = "reader-col") {
                            Blocks(reader = reader, blocks = left, live = live)
                            Footnotes(reader = reader, notes = left_notes, live = live)
                        }
                        column(class = "reader-col") {
                            Blocks(reader = reader, blocks = right, live = live)
                            Footnotes(reader = reader, notes = right_notes, live = live)
                        }
                    }
                })
            }
        })
        .collect::<Vec<_>>();

    view! {
        box(class = "reader-paper") {
            HighlightLayer(reader = reader, page = page)
            column(class = "reader-paper__content") {
                {{(page > 0).then(|| view! {
                    row(class = "reader-runhead") {
                        text {{RUNNING_AUTHORS}}
                        text {{RUNNING_TITLE}}
                    }
                }.into_view())}}
                column(class = "reader-paper__body") {{regions}}
                box(class = "reader-folio") {{(page + 1).to_string()}}
            }
        }
    }
}

#[component]
fn Blocks(reader: Reader, blocks: Vec<Block>, live: bool) -> impl IntoView {
    blocks
        .into_iter()
        .map(|block| view! { PageBlock(reader = reader, block = block, live = live) }.into_view())
        .collect::<Vec<_>>()
}

/// The notes at the foot of a column, under a short rule. A column without notes has none.
#[component]
fn Footnotes(reader: Reader, notes: Vec<(&'static str, Txt)>, live: bool) -> impl IntoView {
    if notes.is_empty() {
        return AnyView::new(());
    }
    AnyView::new(view! {
        column(class = "reader-notes") {
            box(class = "reader-notes__rule")
            {{notes
                .into_iter()
                .map(|(mark, txt)| {
                    let node = text_node(reader, txt, live);
                    view! {
                        box(class = "reader-note", node_ref = node) {
                            text(class = "reader-note__mark") {{format!("{mark} ")}}
                            Marked(reader = reader, txt = txt, live = live)
                        }
                    }
                    .into_view()
                })
                .collect::<Vec<_>>()}}
        }
    })
}
