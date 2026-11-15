use gallery_kit::icons::{IconSize, LucideProps, lucide};
use zgui::prelude::*;
use zgui::{component, view};

use super::kb::Kb;
use super::markdown::Block;

/// The open note's headings, indented by level. Pressing one puts the editor's caret on it and
/// scrolls the editor and the preview to it; the heading the caret is under is lit.
#[component]
pub fn Outline(kb: Kb) -> impl IntoView {
    let headings = move || {
        kb.parsed.with(|note| {
            note.blocks
                .iter()
                .filter_map(|b| match &b.block {
                    Block::Heading { level, text } => Some((b.line, *level, text.clone())),
                    _ => None,
                })
                .collect::<Vec<_>>()
        })
    };
    // The heading the caret is under: the last one above or on its line.
    let caret_line = move || {
        kb.editor
            .get()
            .map(|editor| editor.cursor_position().get().line)
    };
    let current = move || {
        let line = caret_line()?;
        headings()
            .into_iter()
            .rev()
            .find(|(at, _, _)| *at <= line)
            .map(|(at, _, _)| at)
    };
    let top = move || headings().iter().map(|h| h.1).min().unwrap_or(1);
    let empty = move || headings().is_empty();

    view! {
        scroll(class = "kb-side__scroll") {
            column(class = "kb-outline", a11y:role = {Role::List}) {
                text(class = "kb-side__caption") {{move || match headings().len() {
                    1 => "1 heading".to_owned(),
                    n => format!("{n} headings"),
                }}}
                for heading in move || headings(), key = |h: &(usize, u8, String)| (h.0, h.2.clone()) {
                    OutlineItem(kb = kb, heading = heading, top = Signal::derive_local(top), current = Signal::derive_local(current))
                }
                column(class = "kb-side__empty", attr:data-shown = move || empty().then(|| "true".to_owned())) {
                    Lucide(icon = lucide::LIST_TREE, size = IconSize::Md)
                    text {"No headings in this note"}
                }
            }
        }
    }
}

/// One heading of the outline.
#[component]
fn OutlineItem(
    kb: Kb,
    heading: (usize, u8, String),
    top: Signal<u8, LocalStorage>,
    current: Signal<Option<usize>, LocalStorage>,
) -> impl IntoView {
    let (line, level, title) = heading;
    let indent = move || {
        let depth = level.saturating_sub(top.get()) as usize;
        Some(format!("{}px", 8 + depth * 14))
    };
    view! {
        control(
            class = "kb-outline__item",
            attr:data-current = move || (current.get() == Some(line)).then(|| "true".to_owned()),
            attr:data-level = {Some(level.to_string())},
            style:padding-left = indent,
            tabindex = Focus::Sequential,
            a11y:role = {Role::ListItem},
            a11y:label = title.clone(),
            on:click = move |_| {
                kb.reveal_line(line);
                kb.scroll_preview_to(line);
            }
        ) {
            text(class = "kb-outline__text") {{title}}
        }
    }
}
