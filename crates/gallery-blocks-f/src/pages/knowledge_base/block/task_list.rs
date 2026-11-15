use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::inlines::InlinesProps;
use super::kb::Kb;
use super::markdown::{Block, Item};

/// A list: bullets, numbers or task boxes. Ticking a box writes `[x]` into the note's text, so
/// the editor shows it at once and Ctrl+Z there takes it back.
#[component]
pub fn TaskList(kb: Kb, key: u64, items: Vec<Item>) -> impl IntoView {
    let rows = items
        .into_iter()
        .enumerate()
        .map(|(index, item)| {
            view! { ListItem(kb = kb, key = key, index = index, item = item) }.into_view()
        })
        .collect::<Vec<_>>();
    view! {
        column(class = "kb-md-list") {{rows}}
    }
}

#[component]
fn ListItem(kb: Kb, key: u64, index: usize, item: Item) -> impl IntoView {
    let indent = format!("{}px", item.depth * 20);
    let done = item.task.is_some_and(|task| task.done);
    let marker = match (item.task, item.number) {
        (Some(_), _) => {
            // Where the box is in the text now: the lines above may have changed since this
            // item was rendered, which moves it without changing this block's key.
            let toggle = move |_: Checked| {
                let at = kb.parsed.with_untracked(|note| {
                    note.blocks
                        .iter()
                        .find(|b| b.key == key)
                        .and_then(|b| match &b.block {
                            Block::List(items) => items.get(index).and_then(|i| i.task),
                            _ => None,
                        })
                });
                if let (Some(task), Some(id)) = (at, kb.active.get_untracked()) {
                    kb.toggle_task(id, task.at, task.done);
                }
            };
            let checked = Binding::controlled(
                Signal::derive_local(move || if done { Checked::Yes } else { Checked::No }),
                toggle,
            );
            AnyView::new(view! {
                box(class = "kb-md-li__mark") {
                    Checkbox(checked = checked, a11y:label = item.text.clone(), class = "kb-md-li__box")
                }
            })
        }
        (None, Some(number)) => AnyView::new(view! {
            box(class = "kb-md-li__mark") {
                text(class = "kb-md-li__number") {{format!("{number}.")}}
            }
        }),
        (None, None) => AnyView::new(view! {
            box(class = "kb-md-li__mark") { box(class = "kb-md-li__dot") }
        }),
    };
    view! {
        row(
            class = "kb-md-li",
            attr:data-done = done.then(|| "true".to_owned()),
            style:padding-left = Some(indent)
        ) {
            {marker}
            box(class = "kb-md-li__text") { Inlines(kb = kb, text = item.text) }
        }
    }
}
