use zgui::prelude::*;
use zgui::{component, view};

use super::figure::FigureArtProps;
use super::marked::{MarkedProps, text_node};
use super::model::{Block, Txt};
use super::reader::{Reader, flag};
use super::table::PaperTableProps;

/// One block of a page, typeset. Every run of text in it is a `Marked` inside a box of its own,
/// whose element the reader records when the page is in the view.
#[component]
pub fn PageBlock(reader: Reader, block: Block, live: bool) -> impl IntoView {
    match block {
        Block::Title {
            title,
            authors,
            affiliations,
            note,
        } => AnyView::new(view! {
            column(class = "reader-title") {
                Run(reader = reader, txt = title, live = live, class = "reader-title__text")
                box(class = "reader-title__authors") {{authors}}
                column(class = "reader-title__places") {
                    {{affiliations.iter().map(|a| view! { box {{*a}} }.into_view()).collect::<Vec<_>>()}}
                }
                box(class = "reader-title__note") {{note}}
            }
        }),
        Block::Abstract(txt) => AnyView::new(view! {
            column(class = "reader-abstract") {
                box(class = "reader-abstract__head") {"Abstract"}
                Run(reader = reader, txt = txt, live = live, class = "reader-abstract__text")
            }
        }),
        Block::Keywords(words) => AnyView::new(view! {
            box(class = "reader-keywords") {
                text(class = "reader-keywords__head") {"Keywords "}
                {words}
            }
        }),
        Block::Heading {
            level,
            number,
            text,
        } => {
            let node = text_node(reader, text, live);
            AnyView::new(view! {
                box(class = "reader-h", attr:data-level = {Some(level.to_string())}, node_ref = node) {
                    text(class = "reader-h__num") {{number}}
                    Marked(reader = reader, txt = text, live = live)
                }
            })
        }
        Block::Para { text, indent } => {
            let node = text_node(reader, text, live);
            AnyView::new(view! {
                box(
                    class = "reader-p",
                    attr:data-indent = flag(indent),
                    node_ref = node
                ) {
                    Marked(reader = reader, txt = text, live = live)
                }
            })
        }
        Block::Items(items) => AnyView::new(view! {
            column(class = "reader-items") {
                {{items
                    .into_iter()
                    .map(|txt| view! { Run(reader = reader, txt = txt, live = live, class = "reader-li") }.into_view())
                    .collect::<Vec<_>>()}}
            }
        }),
        Block::Equation { body, number } => AnyView::new(view! {
            row(class = "reader-eq") {
                text(class = "reader-eq__body") {{body}}
                text(class = "reader-eq__num") {{number}}
            }
        }),
        Block::Figure {
            figure,
            label,
            caption,
        } => AnyView::new(view! {
            column(class = "reader-figure") {
                FigureArt(figure = figure)
                Caption(reader = reader, label = label, caption = caption, live = live)
            }
        }),
        Block::Table {
            label,
            caption,
            table,
        } => AnyView::new(view! {
            column(class = "reader-table") {
                Caption(reader = reader, label = label, caption = caption, live = live)
                PaperTable(table = table)
            }
        }),
        Block::References(entries) => AnyView::new(view! {
            column(class = "reader-refs") {
                {{entries
                    .into_iter()
                    .map(|(n, txt)| view! {
                        row(class = "reader-ref") {
                            text(class = "reader-ref__n") {{format!("[{n}]")}}
                            Run(reader = reader, txt = txt, live = live, class = "reader-ref__text")
                        }
                    }.into_view())
                    .collect::<Vec<_>>()}}
            }
        }),
    }
}

/// A run of text in a box of its own.
#[component]
fn Run(reader: Reader, txt: Txt, live: bool, class: &'static str) -> impl IntoView {
    let node = text_node(reader, txt, live);
    view! {
        box(class = class, node_ref = node) {
            Marked(reader = reader, txt = txt, live = live)
        }
    }
}

/// "Figure 2." in bold, then the caption.
#[component]
fn Caption(reader: Reader, label: &'static str, caption: Txt, live: bool) -> impl IntoView {
    let node = text_node(reader, caption, live);
    view! {
        box(class = "reader-caption", node_ref = node) {
            text(class = "reader-caption__label") {{format!("{label} ")}}
            Marked(reader = reader, txt = caption, live = live)
        }
    }
}
