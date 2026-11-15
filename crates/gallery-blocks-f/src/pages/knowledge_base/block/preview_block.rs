use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::inlines::InlinesProps;
use super::kb::Kb;
use super::markdown::{Block, Callout, Placed};
use super::task_list::TaskListProps;

/// One block of the preview. It registers its element under its key, so the outline can scroll
/// the preview to a heading.
#[component]
pub fn PreviewBlock(kb: Kb, placed: Placed) -> impl IntoView {
    let node = NodeRef::new();
    let key = placed.key;
    kb.blocks.update_value(|blocks| {
        blocks.insert(key, node);
    });
    on_cleanup_local(move || {
        kb.blocks.update_value(|blocks| {
            blocks.remove(&key);
        });
    });
    let body = match placed.block {
        Block::Heading { level, text } => AnyView::new(view! {
            box(class = "kb-md-h", attr:data-level = {Some(level.to_string())}) {
                Inlines(kb = kb, text = text)
            }
        }),
        Block::Paragraph(text) => AnyView::new(view! {
            box(class = "kb-md-p") { Inlines(kb = kb, text = text) }
        }),
        Block::List(items) => AnyView::new(view! { TaskList(kb = kb, key = key, items = items) }),
        Block::Quote {
            callout: Some(callout),
            paragraphs,
        } => {
            AnyView::new(view! { CalloutBox(kb = kb, callout = callout, paragraphs = paragraphs) })
        }
        Block::Quote {
            callout: None,
            paragraphs,
        } => {
            let lines = paragraphs
                .into_iter()
                .map(|text| {
                    let cite = text.starts_with('—');
                    view! {
                        box(class = "kb-md-quote__p", attr:data-cite = cite.then(|| "true".to_owned())) {
                            Inlines(kb = kb, text = text)
                        }
                    }
                    .into_view()
                })
                .collect::<Vec<_>>();
            AnyView::new(view! { column(class = "kb-md-quote") {{lines}} })
        }
        Block::Code { lang, text } => AnyView::new(view! {
            column(class = "kb-md-code") {
                text(class = "kb-md-code__lang") {{lang}}
                text(class = "kb-md-code__text") {{text}}
            }
        }),
        Block::Table { head, rows } => {
            let columns = head.len().max(1);
            let mut cells = head
                .into_iter()
                .map(|cell| {
                    view! { box(class = "kb-md-th") { Inlines(kb = kb, text = cell) } }.into_view()
                })
                .collect::<Vec<_>>();
            for row in rows {
                cells.extend((0..columns).map(|i| {
                    let cell = row.get(i).cloned().unwrap_or_default();
                    view! { box(class = "kb-md-td") { Inlines(kb = kb, text = cell) } }.into_view()
                }));
            }
            let tracks = format!("repeat({columns}, max-content)");
            AnyView::new(view! {
                box(class = "kb-md-table", style:grid-template-columns = Some(tracks)) {{cells}}
            })
        }
        Block::Rule => AnyView::new(view! { box(class = "kb-md-rule") }),
    };
    view! {
        box(node_ref = node, class = "kb-md-block") {{body}}
    }
}

/// An Obsidian callout: a tinted box with an icon and a title, coloured by its kind.
#[component]
fn CalloutBox(kb: Kb, callout: Callout, paragraphs: Vec<String>) -> impl IntoView {
    let icon = match callout.kind.as_str() {
        "tip" | "hint" => lucide::LIGHTBULB,
        "warning" | "caution" | "danger" => lucide::TRIANGLE_ALERT,
        _ => lucide::INFO,
    };
    let lines = paragraphs
        .into_iter()
        .map(|text| {
            view! { box(class = "kb-md-callout__p") { Inlines(kb = kb, text = text) } }.into_view()
        })
        .collect::<Vec<_>>();
    view! {
        column(class = "kb-md-callout", attr:data-kind = {Some(callout.kind)}) {
            row(class = "kb-md-callout__title") {
                Lucide(icon = icon, size = IconSize::Sm)
                text {{callout.title}}
            }
            {lines}
        }
    }
}
